//! FlyEnv macOS feed and the Apache Tomcat tarball layout.
use super::*;
use flyenv_core::download::{InstallContext, Progress, github_release, managed_zip};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};
use flyenv_shared::{
    Error,
    archive::{Format, unpack_cancellable},
};

pub(super) type Packages = managed_zip::Packages<ApacheTomcat>;

#[derive(Default)]
pub(super) struct ApacheTomcat;

impl managed_zip::Publisher for ApacheTomcat {
    const BIN: &'static str = "tomcat";
    const EXECUTABLE: &'static str = "bin/catalina.sh";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn url(version: &str) -> String {
        let major = version.split('.').next().unwrap_or_default();
        format!(
            "https://dlcdn.apache.org/tomcat/tomcat-{major}/v{version}/bin/apache-tomcat-{version}.tar.gz"
        )
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        match github_release::catalog_for(cache, Self::BIN, Self::url) {
            Err(error) if matches!(error.code, "network" | "catalog") => Ok(Vec::new()),
            result => result,
        }
    }
    fn flyenv_dirs(version: &str) -> Vec<PathBuf> {
        vec![format!("static-tomcat-{version}").into()]
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(format!("apache-tomcat-{version}"))
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(archive, staging, Self::ARCHIVE.0, 512 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn verify(ctx: &InstallContext, root: &Path, _: &str) -> Result<()> {
        for file in discovery::INSTALLATION_FILES {
            ctx.ensure_active()?;
            flyenv_core::files::checked_private_file(&root.join(file), root)?;
        }
        Ok(())
    }
}

impl VersionProvider for TomcatModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        if !cfg!(target_os = "macos") {
            return Err(Error::new(
                "unsupported_capability",
                "Tomcat macOS releases",
            ));
        }
        let mut rows = self.packages.catalog(&self.owner)?;
        for row in rows.iter_mut().filter(|row| !row.managed) {
            match self
                .packages
                .inspect_installation(&self.owner, &row.version)
            {
                Ok(Some(identity)) => {
                    row.installed = true;
                    row.managed = true;
                    row.removal_identity = Some(identity);
                }
                Ok(None) => {}
                Err(error) if matches!(error.code, "missing" | "ownership") => {}
                Err(error) => return Err(error),
            }
        }
        Ok(rows)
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
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the selected Tomcat installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let token = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the Tomcat version before removal"))?;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            Some(token),
            |dir, verify| {
                self.protect_bases(dir)?;
                let status = self.status()?;
                if lock(&self.service)?.has_child()
                    && status.bin.as_ref().is_none_or(|bin| bin.starts_with(dir))
                {
                    if status.state != Phase::Running
                        || status.bin.as_ref() != Some(&dir.join("bin/catalina.sh"))
                    {
                        return Err(Error::new("running", "Stop Tomcat before uninstalling"));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "Tomcat is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use managed_zip::Publisher;

    #[test]
    fn official_tarball_and_legacy_directory_are_version_specific() {
        assert_eq!(
            ApacheTomcat::url("10.1.63"),
            "https://dlcdn.apache.org/tomcat/tomcat-10/v10.1.63/bin/apache-tomcat-10.1.63.tar.gz"
        );
        assert!(!ApacheTomcat::valid("../10.1.63"));
        assert_eq!(
            ApacheTomcat::flyenv_dirs("9.0.120"),
            [PathBuf::from("static-tomcat-9.0.120")]
        );
    }
}
