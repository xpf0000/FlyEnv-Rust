#![cfg(target_os = "macos")]
use flyenv_js_runtime::{JsRuntimeModule, Runtime};
use flyenv_module_api::{download::TransferState, module::SoftwareModule};
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn module(root: &Path, runtime: Runtime) -> JsRuntimeModule {
    JsRuntimeModule::new(
        runtime,
        root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
        std::sync::Arc::new(|| Ok(false)),
    )
    .unwrap()
}

fn check_bunx(package: &Path, home: &Path) {
    use std::{os::unix::fs::PermissionsExt, process::Command};
    let alias = package.join("bunx");
    assert_eq!(fs::read_link(&alias).unwrap(), Path::new("bun"));
    let tools = home.join("node_modules/.bin");
    fs::create_dir_all(&tools).unwrap();
    let tool = tools.join("flyenv-fixture");
    fs::write(&tool, "#!/bin/sh\necho bunx-ok\n").unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
    let mut command = Command::new(alias);
    command
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .env("DO_NOT_TRACK", "1")
        .current_dir(home)
        .args(["--no-install", "flyenv-fixture"]);
    let out =
        flyenv_platform::command::isolated_output(&mut command, Duration::from_secs(8), || Ok(()))
            .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"bunx-ok\n");
}

#[test]
fn admission_is_catalog_scoped_and_requires_confirmation() {
    let temp = tempfile::tempdir().unwrap();
    for runtime in [Runtime::Bun, Runtime::Deno] {
        let m = module(temp.path(), runtime);
        let versions = m.versions().unwrap();
        assert!(versions.requires_delete_phrase());
        assert!(versions.install("1.3.14").is_err());
        assert!(versions.install("../other").is_err());
        assert!(versions.uninstall("1.3.14").is_err());
        assert!(versions.uninstall_confirmed("1.3.14", None).is_err());
        assert_eq!(versions.progress().unwrap().state, TransferState::Idle);
    }
}

#[test]
#[ignore = "Reads both live feeds and cancels after receiving a ZIP prefix"]
fn cancelling_a_live_transfer_discards_corrupt_and_partial_files() {
    for (runtime, target) in [(Runtime::Bun, "1.3.14"), (Runtime::Deno, "2.9.9")] {
        let temp = tempfile::tempdir().unwrap();
        let m = module(temp.path(), runtime);
        let versions = m.versions().unwrap();
        let list = versions.catalog().unwrap();
        let release = list.iter().find(|row| row.version == target).unwrap();
        println!("{} releases, {}", list.len(), release.url);
        let id = runtime.id();
        let cache = temp.path().join(format!("{id}/cache/{id}-{target}.zip"));
        fs::write(&cache, b"corrupt").unwrap();
        versions.install(target).unwrap();
        assert!(versions.install(target).is_err());
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let state = versions.progress().unwrap();
            if state.bytes > 0 {
                assert_eq!(state.metadata_source, Some("GitHub release asset digest"));
                println!("{} bytes from {:?}", state.bytes, state.metadata_source);
                versions.cancel().unwrap();
                break;
            }
            assert!(
                state.state == TransferState::Downloading && Instant::now() < deadline,
                "{state:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        m.shutdown().unwrap();
        assert_eq!(versions.progress().unwrap().state, TransferState::Cancelled);
        assert!(!cache.exists());
        assert_eq!(
            fs::read_dir(temp.path().join(id).join("packages"))
                .unwrap()
                .count(),
            0
        );
        drop(m);
        drop(module(temp.path(), runtime));
    }
}

#[test]
#[ignore = "Requires FLYENV_BUN_ZIP (1.3.14), FLYENV_DENO_ZIP (2.9.9) and live metadata access"]
fn verified_cached_install_reopen_discover_and_confirm_removal() {
    for (runtime, target, archive) in [
        (Runtime::Bun, "1.3.14", "FLYENV_BUN_ZIP"),
        (Runtime::Deno, "2.9.9", "FLYENV_DENO_ZIP"),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let id = runtime.id();
        let cache = home.join(format!("{id}/cache/{id}-{target}.zip"));
        let package = home.join(format!("{id}/packages/{id}-{target}"));
        let row = |m: &JsRuntimeModule| {
            m.versions()
                .unwrap()
                .catalog()
                .unwrap()
                .into_iter()
                .find(|release| release.version == target)
                .unwrap()
        };
        let m = module(&home, runtime);
        assert!(!row(&m).installed);
        fs::copy(std::env::var_os(archive).unwrap(), &cache).unwrap();
        let versions = m.versions().unwrap();
        versions.install(target).unwrap();
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let state = versions.progress().unwrap();
            if state.state == TransferState::Installed {
                println!("{id} {state:?}");
                assert_eq!(state.bytes, 0);
                assert_eq!(state.metadata_source, Some("GitHub release asset digest"));
                assert!(state.sha256.is_some());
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
            std::thread::sleep(Duration::from_millis(30));
        }
        assert_eq!(m.installations().unwrap().installation_revision(), 1);
        assert!(row(&m).installed);
        m.shutdown().unwrap();
        drop(m);
        let m = module(&home, runtime);
        let installed = m.installations().unwrap();
        assert!(
            installed
                .scan(&[])
                .unwrap()
                .iter()
                .any(|i| i.bin == package.join(id)
                    && i.version == target
                    && i.install_dir == package
                    && i.source == "PoC")
        );
        let token = row(&m).removal_identity.unwrap();
        if runtime == Runtime::Bun {
            check_bunx(&package, &home);
        }
        let versions = m.versions().unwrap();
        assert!(versions.uninstall_confirmed(target, Some("stale")).is_err());
        fs::write(package.join("keep"), "user").unwrap();
        assert!(versions.uninstall_confirmed(target, Some(&token)).is_err());
        fs::remove_file(package.join("keep")).unwrap();
        assert_eq!(
            versions.uninstall_confirmed(target, Some(&token)).unwrap(),
            None
        );
        assert!(!package.exists() && cache.is_file() && !row(&m).installed);
        assert_eq!(installed.installation_revision(), 1);
        assert!(versions.uninstall_confirmed(target, Some(&token)).is_err());
    }
}
