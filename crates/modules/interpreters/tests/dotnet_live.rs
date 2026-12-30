#![cfg(target_os = "macos")]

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
        Runtime::DotNet,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        Arc::new(|| Ok(false)),
    )
    .unwrap()
}

#[test]
#[ignore = "Downloads the official prebuilt .NET SDK to a temporary root"]
fn official_sdk_installs_and_reopens() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let app = open(&root);
    let source = app.versions().unwrap();
    let rows = source.catalog().unwrap();
    let version = std::env::var("FLYENV_TEST_DOTNET_SDK").unwrap_or_else(|_| "10.0.405".into());
    assert!(rows.iter().any(|r| r.version == version && !r.installed));
    assert_eq!(rows.iter().filter(|r| r.version == "1.1.14").count(), 2);
    let dest = root.join(format!("dotnet/packages/dotnet-{version}"));
    let archive = root.join(format!("dotnet/cache/dotnet-{version}.tar.gz"));
    let bin = dest.join("dotnet");
    fs::write(&archive, b"broken cache").unwrap();
    source.install(&version).unwrap();
    let deadline = Instant::now() + Duration::from_secs(110);
    loop {
        let status = source.progress().unwrap();
        if status.bytes > 4096 {
            assert_eq!(status.state, TransferState::Downloading);
            source.cancel().unwrap();
            break;
        }
        assert!(
            (status.state == TransferState::Downloading
                || (status.state == TransferState::Installing
                    && status.bytes == 0
                    && status.percent == Some(100.0)))
                && Instant::now() < deadline,
            "{status:?}"
        );
        std::thread::sleep(Duration::from_millis(25));
    }
    app.shutdown().unwrap();
    assert_eq!(source.progress().unwrap().state, TransferState::Cancelled);
    assert!(!dest.exists() && !archive.exists());
    drop(app);
    let app = open(&root);
    let source = app.versions().unwrap();
    source.catalog().unwrap();
    let verified = std::env::var_os("FLYENV_TEST_DOTNET_ARCHIVE");
    if let Some(path) = &verified {
        fs::copy(path, &archive).unwrap();
    }
    for cached in [false, true] {
        source.install(&version).unwrap();
        let deadline = Instant::now() + Duration::from_secs(1200);
        loop {
            let status = source.progress().unwrap();
            if status.state == TransferState::Installed {
                assert_eq!(status.bytes == 0, cached || verified.is_some());
                if status.bytes == 0 {
                    assert_eq!(status.percent, Some(100.0));
                }
                assert_eq!(status.sha256, None);
                println!(
                    "{version}: {} bytes, SHA-256 {:?}",
                    status.bytes, status.sha256
                );
                break;
            }
            assert!(
                matches!(
                    status.state,
                    TransferState::Downloading
                        | TransferState::Verifying
                        | TransferState::Installing
                ) && Instant::now() < deadline,
                "{status:?}"
            );
            std::thread::sleep(Duration::from_millis(150));
        }
        assert!(bin.is_file() && archive.is_file());
        assert!(
            app.scan(&[])
                .unwrap()
                .iter()
                .any(|r| r.bin == bin && r.version == version)
        );
        let row = source
            .catalog()
            .unwrap()
            .into_iter()
            .find(|r| r.version == version)
            .unwrap();
        assert!(row.managed && row.installed);
        assert!(
            source
                .uninstall_confirmed(&version, Some("forged"))
                .is_err()
        );
        if !cached {
            source
                .uninstall_confirmed(&version, row.removal_identity.as_deref())
                .unwrap();
            assert!(!dest.exists());
        }
    }
    drop(app);
    let app = open(&root);
    let source = app.versions().unwrap();
    let row = source
        .catalog()
        .unwrap()
        .into_iter()
        .find(|r| r.version == version)
        .unwrap();
    assert!(row.managed && row.installed);
    check_running_guard(
        &app,
        &root,
        &bin,
        &version,
        row.removal_identity.as_deref().unwrap(),
    );
    source
        .uninstall_confirmed(&version, row.removal_identity.as_deref())
        .unwrap();
    assert!(!dest.exists() && fs::metadata(archive).unwrap().len() > 0);
}

#[test]
fn runtime_only_probes_nonzero_info_and_retries_unrecognized_output() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let bin = root.join("8.0.28/dotnet");
    fs::create_dir(bin.parent().unwrap()).unwrap();
    let calls = root.join("8.0.28/dotnet.calls");
    let write = |info: &str| {
        fs::write(
            &bin,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$1\" >> \"$0.calls\"\n                 if [ \"$1\" = --version ]; then echo 'No SDKs were found' >&2; exit 1; fi\n                 test \"$DOTNET_CLI_UI_LANGUAGE\" = en || exit 15\n                 printf '{info}' >&2\nexit 19\n"
            ),
        ).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    };
    write("Host:\\r\\n  Version: 8.0.28\\r\\n");
    let app = open(&root);
    let dirs = [bin.parent().unwrap().into()];
    let valid = || {
        app.scan_report_in_batch(&dirs, &Default::default())
            .unwrap()
    };
    assert!(
        valid()
            .items
            .iter()
            .any(|row| row.bin == bin && row.version == "8.0.28")
    );
    assert!(
        valid()
            .items
            .iter()
            .any(|row| row.bin == bin && row.version == "8.0.28")
    );
    assert_eq!(fs::read_to_string(&calls).unwrap(), "--version\n--info\n");
    write("Usage: dotnet [path-to-application]\\n");
    for _ in 0..2 {
        let result = valid();
        assert!(!result.items.iter().any(|row| row.bin == bin));
        assert!(
            result
                .issues
                .iter()
                .any(|row| row.bin == bin && row.error.message.contains("Usage"))
        );
    }
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 6);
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
        "isService":true,"commandType":"command","runCommand":"dotnet --version > version && exec /bin/sleep 30","runFile":"",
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
    println!("Live .NET project blocked SDK removal until stopped");
}
