//! Application maintenance of the single system service. A terminal may
//! outlive its dialog. Its guard travels with the child through verification.
use super::Endpoint;
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

static INSTALLING: AtomicBool = AtomicBool::new(false);
pub(crate) struct Lease(());
impl Lease {
    // Directory repair is part of afterHelperReady. Keep competing site and
    // settings installers out until that callback has also returned.
    fn ready(self, result: Result<()>, after_ready: impl FnOnce()) -> Result<()> {
        result?;
        after_ready();
        Ok(())
    }

    pub(crate) fn acquire() -> Result<Self> {
        INSTALLING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self(()))
            .map_err(|_| {
                Error::new(
                    "helperBusy",
                    "FlyEnv helper installation is already in progress",
                )
            })
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        INSTALLING.store(false, Ordering::Release)
    }
}

#[cfg(target_os = "macos")]
pub const VERSION: u64 = 51;
#[cfg(target_os = "linux")]
pub const VERSION: u64 = 52;

pub fn check() -> Result<()> {
    check_endpoint(&Endpoint::system())
}

fn check_endpoint(endpoint: &Endpoint) -> Result<()> {
    endpoint.probe(&[VERSION]).map(|_| ()).map_err(check_error)
}

fn check_error(error: Error) -> Error {
    if error.code != "helperUnavailable" {
        return error;
    }
    // The business wrapper also signals a kernel peer change before health
    // dispatch. A confirmed identity mismatch is not a startup delay.
    Error::new(
        error.cause_code.unwrap_or("helper_pipe_unreachable"),
        error.message,
    )
}

fn wait(
    mut probe: impl FnMut() -> Result<()>,
    mut elapsed: impl FnMut() -> Duration,
    mut sleep: impl FnMut(Duration),
) -> Result<()> {
    let mut delay = Duration::from_millis(250);
    loop {
        active()?;
        match probe() {
            Err(e) if matches!(e.code, "helper_pipe_unreachable" | "helper_unreachable") => {
                let remaining = Duration::from_secs(30).saturating_sub(elapsed());
                if remaining.is_zero() {
                    return Err(Error::new(
                        "helper_start_timeout",
                        format!("Timed out waiting for FlyEnv helper health: {}", e.message),
                    ));
                }
                sleep(delay.min(remaining));
                delay = (delay * 2).min(Duration::from_secs(2));
            }
            result => return result,
        }
    }
}

fn verify() -> Result<()> {
    let start = Instant::now();
    wait(check, || start.elapsed(), std::thread::sleep)
}

// The shutdown barrier cancels the installation owner. An Interrupted I/O
// error here must not start a fallback terminal on the closing window.
fn active() -> Result<()> {
    crate::command::check_active().map_err(|error| Error::new("cancelled", error))
}

#[cfg(target_os = "linux")]
use super::linux as installer;
#[cfg(target_os = "macos")]
use crate::elevation as installer;

/// Returns whether an installer actually ran. The site-specific installer
/// also supports explicit enrollment to another root, so it cannot use this precheck.
pub fn repair(root: &Path, after_ready: impl FnOnce()) -> Result<bool> {
    let lease = Lease::acquire()?;
    let installed = check().is_err();
    active()?;
    if installed {
        let result = installer::Installer::prepare(root)?.authorize();
        active()?;
        result?;
        lease.ready(verify(), after_ready)?;
    } else {
        lease.ready(Ok(()), after_ready)?;
    }
    Ok(installed)
}

pub struct TerminalInstall {
    lease: Lease,
    installer: installer::Installer,
}
impl TerminalInstall {
    pub fn prepare(root: &Path) -> Result<Self> {
        Ok(Self {
            lease: Lease::acquire()?,
            installer: installer::Installer::prepare(root)?,
        })
    }
    pub fn arguments(&self) -> Vec<String> {
        self.installer.arguments()
    }
    pub fn verify(self, after_ready: impl FnOnce()) -> Result<()> {
        self.lease.ready(verify(), after_ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn shutdown_cancels_health_retries_without_opening_a_terminal() {
        let owner = crate::command::Cancellation::default();
        let mut attempts = 0;
        let error = owner
            .run(|| {
                wait(
                    || {
                        attempts += 1;
                        Err(Error::new("helper_pipe_unreachable", "offline"))
                    },
                    || Duration::ZERO,
                    |_| owner.cancel(),
                )
            })
            .unwrap_err();
        assert_eq!(error.code, "cancelled");
        assert_eq!(attempts, 1);
    }

    #[test]
    fn health_wait_is_bounded_and_never_retries_policy_or_identity_errors() {
        let time = Cell::new(Duration::ZERO);
        let mut delays = vec![];
        let err = wait(
            || Err(Error::new("helper_pipe_unreachable", "offline")),
            || time.get(),
            |delay| {
                delays.push(delay.as_millis());
                time.set(time.get() + delay)
            },
        )
        .unwrap_err();
        assert_eq!(err.code, "helper_start_timeout");
        assert_eq!(time.get(), Duration::from_secs(30));
        assert_eq!(&delays[..5], &[250, 500, 1000, 2000, 2000]);
        for code in [
            "helper_signature_invalid",
            "helper_version_mismatch",
            "helper_key_missing",
            "helper_health_invalid",
        ] {
            assert_eq!(
                wait(
                    || Err(Error::new(code, "invalid")),
                    || Duration::ZERO,
                    |_| panic!("unexpected retry")
                )
                .unwrap_err()
                .code,
                code
            );
        }
        let mut n = 0;
        wait(
            || {
                n += 1;
                if n == 1 {
                    Err(Error::new("helper_unreachable", "offline"))
                } else {
                    Ok(())
                }
            },
            || Duration::ZERO,
            |_| {},
        )
        .unwrap();
        assert_eq!(n, 2);
    }
    #[test]
    fn lease_is_exclusive_through_ready_and_released_after_failure() {
        let first = Lease::acquire().unwrap();
        assert!(matches!(Lease::acquire(),Err(e) if e.code=="helperBusy"));
        let called = Cell::new(false);
        first
            .ready(Ok(()), || {
                assert!(matches!(Lease::acquire(),Err(e) if e.code=="helperBusy"));
                called.set(true);
            })
            .unwrap();
        assert!(called.get());
        assert!(
            Lease::acquire()
                .unwrap()
                .ready(Err(Error::new("probe", "failed")), || panic!(
                    "unverified callback"
                ))
                .is_err()
        );
        assert!(Lease::acquire().is_ok());
    }
}

#[cfg(test)]
#[path = "maintenance_tests.rs"]
mod socket_tests;
