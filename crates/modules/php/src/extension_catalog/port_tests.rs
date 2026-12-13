//! The process running the test suite never changes PATH. Only a fresh child
//! with a private prefix and the exact fake port executable may start a PTY.
use super::*;
use flyenv_core::package_manager::homebrew::{
    HomebrewCoordinator,
    upgrade::{RelatedInstall, Session},
};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_terminal::{TerminalBatch, TerminalManager};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CHILD: &str = "FLYENV_TEST_PHP_PRIVATE_PORT";
const PREFIX: &str = "flyenv-php-port-";
const INI: &str = "[PHP]\nmemory_limit = 128M\n";
const CLEAN: &str = "clean -v php84-xdebug\n";
const BOTH: &str = "clean -v php84-xdebug\ninstall -v php84-xdebug\n";
const PORT: &str = r#"#!/bin/sh
set -eu
root=${0%/bin/port}
[ "$root" = "$HOME" ] && [ "$0" = "$root/bin/port" ] || exit 61
if [ "$#" = 4 ] && [ "$*" = "search --name --line php84-" ]; then
    printf 'php84-xdebug\t3.4\tphp\nphp84-fpm\t8.4\tlang www\n'
    exit 0
fi
[ -t 0 ] && [ -t 1 ] && [ "$#" = 3 ] && [ "$2" = "-v" ] && [ "$3" = "php84-xdebug" ] || exit 62
echo "$*" >> "$root/calls"
read -r mode < "$root/mode"
case "$1:$mode" in
    clean:fail-clean) exit 7 ;;
    clean:*) exit 0 ;;
    install:fail-install) exit 8 ;;
    install:cancel) echo 'waiting for cancel'; exec /bin/sleep 20 ;;
    install:missing) exit 0 ;;
    install:success) echo 'fixture' > "$root/extensions/xdebug.so" ;;
    *) exit 63 ;;
esac
"#;

fn executable(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[test]
fn private_port_pty_only_enables_verified_installs() -> Result<()> {
    if env::var_os(CHILD).is_some() {
        let root = env::current_dir()?.canonicalize()?;
        let port = root.join("bin/port");
        assert_eq!(
            root.parent(),
            Some(Path::new("/tmp").canonicalize()?.as_path())
        );
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with(PREFIX)
        );
        assert_eq!(root.metadata()?.permissions().mode() & 0o077, 0);
        assert_eq!(env::var_os(CHILD).as_deref(), Some(root.as_os_str()));
        assert_eq!(env::var_os("HOME").as_deref(), Some(root.as_os_str()));
        assert_eq!(
            env::var_os("PATH").as_deref(),
            Some(root.join("bin").as_os_str())
        );
        assert_eq!(fs::read_dir(&root)?.count(), 1);
        assert_eq!(fs::read_dir(root.join("bin"))?.count(), 1);
        assert_eq!(port.canonicalize()?, port);
        assert_eq!(fs::read_to_string(&port)?, PORT);
        // Even a forged Brew request must never fall back to a real manager.
        executable(&root.join("bin/brew"), "#!/bin/sh\nexit 66\n")?;
        return exercise(&root);
    }
    let temp = tempfile::Builder::new()
        .prefix(PREFIX)
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")?;
    let root = temp.path().canonicalize()?;
    fs::create_dir(root.join("bin"))?;
    executable(&root.join("bin/port"), PORT)?;
    let status = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "extension_catalog::port_tests::private_port_pty_only_enables_verified_installs",
            "--nocapture",
        ])
        .env_clear()
        .env(CHILD, &root)
        .env("PATH", root.join("bin"))
        .env("HOME", &root)
        .env("SHELL", "/bin/sh")
        .current_dir(&root)
        .status()?;
    assert!(status.success());
    assert!(!root.join("extensions/xdebug.so").exists());
    Ok(())
}

