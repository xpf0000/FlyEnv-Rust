use super::*;
use flyenv_platform::discovery::{discover, version_components};

use flyenv_module_api::service::Installation;

pub(crate) fn version(bin: &Path) -> Result<String> {
    parse_version(flyenv_platform::process::version_output(bin, "-v")?)
}

fn parse_version((success, text): (bool, String)) -> Result<String> {
    text.split_whitespace()
        .filter_map(|token| token.split_once('/'))
        .find_map(|(name, version)| {
            let release = version.split('-').next()?;
            (success && matches!(name, "nginx" | "openresty" | "Tengine") && valid_version(release))
                .then_some(release)
        })
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", text))
}

pub(crate) fn valid_version(version: &str) -> bool {
    version_components(version).is_some()
}

impl NginxModule {
    pub(crate) fn discover_versions(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<flyenv_module_api::service::InstallationScan> {
        let permit = self.scans.start()?;
        let candidates = discover(
            "nginx",
            HOMEBREW_FORMULA,
            Some(&self.state.join("packages")),
            directories,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut report = flyenv_module_api::service::InstallationScan::default();
        for candidate in candidates {
            permit.check()?;
            let bin = candidate.bin;
            // A quarantined package remains available for recovery, never for launch.
            if bin
                .strip_prefix(&self.packages)
                .ok()
                .and_then(|p| p.iter().next())
                .is_some_and(|name| {
                    let name = name.to_string_lossy();
                    name.starts_with(".removal-") || name.starts_with(".transfer-")
                })
            {
                continue;
            }
            let version = self.cache.version(
                &bin,
                "nginx/-v/1",
                || permit.check(),
                valid_version,
                |path| parse_version(permit.version_output(path, "-v")?),
            );
            report.record(
                Installation {
                    components: Default::default(),
                    install_dir: candidate.install_dir,
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    aliases: candidate.aliases,
                    bin,
                    version: String::new(),
                    source: candidate.source.into(),
                    paths: BTreeMap::from([
                        ("configPath".into(), self.config()),
                        ("accessLog".into(), self.prefix().join("logs/access.log")),
                        ("errorLog".into(), self.prefix().join("logs/error.log")),
                    ]),
                },
                version,
            );
        }
        report.items.sort_by_key(|v| {
            (
                std::cmp::Reverse(version_components(&v.version)),
                v.source != "PoC",
            )
        });
        let mut latest = lock(&self.versions)?;
        permit.check()?;
        *latest = report
            .items
            .iter()
            .map(|v| (v.bin.clone(), v.clone()))
            .collect();
        Ok(report)
    }
    pub(crate) fn selected(&self, executable: &Path) -> Result<PathBuf> {
        let bin = executable.canonicalize()?;
        if !lock(&self.versions)?.contains_key(&bin) {
            return Err(Error::new(
                "selection",
                "Refresh versions and select a scanned executable",
            ));
        }
        // A persisted display value cannot authorize a later operation on this path.
        version(&bin)?;
        Ok(bin)
    }
}
