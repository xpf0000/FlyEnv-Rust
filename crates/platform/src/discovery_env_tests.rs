use super::*;
use crate::scan::ScanControl;
use std::os::unix::fs::{PermissionsExt, symlink};

fn setup(root: &Path) -> DiscoveryEnvironment {
    let root = root.to_owned();
    DiscoveryEnvironment::with_paths(
        move || SearchPaths {
            path: vec![root.join("bin")],
            prefixes: vec![],
            cellar: None,
        },
        None,
    )
}

fn write_manager(path: &Path, body: &str) -> io::Result<()> {
    fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    fs::write(
        path,
        format!("#!/bin/sh\nprintf '%s\\n' \"$1\" >> \"$0.calls\"\n{body}\n"),
    )?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}
fn count(path: &Path) -> usize {
    fs::read_to_string(path.with_extension("calls"))
        .unwrap_or_default()
        .lines()
        .count()
}
fn roots(env: &DiscoveryEnvironment) -> io::Result<Vec<PathBuf>> {
    let control = ScanControl::default();
    let permit = control.start()?;
    Ok(env.roots(&permit)?.to_vec())
}

#[test]
#[cfg(target_os = "macos")]
fn first_brew_can_be_an_alias_of_a_manager_already_seen_under_another_name() -> io::Result<()> {
    let temporary = tempfile::tempdir()?;
    let base = temporary.path().canonicalize()?;
    let first = base.join("a/nanobrew");
    let link = base.join("b/brew");
    let last = base.join("c/brew");
    let active = base.join("active");
    let other = base.join("other");
    for (bin, prefix) in [(&first, &active), (&last, &other)] {
        fs::create_dir_all(prefix.join("Cellar"))?;
        write_manager(
            bin,
            &format!(
                "case \"$1\" in --cellar) echo '{0}/Cellar';; --prefix) echo '{0}';; esac",
                prefix.display()
            ),
        )?;
    }
    fs::create_dir_all(base.join("b"))?;
    symlink(&first, &link)?;
    let environment = DiscoveryEnvironment::with_paths(
        move || SearchPaths {
            path: ["a", "b", "c"]
                .into_iter()
                .map(|dir| base.join(dir))
                .collect(),
            prefixes: vec![],
            cellar: None,
        },
        None,
    );
    let control = ScanControl::default();
    let permit = control.start()?;
    assert_eq!(environment.roots(&permit)?.len(), 2);
    let ordered = environment.version_roots_after_observation(&permit)?;
    assert_eq!(&*ordered, &[active.join("Cellar"), other.join("Cellar")]);
    assert_eq!((count(&first), count(&link), count(&last)), (2, 0, 2));
    let generation = environment.current_generation();
    for linked in [false, true] {
        if linked {
            symlink(&first, &link)?;
        } else {
            fs::remove_file(&link)?;
        }
        assert_eq!(environment.roots(&permit)?.len(), 2);
        let ordered = environment.version_roots_after_observation(&permit)?;
        assert_eq!(
            ordered[0],
            if linked { &active } else { &other }.join("Cellar")
        );
        assert_eq!((count(&first), count(&link), count(&last)), (2, 0, 2));
        assert_eq!(generation, environment.current_generation());
    }
    Ok(())
}

#[test]
#[cfg(target_os = "macos")]
fn version_lookup_keeps_active_then_fallback_cellars_without_rerunning_brew() -> io::Result<()> {
    let private = tempfile::tempdir()?;
    let base = private.path().canonicalize()?;
    let intel = base.join("z-intel");
    let arm = base.join("a-arm");
    let active = base.join("x-active");
    for prefix in [&intel, &arm, &active] {
        fs::create_dir_all(prefix.join("Cellar"))?;
    }
    let brew = base.join("bin/brew");
    write_manager(
        &brew,
        &format!(
            "case \"$1\" in --cellar) echo '{0}/Cellar';; --prefix) echo '{0}';; esac",
            active.display()
        ),
    )?;
    for on_path in [false, true] {
        let prefixes = [intel.clone(), arm.clone()];
        let paths = on_path.then(|| base.join("bin"));
        let environment = DiscoveryEnvironment::with_paths(
            move || SearchPaths {
                path: paths.iter().cloned().collect(),
                prefixes: prefixes.to_vec(),
                cellar: None,
            },
            None,
        );
        let control = ScanControl::default();
        let permit = control.start()?;
        let common = environment.roots(&permit)?;
        let mut expected = vec![intel.join("Cellar"), arm.join("Cellar")];
        if on_path {
            expected.insert(0, active.join("Cellar"));
        }
        assert_eq!(
            &*environment.version_roots_after_observation(&permit)?,
            &expected
        );
        expected.sort();
        assert_eq!(&*common, &expected);
        assert_eq!(count(&brew), if on_path { 2 } else { 0 });
    }
    Ok(())
}

