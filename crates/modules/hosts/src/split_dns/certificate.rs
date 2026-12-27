//! CA capability negotiation shares the network enrollment lock. It must not
//! rebind an existing Helper or turn on disabled hosts or DNS switches.
use super::*;
use flyenv_platform::{helper::Endpoint, paths::is_account_default_root};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Service {
    Ready(u32),
    Install,
    Upgrade,
    Isolated,
}

fn select(
    root: &Path,
    default_profile: bool,
    absent: bool,
    health: Option<(u32, Value)>,
) -> Result<Service> {
    if let Some((pid, health)) = health
        && site_capability(root, &health) == HelperState::Ready
    {
        return match health.get("siteCARevision") {
            Some(value) if *value == 1 => Ok(Service::Ready(pid)),
            None => Ok(Service::Upgrade),
            _ => Err(failure("Unexpected FlyEnv Helper certificate version")),
        };
    }
    // Test profiles and embedded clients keep a private CA until that
    // data root has explicitly enrolled a matching Helper.
    if !default_profile {
        return Ok(Service::Isolated);
    }
    if absent {
        return Ok(Service::Install);
    }
    Err(failure(
        "Check the Helper binding in Site DNS settings before trusting this certificate",
    ))
}

impl Service {
    fn restore_listener(self, before: Options) -> bool {
        self == Service::Upgrade && before.enabled
    }
}

impl Controller {
    pub(crate) fn certificate_helper(&self, sites: &Sites) -> Result<Option<u32>> {
        let root = sites.application_root();
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        let endpoint = Endpoint::system();
        let current = || {
            let health = endpoint.health(&[50, 51]).ok();
            select(
                root,
                is_account_default_root(root),
                health.is_none() && endpoint.installation_absent(),
                health,
            )
        };
        match current()? {
            Service::Isolated => Ok(None),
            Service::Ready(pid) => Ok(Some(pid)),
            service @ (Service::Install | Service::Upgrade) => {
                // With no stored preference, the hosts default depends on
                // enrollment. Preserve the pre-install switches as in install().
                let before = state.options(root)?;
                state.install_helper(root)?;
                if !root.join(FILE).try_exists()? {
                    state.persist(root, before)
                }
                // Replacing the daemon loses its in-memory DNS listener. Restore
                // an enabled zone before waiting on the OS trust dialog. The
                // normal post-save refresh coalesces a success by PID, names
                // and settings, or retries a separately recorded DNS failure.
                if service.restore_listener(before)
                    && let Err(err) = self.refresh_locked(sites, &mut state)
                {
                    eprintln!(
                        "Could not restore site DNS after Helper upgrade ({})",
                        err.code
                    );
                }
                match current()? {
                    Service::Ready(pid) => Ok(Some(pid)),
                    _ => Err(failure(
                        "The new Helper could not confirm site certificate support",
                    )),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn restore_only_an_enabled_listener_after_replacing_an_enrolled_daemon() {
        let enabled = Options {
            enabled: true,
            ..Options::default()
        };
        assert!(Service::Upgrade.restore_listener(enabled));
        assert!(!Service::Upgrade.restore_listener(Options {
            write_hosts: true,
            ..Options::default()
        }));
        for other in [Service::Install, Service::Ready(12), Service::Isolated] {
            assert!(!other.restore_listener(enabled));
        }
    }

    #[test]
    fn only_a_fresh_account_or_the_same_verified_root_can_upgrade() {
        let dir = Path::new("/private/fixture");
        let mut health = json!({"version":51,"siteNetworkRevision":2,"siteRoot":format!("{:x}",Sha256::digest(dir.as_os_str().as_encoded_bytes()))});
        assert_eq!(select(dir, true, true, None).unwrap(), Service::Install);
        assert_eq!(select(dir, false, true, None).unwrap(), Service::Isolated);
        assert!(select(dir, true, false, None).is_err());
        assert!(select(dir, true, false, Some((8, json!({"version":50})))).is_err());
        assert!(
            select(
                Path::new("/elsewhere"),
                true,
                false,
                Some((8, health.clone()))
            )
            .is_err()
        );
        assert_eq!(
            select(dir, true, false, Some((8, health.clone()))).unwrap(),
            Service::Upgrade
        );
        health["siteCARevision"] = json!(1);
        assert_eq!(
            select(dir, false, false, Some((9, health.clone()))).unwrap(),
            Service::Ready(9)
        );
        health["siteCARevision"] = json!(2);
        assert!(select(dir, true, false, Some((9, health))).is_err());
        assert!(!is_account_default_root(dir));
    }
}
