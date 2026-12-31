use super::*;
use flyenv_core::download::managed_zip::Publisher as _;
use flyenv_core::download::{Progress, managed_zip};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};

pub(super) type Packages = managed_zip::Packages<releases::Publisher>;

impl VersionProvider for RnacosModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.snapshot()
    }
    fn progress_for(&self, version: &str) -> Result<Progress> {
        self.packages.transfer_for(Some(version))?.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, version: &str) -> Result<()> {
        if let Some(warning) = self.remove_package(version, None)? {
            return Err(Error::new("cleanup", warning));
        }
        Ok(())
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the R-Nacos version before removal"))?;
        self.remove_package(version, Some(identity))
    }
}

impl RnacosModule {
    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        use flyenv_module_api::service::ServiceAction;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let status = self.status()?;
                let active = matches!(
                    status.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) || lock(&self.service)?.has_child();
                if active && status.bin.as_ref().is_none_or(|b| b.starts_with(dir)) {
                    let bin = dir.join(releases::Publisher::EXECUTABLE);
                    if identity.is_none()
                        || status.bin.as_ref() != Some(&bin)
                        || status.state != Phase::Running
                    {
                        return Err(Error::new(
                            "running",
                            "Stop this R-Nacos member before uninstalling",
                        ));
                    }
                    self.verify_active_owner(ServiceAction::Stop, Some(&bin))?;
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "R-Nacos is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}