fn standard(bin: &Path) -> io::Result<()> {
    let library = bin
        .parent()
        .and_then(Path::parent)
        .ok_or(io::ErrorKind::InvalidInput)?
        .join("Library/Homebrew");
    fs::create_dir_all(library.join("cmd"))?;
    fs::write(library.join("brew.sh"), "")?;
    fs::write(library.join("cmd/shellenv.sh"), "")
}

#[test]
fn concurrent_consumers_share_prewarm_and_ordinary_package_changes_do_not_redetect() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let bin = dir.join("bin/brew");
    fs::create_dir(dir.join("Cellar")).unwrap();
    standard(&bin).unwrap();
    write_manager(
        &bin,
        &format!(
            "/bin/sleep .05\nprintf 'export HOMEBREW_CELLAR=\"%s/Cellar\";\\nexport HOMEBREW_PREFIX=\"%s\";\\n' '{0}' '{0}'",
            dir.display()
        ),
    ).unwrap();
    for n in [10, 30, 70] {
        let env = setup(&dir);
        let before = count(&bin);
        env.prewarm();
        std::thread::scope(|scope| {
            for _ in 0..n {
                let env = &env;
                let expected = dir.join("Cellar");
                scope.spawn(move || assert!(roots(env).unwrap().contains(&expected)));
            }
        });
        let startup = count(&bin) - before;
        assert_eq!(startup, 1);
        let old = env.generation();
        fs::create_dir(dir.join("Cellar").join(format!("installed-{n}"))).unwrap();
        for _ in 0..3 {
            assert!(!roots(&env).unwrap().is_empty());
        }
        assert_eq!(env.generation(), old);
        assert_eq!(count(&bin) - before, startup);
        let ready = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let env = &env;
                let ready = &ready;
                scope.spawn(move || {
                    ready.wait();
                    env.redetect().unwrap();
                });
            }
        });
        assert_eq!(count(&bin) - before, 2);
        println!(
            "consumers={n} startup_manager_commands={startup} repeated_refresh_commands=0 explicit_redetect_commands=1"
        );
    }
}

#[test]
fn negative_result_manager_identity_symlink_path_and_multiple_managers() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let configured = Arc::new(Mutex::new(dir.join("bin")));
    let path = configured.clone();
    let env = DiscoveryEnvironment::with_paths(
        move || SearchPaths {
            path: vec![path.lock().unwrap().clone()],
            prefixes: vec![],
            cellar: None,
        },
        None,
    );
    assert!(roots(&env).unwrap().is_empty());
    let absent = env.generation();
    assert!(roots(&env).unwrap().is_empty());
    assert_eq!(env.generation(), absent);
    for sub in ["one", "two", "other", "different", "moved"] {
        fs::create_dir(dir.join(sub)).unwrap();
    }
    let bin = dir.join("bin/brew");
    let nb = dir.join("bin/nanobrew");
    let entry = dir.join("external");
    symlink(dir.join("one"), &entry).unwrap();
    write_manager(&bin, &format!("echo '{}'", entry.display())).unwrap();
    write_manager(&nb, &format!("echo '{}/two'", dir.display())).unwrap();
    let all = roots(&env).unwrap();
    assert!(all.contains(&dir.join("one")) && all.contains(&dir.join("two")));
    assert!(env.generation() > absent);
    assert_eq!((count(&bin), count(&nb)), (2, 2));
    fs::remove_file(&entry).unwrap();
    symlink(dir.join("different"), &entry).unwrap();
    assert!(roots(&env).unwrap().contains(&dir.join("different")));
    write_manager(&bin, &format!("echo '{}/other'", dir.display())).unwrap();
    assert!(roots(&env).unwrap().contains(&dir.join("other")));
    fs::rename(&bin, dir.join("moved/brew")).unwrap();
    *configured.lock().unwrap() = dir.join("moved");
    assert!(!roots(&env).unwrap().contains(&dir.join("two")));
    println!(
        "absent_then_created=true multi_manager_commands_per_manager=2 location_rebound=true manager_replaced=true PATH_changed=true"
    );
}

