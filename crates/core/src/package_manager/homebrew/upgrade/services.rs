use super::{HomebrewCoordinator, Installation, ServiceTarget, Snapshot};
use flyenv_module_api::service::Phase;
use flyenv_shared::{Error, Result};
use std::collections::BTreeSet;

impl Snapshot {
    pub(super) fn installation(&self) -> Installation {
        Installation {
            prefix: self.identity.prefix.clone(),
            cellar: self.identity.cellar.clone(),
            racks: Some(self.affected_racks.clone()),
            independent: vec![],
        }
    }
}

impl HomebrewCoordinator {
    pub(super) fn targets(
        &self,
        scope: &Installation,
        automatic: StopMode,
    ) -> Result<Vec<ServiceTarget>> {
        self.check_clients(scope)?;
        let mut targets = Vec::new();
        let mut manual = BTreeSet::new();
        let services = self
            .services
            .as_ref()
            .ok_or_else(|| Error::new("service", "Unknown service ownership"))?;
        for owned in services()? {
            let status = owned.status;
            if status.pid.is_none() && matches!(status.state, Phase::Stopped | Phase::Error) {
                continue;
            }
            if !scope.contains(status.bin.as_deref()) {
                continue;
            }
            let unresolved = || {
                Error::new(
                    "service",
                    format!(
                        "Cannot verify running service installation: {}",
                        owned.module
                    ),
                )
            };
            let bin = status
                .bin
                .filter(|bin| bin.is_absolute())
                .ok_or_else(unresolved)?;
            let resolved = bin.canonicalize().map_err(|_| unresolved())?;
            let version = owned
                .version
                .or_else(|| {
                    resolved
                        .strip_prefix(&scope.cellar)
                        .ok()?
                        .iter()
                        .nth(1)?
                        .to_str()
                        .map(String::from)
                })
                .unwrap_or_else(|| bin.display().to_string());
            if automatic == StopMode::Manual || !owned.supports_upgrade_stop {
                manual.insert(format!("{} {version}", owned.module));
                continue;
            }
            if status.state != Phase::Running || status.generation == 0 {
                return Err(unresolved());
            }
            let pid = status.pid.filter(|pid| *pid > 0).ok_or_else(unresolved)?;
            targets.push(ServiceTarget {
                module: owned.module.into(),
                version,
                bin,
                pid,
                generation: status.generation,
            });
        }
        if !manual.is_empty() {
            return Err(Error::new(
                "manualStop",
                manual.into_iter().collect::<Vec<_>>().join(", "),
            ));
        }
        targets.sort_by(|a, b| (&a.module, &a.bin, a.pid).cmp(&(&b.module, &b.bin, b.pid)));
        Ok(targets)
    }
}

#[derive(PartialEq, Eq)]
pub(super) enum StopMode {
    Manual,
    ConfirmedOwners,
}

pub(super) fn stop_all(
    targets: &[ServiceTarget],
    stop: &dyn Fn(&ServiceTarget) -> Result<()>,
) -> Result<()> {
    let mut errors = Vec::new();
    for target in targets {
        flyenv_platform::command::check_active()?;
        if let Err(e) = stop(target) {
            errors.push(format!("{} {}: {}", target.module, target.version, e));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(Error::new("upgradeStop", errors.join("\n")))
    }
}
