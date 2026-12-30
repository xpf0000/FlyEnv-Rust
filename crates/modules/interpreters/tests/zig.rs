#![cfg(target_os = "macos")]
use flyenv_core::language_projects::ProjectRuntime;
use flyenv_interpreters::{InterpreterModule, Runtime};
use flyenv_module_api::{
    download::TransferState,
    module::{InstallationProvider, SoftwareModule},
};
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn open(root: &Path) -> InterpreterModule {
    InterpreterModule::new(
        Runtime::Zig,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        Arc::new(|| Ok(false)),
    )
    .unwrap()
}

#[test]
fn exact_port_and_full_dev_binding() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = open(&root);
    let spec = module.package_catalog().unwrap();
    let port = spec.port_package.unwrap();
    assert!(port.exact && !port.dotted_version);
    assert_eq!(port.name, "zig");
    assert_eq!(
        port.installed.unwrap()("zig"),
        Path::new("/opt/local/bin/zig").exists()
    );
    assert!(module.versions().unwrap().install("0.17.1").is_err());
    drop(module);
    let bin = root.join("custom/zig");
    fs::create_dir(bin.parent().unwrap()).unwrap();
    let dev = "0.18.0-dev.1708+99ab0934a";
    let write = |text: &str| {
        fs::write(&bin,format!("#!/bin/sh\n[ \"$1\" = version ] || exit 17\necho ok >> \"$0.calls\"\necho '{text}'\n")).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap()
    };
    write(dev);
    let dirs = [bin.parent().unwrap().to_owned()];
    for _ in 0..2 {
        let module = open(&root);
        module.scan(&dirs).unwrap();
        assert_eq!(module.known(&bin).unwrap().0, dev);
    }
    assert_eq!(
        fs::read_to_string(bin.with_extension("calls")).unwrap(),
        "ok\n"
    );
    let module = open(&root);
    write("0.17.1");
    module.scan(&dirs).unwrap();
    assert_eq!(module.known(&bin).unwrap().0, "0.17.1");
    let local = "0.18.0-local.23+custom";
    write(local);
    module.scan(&dirs).unwrap();
    assert_eq!(module.known(&bin).unwrap().0, local);
    assert!(module.versions().unwrap().install(local).is_err());
    write("0.19.1-dev.1+../");
    for _ in 0..2 {
        let scan = module
            .scan_report_in_batch(&dirs, &Default::default())
            .unwrap();
        assert!(scan.issues.iter().any(|i| i.bin == bin));
        assert!(module.known(&bin).is_err());
    }
    assert_eq!(
        fs::read_to_string(bin.with_extension("calls"))
            .unwrap()
            .lines()
            .count(),
        5
    );
}