#[test]
fn alternate_brew_uses_both_roots_and_incomplete_shellenv_falls_back() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let bin = dir.join("bin/brew");
    write_manager(
        &bin,
        r#"case "$1" in
shellenv) echo 'export HOMEBREW_PREFIX="/partial";'; echo 'export HOMEBREW_CELLAR="$UNKNOWN";';;
--prefix) echo /alternate-prefix;;
--cellar) echo /separate-cellar;;
esac"#,
    )
    .unwrap();
    let read = || {
        let (inputs, _) = Inputs::read(SearchPaths {
            path: vec![dir.join("bin")],
            prefixes: vec![],
            cellar: None,
        });
        inputs
    };
    let expected = BTreeSet::from([
        PathBuf::from("/alternate-prefix/Cellar"),
        "/separate-cellar".into(),
    ]);
    let deadline = Instant::now() + Duration::from_secs(8);
    assert_eq!(
        homebrew_roots(&read().managers[0], deadline).unwrap().roots,
        expected
    );
    standard(&bin).unwrap();
    assert_eq!(
        homebrew_roots(&read().managers[0], deadline).unwrap().roots,
        expected
    );
    assert_eq!(
        fs::read_to_string(bin.with_extension("calls")).unwrap(),
        "--cellar\n--prefix\nshellenv\n--cellar\n--prefix\n"
    );
    let good = b"export HOMEBREW_PREFIX=\"/test\";\nexport HOMEBREW_CELLAR=\"/kegs\";";
    assert_eq!(
        shellenv_cellars(good),
        Some(["/kegs".into(), "/test/Cellar".into()])
    );
    assert!(shellenv_cellars(b"export HOMEBREW_PREFIX=\"/tmp\";").is_none());
}

#[test]
fn a_waiter_can_cancel_while_the_owner_finishes_and_close_reaps_its_child() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin/brew");
    write_manager(
        &bin,
        r#"/bin/sleep 20 &
echo "$!" > "$0.pid"
wait"#,
    )
    .unwrap();
    let env = setup(temp.path());
    env.prewarm();
    let deadline = Instant::now() + Duration::from_secs(3);
    let pid: i32 = loop {
        if let Ok(text) = fs::read_to_string(bin.with_extension("pid"))
            && let Ok(pid) = text.trim().parse()
        {
            break pid;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    };
    let err = crate::scan::with_deadline(Instant::now() + Duration::from_millis(40), || {
        env.wait_ready()
    })
    .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::TimedOut);
    // SAFETY: signal zero only queries the subprocess PID recorded by our fixture.
    assert_eq!(unsafe { libc::kill(pid, 0) }, 0);
    env.close();
    assert_eq!(
        env.wait_ready().unwrap_err().kind(),
        io::ErrorKind::Interrupted
    );
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        // SAFETY: signal zero only queries the subprocess PID recorded by our fixture.
        if unsafe { libc::kill(pid, 0) } == -1 {
            assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            break;
        }
        assert!(Instant::now() < deadline, "probe descendant survived close");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn partial_manager_does_not_hide_healthy_cellar_or_path_and_can_recover() {
    const CHILD: &str = "FLYENV_A86_PARTIAL_MANAGER_ROOT";
    let Some(dir) = std::env::var_os(CHILD).map(PathBuf::from) else {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let bin = dir.join("bin");
        fs::create_dir_all(dir.join("healthy")).unwrap();
        fs::create_dir_all(dir.join("recovered")).unwrap();
        fs::create_dir_all(dir.join("partial/Cellar")).unwrap();
        write_manager(&bin.join("brew"), &format!(
            "case \"$1\" in\n--cellar) [ -f \"$0.repaired\" ] || exit 2; echo '{0}/recovered';;\n--prefix) echo '{0}/partial';;\nesac",dir.display())).unwrap();
        write_manager(
            &bin.join("nanobrew"),
            &format!("echo '{}/healthy'", dir.display()),
        )
        .unwrap();
        write_manager(&bin.join("env-test-program"), "echo 1.0").unwrap();
        let child=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact","discovery_env::tests::partial_manager_does_not_hide_healthy_cellar_or_path_and_can_recover","--nocapture"])
            .env(CHILD,&dir).env("PATH",&bin).env("HOME",&dir).env("FLYENV_DATA_ROOT",dir.join("legacy")).output().unwrap();
        assert!(
            child.status.success(),
            "{}",
            String::from_utf8_lossy(&child.stderr)
        );
        print!("{}", String::from_utf8_lossy(&child.stdout));
        return;
    };
    let env = setup(&dir);
    assert!(env.wait_ready().is_err());
    let snapshot = roots(&env).unwrap();
    assert!(snapshot.contains(&dir.join("healthy")));
    assert!(snapshot.contains(&dir.join("partial/Cellar")));
    assert!(!snapshot.contains(&dir.join("recovered")));
    let control = ScanControl::default();
    let permit = control.start().unwrap();
    let rows = crate::discovery::discover(
        "env-test-program",
        "env-test-program",
        None,
        &[],
        &permit,
        &env,
        &Default::default(),
    )
    .unwrap();
    assert!(
        rows.iter()
            .any(|r| r.bin == dir.join("bin/env-test-program") && r.in_path)
    );
    drop(permit);
    let brew = dir.join("bin/brew");
    let before = count(&brew);
    fs::write(brew.with_extension("repaired"), "recovered").unwrap();
    for _ in 0..10 {
        assert!(!roots(&env).unwrap().contains(&dir.join("recovered")));
    }
    assert_eq!(count(&brew), before);
    let revision = env.current_generation();
    // The marker changes the manager output, not the manager executable or PATH.
    std::thread::sleep(Duration::from_millis(2100));
    assert!(roots(&env).unwrap().contains(&dir.join("recovered")));
    assert!(env.current_generation() > revision);
    assert_eq!(count(&brew), before + 2);
    println!(
        "partial_manager=true unaffected_cellar=true unaffected_PATH=true cooldown_consumers=10 extra_commands=0 recovered_without_identity_change=true"
    );
}

