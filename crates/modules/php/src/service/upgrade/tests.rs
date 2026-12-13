use super::*;
use crate::fastcgi;
use flyenv_platform::version_cache::Fingerprint;

#[test]
fn missing_master_does_not_adopt_another_tree_or_orphans() {
    let mut parents = BTreeMap::from([(200, 1), (201, 200)]);
    assert_eq!(tree(100, &parents).unwrap(), BTreeSet::from([100]));
    parents.insert(101, 100);
    assert_eq!(tree(100, &parents).unwrap_err().code, "ownership");
    parents.insert(100, 1);
    parents.insert(90, 101);
    assert_eq!(tree(100, &parents).unwrap(), BTreeSet::from([90, 100, 101]));
}

#[test]
fn mapped_executable_must_match() {
    let pid = std::process::id();
    verify_executable(
        pid,
        &std::env::current_exe().unwrap().canonicalize().unwrap(),
    )
    .unwrap();
    assert_eq!(
        verify_executable(pid, Path::new("/bin/ps"))
            .unwrap_err()
            .code,
        "ownership"
    );
}

#[test]
fn a_new_intent_invalidates_the_confirmation_even_if_pid_and_bin_are_unchanged() {
    let instance = Instance::default();
    let bin = Path::new("/fixture/php-fpm");
    let pid = std::process::id();
    let mut owner = lock(&instance.state).unwrap();
    owner.starting(bin);
    owner.ready(pid);
    drop(owner);
    let preview = instance.status().unwrap();
    let operation = OwnedService::operation(
        &instance.state,
        &instance.operation,
        ServiceAction::Restart,
        Some(bin),
    )
    .unwrap();
    drop(operation);
    let current = instance.status().unwrap();
    assert_eq!(current.pid, preview.pid);
    assert_eq!(current.bin, preview.bin);
    assert_ne!(current.generation, preview.generation);
    assert_eq!(
        instance
            .stop_for_upgrade(bin, pid, preview.generation)
            .unwrap_err()
            .code,
        "superseded"
    );
}

fn isolated(root: &Path) -> Result<(PhpModule, PathBuf, ServiceStatus)> {
    let module = PhpModule::new(
        root,
        VersionCache::new(root.to_owned()).into(),
        Default::default(),
    )?;
    let bin = root.join("php-fpm");
    let executable = std::env::var_os("FLYENV_TEST_PHP_FPM")
        .ok_or_else(|| Error::new("fixture", "FLYENV_TEST_PHP_FPM is required"))?;
    fs::copy(executable, &bin)?;
    let out = Command::new(&bin).args(["-n", "-v"]).output()?;
    assert!(out.status.success());
    let version = String::from_utf8_lossy(&out.stdout);
    assert!(version.contains("(fpm-fcgi)"));
    let install = discovery::Install {
        version: version
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| Error::new("fixture", "Missing PHP-FPM version"))?
            .into(),
        prefix: root.to_owned(),
        source: "Fixture",
        fingerprint: Fingerprint::read(&bin)?,
        #[cfg(target_os = "macos")]
        cli_fingerprint: None,
    };
    lock(&module.verified)?.insert(bin.clone(), install);
    let started = module.control(ServiceAction::StartVersion, Some(&bin))?;
    assert_eq!(started.state, Phase::Running);
    Ok((module, bin, started))
}

#[test]
#[ignore = "set FLYENV_TEST_PHP_FPM to an existing PHP-FPM binary for two private pools"]
fn upgrade_retires_only_the_confirmed_generation() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    let (module, bin, started) = isolated(&root.join("a")).unwrap();
    let (other, other_bin, other_started) = isolated(&root.join("b")).unwrap();
    assert!(module.supports_upgrade_stop());
    let pid = started.pid.unwrap();
    let other_pid = other_started.pid.unwrap();
    let members = tree(pid, &snapshot().unwrap()).unwrap();
    assert!(members.len() > 1);
    for (target, id, generation) in [
        (&other_bin, pid, started.generation),
        (&bin, other_pid, started.generation),
        (&bin, pid, started.generation + 1),
    ] {
        assert_eq!(
            module
                .stop_for_upgrade(target, id, generation)
                .unwrap_err()
                .code,
            "superseded"
        );
        assert!(fastcgi::ping(&module.paths(&bin).unwrap().socket).unwrap());
    }
    module
        .stop_for_upgrade(&bin, pid, started.generation)
        .unwrap();
    assert_eq!(module.owned_statuses().unwrap()[0].state, Phase::Stopped);
    let remaining = snapshot().unwrap();
    assert!(members.iter().all(|id| !remaining.contains_key(id)));

    // A stale registration and a now-foreign PID file must never select another pool.
    let pidfile = module.paths(&bin).unwrap().pid();
    fs::write(&pidfile, other_pid.to_string()).unwrap();
    module
        .stop_for_upgrade(&bin, pid, started.generation)
        .unwrap();
    assert_eq!(super::super::pid(&pidfile), Some(other_pid));
    assert!(fastcgi::ping(&other.paths(&other_bin).unwrap().socket).unwrap());
    assert_eq!(other.owned_statuses().unwrap()[0].pid, Some(other_pid));
    other.shutdown().unwrap();
}