#[test]
#[ignore = "Reads FlyEnv and Zig upstream and downloads two prebuilt macOS toolchains"]
fn official_toolchains_cancel_reopen_and_remove() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = open(&root);
    let releases = module.versions().unwrap().catalog().unwrap();
    drop(module);
    for dev in [false, true] {
        let row = releases
            .iter()
            .find(|r| r.version.contains("-dev.") == dev)
            .unwrap();
        let v = &row.version;
        let bin = root.join(format!("zig/packages/zig-{v}/zig"));
        let cache = root.join(format!("zig/cache/zig-{v}.tar.xz"));
        let m = open(&root);
        let source = m.versions().unwrap();
        assert!(
            source
                .catalog()
                .unwrap()
                .iter()
                .any(|r| r.version == *v && !r.installed)
        );
        if !dev {
            fs::write(&cache, b"broken").unwrap();
            source.install(v).unwrap();
            assert!(source.install(v).is_err());
            let deadline = Instant::now() + Duration::from_secs(100);
            loop {
                let state = source.progress().unwrap();
                if state.bytes > 0 {
                    assert_eq!(state.state, TransferState::Downloading);
                    source.cancel().unwrap();
                    println!("cancel after {} bytes", state.bytes);
                    break;
                }
                assert!(
                    (state.state == TransferState::Downloading
                        || (state.state == TransferState::Installing
                            && state.bytes == 0
                            && state.percent == Some(100.0)))
                        && Instant::now() < deadline,
                    "{state:?}"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            m.shutdown().unwrap();
            assert_eq!(source.progress().unwrap().state, TransferState::Cancelled);
            assert!(!bin.exists() && !cache.exists());
        }
        drop(m);
        for cached in [false, true] {
            if cached && !dev {
                let m = open(&root);
                let source = m.versions().unwrap();
                source.catalog().unwrap();
                source.install(v).unwrap();
                let deadline = Instant::now() + Duration::from_secs(90);
                loop {
                    let state = source.progress().unwrap();
                    if state.state == TransferState::Installing {
                        assert_eq!(state.percent, Some(100.0));
                        assert_eq!(state.bytes, 0);
                        std::thread::sleep(Duration::from_millis(200));
                        source.cancel().unwrap();
                        m.shutdown().unwrap();
                        assert_eq!(source.progress().unwrap().state, TransferState::Cancelled);
                        assert!(!bin.exists() && cache.is_file());
                        println!("cancelled during extraction, retained verified archive");
                        break;
                    }
                    assert!(
                        matches!(
                            state.state,
                            TransferState::Downloading | TransferState::Verifying
                        ) && Instant::now() < deadline,
                        "{state:?}"
                    );
                    std::thread::sleep(Duration::from_millis(25));
                }
            }
            let m = open(&root);
            let source = m.versions().unwrap();
            assert!(
                source
                    .catalog()
                    .unwrap()
                    .iter()
                    .any(|r| r.version == *v && !r.installed)
            );
            source.install(v).unwrap();
            let deadline = Instant::now() + Duration::from_secs(240);
            loop {
                let state = source.progress().unwrap();
                if state.state == TransferState::Installed {
                    println!(
                        "{} installed {} bytes, hash {:?}",
                        v, state.bytes, state.sha256
                    );
                    assert_eq!(state.bytes == 0, cached);
                    if cached {
                        assert_eq!(state.percent, Some(100.0));
                    }
                    assert_eq!(state.sha256, None);
                    break;
                }
                assert!(
                    matches!(
                        state.state,
                        TransferState::Downloading
                            | TransferState::Verifying
                            | TransferState::Installing
                    ) && Instant::now() < deadline,
                    "{state:?}"
                );
                std::thread::sleep(Duration::from_millis(80));
            }
            assert!(bin.is_file() && cache.is_file());
            assert!(
                m.scan(&[])
                    .unwrap()
                    .iter()
                    .any(|i| i.bin == bin && i.version == *v)
            );
            drop(m);
            let m = open(&root);
            let source = m.versions().unwrap();
            let row = source
                .catalog()
                .unwrap()
                .into_iter()
                .find(|r| r.version == *v)
                .unwrap();
            assert!(row.installed && row.managed);
            let token = row.removal_identity.unwrap();
            assert!(source.uninstall_confirmed(v, Some("forged")).is_err());
            assert!(bin.is_file());
            if cached {
                check_running_guard(&m, &root, &bin, v, &token);
            }
            source.uninstall_confirmed(v, Some(&token)).unwrap();
            assert!(!bin.exists());
        }
    }
}

#[test]
fn an_unowned_package_link_cannot_run_an_external_probe() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let m = open(&root);
    let package = root.join("zig/packages/zig-0.17.1");
    fs::create_dir_all(&package).unwrap();
    let external = root.join("elsewhere");
    fs::write(&external, "#!/bin/sh\ntouch \"$0.ran\"\necho 0.17.1\n").unwrap();
    fs::set_permissions(&external, fs::Permissions::from_mode(0o700)).unwrap();
    symlink(&external, package.join("zig")).unwrap();
    assert!(!m.scan(&[]).unwrap().iter().any(|r| r.bin == external));
    assert!(!root.join("elsewhere.ran").exists());
}

fn check_running_guard(m: &InterpreterModule, root: &Path, bin: &Path, version: &str, token: &str) {
    use serde_json::{Value, json};
    let work = root.join(version);
    fs::create_dir(&work).unwrap();
    let op = |name: &str, args: Value| -> Value {
        let ops = m.operations();
        let operation = ops.iter().find(|o| o.name == name).unwrap();
        serde_json::from_str(&operation.invoke(&args.to_string()).unwrap()).unwrap()
    };
    m.scan(&[]).unwrap();
    let list = op("projects", json!({}));
    let project = json!({"id":"","comment":"test","path":work,"binBin":bin,"binVersion":"","binPath":"",
        "isService":true,"commandType":"command","runCommand":"zig version > version && exec /bin/sleep 30","runFile":"",
        "projectPort":3210,"additionalProjectPorts":[],"configPath":[],"logPath":[],
        "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false});
    let saved = op(
        "saveProject",
        json!({"revision":list["revision"],"project":project}),
    );
    assert_eq!(saved["items"][0]["binVersion"], version);
    let id = saved["items"][0]["id"].as_str().unwrap();
    op("projectStart", json!({"id":id}));
    let deadline = Instant::now() + Duration::from_secs(8);
    while fs::read_to_string(work.join("version"))
        .unwrap_or_default()
        .trim()
        != version
    {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(30));
    }
    let err = m
        .versions()
        .unwrap()
        .uninstall_confirmed(version, Some(token))
        .unwrap_err();
    assert_eq!(err.code, "running");
    assert!(bin.is_file());
    op("projectStop", json!({"id":id}));
}