#[test]
fn timed_out_manager_leaves_budget_for_other_roots() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let bin = dir.join("bin");
    fs::create_dir_all(dir.join("healthy")).unwrap();
    fs::create_dir_all(dir.join("Cellar")).unwrap();
    write_manager(&bin.join("brew"), "/bin/sleep 20").unwrap();
    write_manager(
        &bin.join("nanobrew"),
        &format!("echo '{}/healthy'", dir.display()),
    )
    .unwrap();
    let (inputs, _) = Inputs::read(SearchPaths {
        path: vec![bin],
        prefixes: vec![],
        cellar: None,
    });
    let start = Instant::now();
    let snapshot = detect(&inputs, start + Duration::from_secs(8)).unwrap();
    assert!(start.elapsed() < Duration::from_secs(11));
    assert!(snapshot.retry_at.is_some());
    assert!(snapshot.roots.contains(&dir.join("Cellar")));
    assert!(snapshot.roots.contains(&dir.join("healthy")));
    println!(
        "timed_out_manager=true inferred_and_healthy_roots_preserved=true elapsed_ms={}",
        start.elapsed().as_millis()
    );
}

#[test]
fn known_cellar_appears_disappears_and_retargets_without_manager_commands() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let bin = dir.join("bin/brew");
    let declared = dir.join("reported");
    write_manager(&bin, &format!("echo '{}'", declared.display())).unwrap();
    let environment = setup(&dir);
    assert!(roots(&environment).unwrap().is_empty());
    let commands = count(&bin);
    assert_eq!(commands, 2);
    let mut previous = environment.current_generation();
    let mut verify = |visible: &[PathBuf]| {
        assert_eq!(roots(&environment).unwrap(), visible);
        let current = environment.current_generation();
        assert!(current > previous);
        previous = current;
        assert_eq!(count(&bin), commands);
    };
    fs::create_dir(&declared).unwrap();
    verify(std::slice::from_ref(&declared));
    fs::remove_dir(&declared).unwrap();
    verify(&[]);
    let first = dir.join("first-target");
    let second = dir.join("second-target");
    fs::create_dir(&first).unwrap();
    fs::create_dir(&second).unwrap();
    symlink(&first, &declared).unwrap();
    verify(std::slice::from_ref(&first));
    fs::remove_file(&declared).unwrap();
    symlink(&second, &declared).unwrap();
    verify(std::slice::from_ref(&second));
    environment.redetect().unwrap();
    assert_eq!(count(&bin), commands + 2);
    println!(
        "known_cellar_create_remove_link_retarget=4 snapshots_updated cold_queries={commands} extra_manager_commands=0 explicit_queries=2"
    );
}
