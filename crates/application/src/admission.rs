//! Admission closes before taking a snapshot. Every shutdown caller joins the same
//! attempt; a timed-out caller does not cancel cleanup or reopen admission.
use flyenv_platform::command::Cancellation;
use flyenv_shared::{Error, Result, lock};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

#[derive(Default)]
enum Phase {
    #[default]
    Running,
    Draining(Arc<Attempt>),
    Retry,
    Closed,
}
#[derive(Default)]
struct State {
    phase: Phase,
    requests: usize,
}
#[derive(Default)]
struct Attempt {
    result: Mutex<Option<Result<()>>>,
    done: Condvar,
}
#[derive(Default)]
pub(crate) struct Admission {
    state: Mutex<State>,
    drained: Condvar,
    cancel: Cancellation,
    pub(crate) network: flyenv_core::download::NetworkProfile,
}
struct Permit<'a>(&'a Admission);
impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap_or_else(|p| p.into_inner());
        state.requests -= 1;
        if state.requests == 0 {
            self.0.drained.notify_all();
        }
    }
}

impl Admission {
    pub(crate) fn request<T>(
        &self,
        diagnostic: bool,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        self.external(diagnostic, || self.cancel.run(action))
    }

    // A transport already running under its own cancellation scope must
    // retain it while still joining the application's shutdown barrier.
    pub(crate) fn external<T>(
        &self,
        diagnostic: bool,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let mut state = lock(&self.state)?;
        match &state.phase {
            Phase::Running => {}
            Phase::Retry if diagnostic => {}
            Phase::Closed => return Err(Error::new("closed", "Application has stopped")),
            _ => return Err(Error::new("closing", "Application is shutting down")),
        }
        state.requests += 1;
        drop(state);
        let _permit = Permit(self);
        self.network.run(action)
    }

    pub(crate) fn shutdown(
        self: &Arc<Self>,
        timeout: Duration,
        interrupt: impl FnOnce() + Send + 'static,
        cleanup: impl FnOnce() -> Result<()> + Send + 'static,
    ) -> Result<()> {
        let mut state = lock(&self.state)?;
        let attempt = match &state.phase {
            Phase::Closed => return Ok(()),
            Phase::Draining(attempt) => Arc::clone(attempt),
            Phase::Running | Phase::Retry => {
                self.cancel.cancel();
                let attempt = Arc::new(Attempt::default());
                state.phase = Phase::Draining(attempt.clone());
                let owner = self.clone();
                let waiter = attempt.clone();
                if let Err(error) = std::thread::Builder::new()
                    .name("flyenv-shutdown".into())
                    .spawn(move || {
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            if lock(&owner.state)?.requests > 0 {
                                interrupt();
                            }
                            let guard = lock(&owner.state)?;
                            let guard = owner
                                .drained
                                .wait_while(guard, |s| s.requests != 0)
                                .map_err(|_| Error::new("internal", "Admission lock poisoned"))?;
                            drop(guard);
                            cleanup()
                        }))
                        .unwrap_or_else(|_| {
                            Err(Error::new("shutdown_unknown", "Cleanup worker panicked"))
                        });
                        let mut state = owner.state.lock().unwrap_or_else(|p| p.into_inner());
                        state.phase = if result.is_ok() {
                            Phase::Closed
                        } else {
                            Phase::Retry
                        };
                        *waiter.result.lock().unwrap_or_else(|p| p.into_inner()) = Some(result);
                        waiter.done.notify_all();
                    })
                {
                    state.phase = Phase::Retry;
                    return Err(Error::new("stopping", error));
                }
                attempt
            }
        };
        drop(state);
        let guard = lock(&attempt.result)?;
        let (result, _) = attempt
            .done
            .wait_timeout_while(guard, timeout, |r| r.is_none())
            .map_err(|_| Error::new("internal", "Shutdown result lock poisoned"))?;
        match result.as_ref() {
            Some(Ok(())) => Ok(()),
            Some(Err(error)) => Err(Error::new(error.code, &error.message)),
            None => Err(Error::new(
                "shutdown_unknown",
                "Accepted work or cleanup is still pending; retry to observe completion",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread};

    #[test]
    fn timed_out_caller_does_not_release_late_work_or_open_a_second_cleanup() {
        let admission = Arc::new(Admission::default());
        let (ready, running) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let owner = admission.clone();
        let request = thread::spawn(move || {
            owner.request(false, || {
                ready.send(()).unwrap();
                wait.recv().unwrap();
                // Same authority check as the real process-launch path.
                flyenv_platform::command::check_active().map_err(Error::from)
            })
        });
        running.recv_timeout(Duration::from_secs(2)).unwrap();
        let (cleaned, done) = mpsc::channel();
        let err = admission
            .shutdown(
                Duration::from_millis(30),
                || {},
                move || {
                    cleaned.send(()).unwrap();
                    Ok(())
                },
            )
            .unwrap_err();
        assert_eq!(err.code, "shutdown_unknown");
        assert_eq!(
            admission.request(false, || Ok(())).unwrap_err().code,
            "closing"
        );
        assert!(done.try_recv().is_err());
        release.send(()).unwrap();
        assert!(request.join().unwrap().is_err());
        admission
            .shutdown(
                Duration::from_secs(2),
                || {},
                || panic!("duplicate cleanup"),
            )
            .unwrap();
        done.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(
            admission.request(true, || Ok(())).unwrap_err().code,
            "closed"
        );
    }
}
