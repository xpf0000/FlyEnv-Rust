use super::*;
impl CaddyModule {
    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let active = self.status()?;
                if matches!(
                    active.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) && active.bin.as_ref().is_some_and(|bin| bin.starts_with(dir))
                {
                    if active.state != Phase::Running || identity.is_none() {
                        return Err(Error::new("running", "Stop Caddy before removal"));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
}
impl VersionProvider for CaddyModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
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
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the Caddy release before removal"))?;
        self.remove_package(version, Some(identity))
    }
}
