use super::*;
use super::{franken_release::FrankenRelease, releases::CaddyRelease};
use flyenv_core::download::Transfer;

pub(super) enum EnginePackages {
    Caddy(Packages<CaddyRelease>),
    Franken(Packages<FrankenRelease>),
}

impl EnginePackages {
    pub(super) fn new(engine: Engine) -> Self {
        match engine {
            Engine::Caddy => Self::Caddy(Packages::default()),
            Engine::FrankenPhp => Self::Franken(Packages::default()),
        }
    }

    pub(super) fn directory(&self) -> &'static str {
        match self {
            Self::Caddy(_) => CaddyRelease::DIRECTORY,
            Self::Franken(_) => FrankenRelease::DIRECTORY,
        }
    }

    pub(super) fn owned_bin(&self, root: &Path, bin: &Path) -> bool {
        match self {
            Self::Caddy(_) => Packages::<CaddyRelease>::owned_bin(root, bin),
            Self::Franken(_) => Packages::<FrankenRelease>::owned_bin(root, bin),
        }
    }

    pub(super) fn transfer(&self) -> &Transfer {
        match self {
            Self::Caddy(p) => &p.transfer,
            Self::Franken(p) => &p.transfer,
        }
    }

    pub(super) fn revision(&self) -> u64 {
        let revision = match self {
            Self::Caddy(p) => &p.revision,
            Self::Franken(p) => &p.revision,
        };
        revision.load(std::sync::atomic::Ordering::Acquire)
    }
}

impl CaddyModule {
    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let before = |dir: &Path, verify: &dyn Fn() -> Result<()>| {
            let active = self.status()?;
            if matches!(
                active.state,
                Phase::Starting | Phase::Running | Phase::Stopping
            ) && active.bin.as_ref().is_some_and(|bin| bin.starts_with(dir))
            {
                if active.state != Phase::Running || identity.is_none() {
                    return Err(Error::new(
                        "running",
                        format!("Stop {} before removal", self.engine.label()),
                    ));
                }
                verify()?;
                self.stop(ServiceAction::Stop)?;
            }
            Ok(())
        };
        match &self.packages {
            EnginePackages::Caddy(p) => {
                p.remove(&self.owner, &self.operation, version, identity, before)
            }
            EnginePackages::Franken(p) => {
                p.remove(&self.owner, &self.operation, version, identity, before)
            }
        }
    }
}
impl VersionProvider for CaddyModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        match &self.packages {
            EnginePackages::Caddy(p) => p.catalog(&self.owner),
            EnginePackages::Franken(p) => franken_release::catalog(p, &self.owner),
        }
    }
    fn install(&self, version: &str) -> Result<Progress> {
        match &self.packages {
            EnginePackages::Caddy(p) => p.install(&self.owner, version),
            EnginePackages::Franken(p) => p.install(&self.owner, version),
        }
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer().snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer().cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        if let Some(warning) = self.remove_package(version, None)? {
            Err(Error::new("cleanup", warning))
        } else {
            Ok(())
        }
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity.ok_or_else(|| {
            Error::new(
                "ownership",
                format!("Refresh the {} release before removal", self.engine.label()),
            )
        })?;
        self.remove_package(version, Some(identity))
    }
}
