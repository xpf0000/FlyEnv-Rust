use super::*;

fn session() -> Session {
    Session {
        key: "key".into(),
        confirmed: true,
        resume_only: false,
        cols: 80,
        rows: 24,
    }
}

#[test]
fn cancellation_before_the_worker_gets_admission_cannot_reach_the_first_stop() {
    let coordinator = HomebrewCoordinator::default();
    let manager = TerminalManager::default();
    let cancel = || {
        coordinator
            .cancel_pending("fixture", Cancel { key: "key".into() })
            .unwrap()
    };
    // Native requests can run out of order. Cancellation overtakes a waiting submit.
    let active = coordinator.active_mutation.lock().unwrap();
    std::thread::scope(|s| {
        let worker = s.spawn(|| {
            coordinator.submit(
                &manager,
                "fixture",
                session(),
                "owner",
                PackageSource::Brew,
                |_| panic!("must not reach verification, service stops or launch"),
            )
        });
        cancel();
        drop(active);
        assert_eq!(worker.join().unwrap().unwrap_err().code, "canceled");
    });
    let result = coordinator.submit(
        &manager,
        "unrelated",
        session(),
        "owner",
        PackageSource::Brew,
        |_| Err(changed()),
    );
    assert_eq!(result.unwrap_err().code, "catalogChanged");
}

#[test]
fn package_profile_reaches_upgrade_and_cleanup_without_replacing_their_flags() {
    let snapshot = Snapshot {
        identity: crate::package_manager::catalog::upgrade::Identity {
            bin: "/test/bin/brew".into(),
            prefix: "/test".into(),
            cellar: "/test/Cellar".into(),
            arch: "arm64".into(),
        },
        formula: "homebrew/core/php".into(),
        tap: "homebrew/core".into(),
        installed_versions: vec!["8.4".into()],
        available_version: "8.5".into(),
        kegs: vec![],
        affected_racks: vec![],
        conflicts: vec![],
        pinned: false,
        outdated: true,
        eligible: true,
        reason: None,
        fingerprint: String::new(),
    };
    let profile = crate::download::NetworkProfile::default();
    profile.set_proxy(vec![(
        "https_proxy".into(),
        "http://proxy.invalid:2345".into(),
    )]);
    profile.set_brew_source(
        &[(
            "HOMEBREW_API_DOMAIN".into(),
            "https://mirror.invalid/api".into(),
        )]
        .into(),
    );
    for action in [Action::Upgrade, Action::Cleanup, Action::AutomaticCleanup] {
        let env = profile.run(|| command(&snapshot, action)).env;
        assert_eq!(env["https_proxy"], "http://proxy.invalid:2345");
        assert_eq!(env["HOMEBREW_API_DOMAIN"], "https://mirror.invalid/api");
        assert_eq!(env["HOMEBREW_NO_AUTO_UPDATE"], "1");
        assert_eq!(
            env.contains_key("HOMEBREW_NO_INSTALL_CLEANUP"),
            action != Action::AutomaticCleanup
        );
    }
}