fn setup(root: &Path) -> Result<(PhpModule, PathBuf)> {
    let data = root.join("data");
    let module = PhpModule::new(
        &data,
        VersionCache::new(data.clone()).into(),
        Default::default(),
    )?;
    let bin = root.join("sbin/php-fpm84");
    fs::create_dir(root.join("sbin"))?;
    fs::create_dir(root.join("extensions"))?;
    fs::write(root.join("php.ini"), INI)?;
    executable(&bin, "#!/bin/sh\necho 'PHP 8.4.23 (fpm-fcgi)'\n")?;
    executable(
        &root.join("bin/php84"),
        r#"#!/bin/sh
[ "$1" = -r ] || exit 64
echo "$HOME/php.ini"
"#,
    )?;
    executable(
        &root.join("bin/php-config84"),
        r#"#!/bin/sh
[ "$1" = --extension-dir ] || exit 65
echo "$HOME/extensions"
"#,
    )?;
    lock(&module.verified)?.insert(
        bin.clone(),
        discovery::Install {
            version: "8.4.23".into(),
            prefix: root.to_owned(),
            source: "MacPorts",
            fingerprint: Fingerprint::read(&bin)?,
            #[cfg(target_os = "macos")]
            cli_fingerprint: None,
        },
    );
    let doc = module.paths(&bin)?;
    module.prepare(&doc)?;
    assert_eq!(fs::read_to_string(doc.ini)?, INI);
    Ok((module, bin))
}

fn wait(
    pty: &TerminalManager,
    id: u64,
    ready: impl Fn(&TerminalBatch) -> bool,
) -> Result<TerminalBatch> {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let batch = pty
            .read(id, 0)
            .map_err(|error| Error::new("terminal", error))?;
        if ready(&batch) {
            return Ok(batch);
        }
        assert!(!batch.finished && Instant::now() < until, "{batch:?}");
        thread::sleep(Duration::from_millis(25));
    }
}

