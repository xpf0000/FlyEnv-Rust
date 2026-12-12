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
            coordinator.submit(&manager, "fixture", session(), "owner", |_| {
                panic!("must not reach verification, service stops or launch")
            })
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
        |_| Err(changed()),
    );
    assert_eq!(result.unwrap_err().code, "catalogChanged");
}