fn exercise(root: &Path) -> Result<()> {
    let (module, bin) = setup(root)?;
    let program = root.join("bin/port");
    let catalog = module.extension_catalog(Query {
        bin: bin.clone(),
        list: true,
    })?;
    assert!(matches!(catalog.source, Source::Port));
    assert!(!catalog.elevated);
    assert_eq!(Path::new(&catalog.manager_path), program);
    let ini = module.paths(&bin)?.ini;
    let calls = root.join("calls");
    let pty = TerminalManager::default();
    let coordinator = HomebrewCoordinator::default();
    let request = || RelatedInstall {
        session: Session {
            key: "port-xdebug".into(),
            confirmed: true,
            resume_only: false,
            cols: 80,
            rows: 24,
        },
        bin: bin.clone(),
        manager_path: program.clone(),
        name: "php84-xdebug".into(),
        source: PackageSource::Port,
    };
    let start = |req| coordinator.install_related(&pty, "php", &module, req);
    let remove = || {
        let revision = module.extension_files(&bin)?.revision;
        coordinator.remove_related(
            &pty,
            &module,
            flyenv_module_api::package_catalog::related::Removal {
                confirmed: true,
                source: PackageSource::Port,
                manager_path: program.clone(),
                name: "php84-xdebug".into(),
                bin: bin.clone(),
                revision,
            },
        )
    };
    let mut unconfirmed = request();
    unconfirmed.session.confirmed = false;
    assert!(start(unconfirmed).is_err());
    assert!(
        start(RelatedInstall {
            source: PackageSource::Brew,
            ..request()
        })
        .is_err()
    );
    assert!(
        start(RelatedInstall {
            manager_path: root.join("bin/php84"),
            ..request()
        })
        .is_err()
    );
    for name in ["php83-xdebug", "php84-fpm", "php84-unknown"] {
        assert!(
            start(RelatedInstall {
                name: name.into(),
                ..request()
            })
            .is_err()
        );
    }
    assert!(!calls.exists());

    fs::write(root.join("mode"), "cancel\n")?;
    let id = start(request())?.id;
    wait(&pty, id, |b| b.data.contains("waiting for cancel"))?;
    let mut resume = request();
    resume.session.resume_only = true;
    let resumed = start(resume)?;
    assert!(resumed.resumed && resumed.id == id);
    let library = root.join("extensions/xdebug.so");
    fs::write(&library, "while busy")?;
    assert!(remove().is_err());
    assert_eq!(fs::read_to_string(&library)?, "while busy");
    fs::remove_file(&library)?;
    pty.write(id, "\x03")
        .map_err(|error| Error::new("terminal", error))?;
    let canceled = wait(&pty, id, |b| b.finished)?;
    assert!(canceled.canceled && canceled.postprocess_error.is_none());
    pty.close(id)
        .map_err(|error| Error::new("terminal", error))?;
    assert_eq!(fs::read_to_string(&calls)?, BOTH);
    assert_eq!(fs::read_to_string(&ini)?, INI);

    for (mode, code, expected) in [
        ("fail-clean", 7, CLEAN),
        ("fail-install", 8, BOTH),
        ("missing", 0, BOTH),
        ("success", 0, BOTH),
    ] {
        fs::write(&calls, "")?;
        fs::write(root.join("mode"), format!("{mode}\n"))?;
        let id = start(request())?.id;
        let state = wait(&pty, id, |b| b.finished)?;
        assert_eq!(state.code, Some(code), "{mode}: {state:?}");
        assert!(state.error.is_none() && !state.canceled, "{state:?}");
        assert_eq!(
            state.postprocess_error.is_some(),
            mode == "missing",
            "{state:?}"
        );
        assert_eq!(
            pty.close(id)
                .map_err(|error| Error::new("terminal", error))?
                .postprocess_error,
            state.postprocess_error
        );
        assert_eq!(fs::read_to_string(&calls)?, expected);
        if mode != "success" {
            assert_eq!(fs::read_to_string(&ini)?, INI, "{mode}");
            assert!(!root.join("extensions/xdebug.so").exists());
        }
    }
    let saved = fs::read_to_string(&ini)?;
    assert!(saved.contains("memory_limit = 128M"));
    assert_eq!(
        saved
            .lines()
            .filter(|l| l.trim() == "zend_extension=xdebug.so")
            .count(),
        1
    );
    assert!(!saved.lines().any(|l| l.trim() == "extension=xdebug.so"));
    assert!(
        saved.contains(";[FlyEnv-xdebug-ini-begin]") && saved.contains(";[FlyEnv-xdebug-ini-end]")
    );
    assert!(saved.contains("xdebug.client_port = 9003"));
    assert!(catalog.output_dir.is_dir());
    assert_eq!(catalog.output_dir, module.owner.path.join("xdebug"));
    assert!(saved.contains(&format!(
        "xdebug.output_dir = \"{}\"",
        catalog.output_dir.display()
    )));
    assert!(start(request()).is_err());
    assert_eq!(fs::read_to_string(&calls)?, BOTH);
    assert_eq!(fs::read_to_string(&library)?, "fixture\n");
    let outside = tempfile::tempdir()?;
    fs::rename(root.join("extensions"), root.join("original"))?;
    std::os::unix::fs::symlink(outside.path(), root.join("extensions"))?;
    fs::write(&library, "outside")?;
    assert!(remove().is_err());
    assert_eq!(fs::read_to_string(&library)?, "outside");
    fs::remove_file(root.join("extensions"))?;
    fs::rename(root.join("original"), root.join("extensions"))?;
    remove()?;
    assert!(!library.exists());
    assert_eq!(fs::read_to_string(&calls)?, BOTH);
    assert_eq!(fs::read_to_string(ini)?, saved);
    assert_eq!(fs::read_to_string(root.join("php.ini"))?, INI);
    Ok(())
}
