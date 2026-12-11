use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};
use std::time::Duration;

impl CaddyModule {
    pub(super) fn verified_bin(&self, path: &Path) -> Result<()> {
        let known = lock(&self.verified)?;
        let identity = known
            .get(path)
            .ok_or_else(|| Error::new("selection", "Select a verified Caddy executable"))?;
        if path.canonicalize().ok().as_deref() != Some(path)
            || Fingerprint::read(path).ok().as_ref() != Some(identity)
        {
            return Err(Error::new(
                "selection",
                "Caddy executable changed; refresh installations",
            ));
        }
        Ok(())
    }
}

impl InstallationProvider for CaddyModule {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }

    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }

    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        self.owner.create_subdirectory(Path::new("home"))?;
        let layout = DiscoveryLayout {
            name: "caddy",
            formula: "caddy",
            alternatives: &[],
            system_roots: &[],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut result = InstallationScan::default();
        let mut known = BTreeMap::new();
        for candidate in candidates {
            let version = self
                .cache
                .version(
                    &candidate.bin,
                    "caddy/version/2",
                    || permit.check(),
                    |value| version_components(value).is_some(),
                    |bin| {
                        let result = permit.command_output(
                            self.command(bin).arg("version"),
                            Duration::from_secs(5),
                        )?;
                        String::from_utf8_lossy(&result.stdout)
                            .split_whitespace()
                            .next()
                            .and_then(|value| value.strip_prefix('v'))
                            .filter(|value| {
                                result.status.success() && version_components(value).is_some()
                            })
                            .map(str::to_owned)
                            .ok_or_else(|| Error::new("version", "Expected caddy version"))
                    },
                )
                .and_then(|version| {
                    known.insert(candidate.bin.clone(), Fingerprint::read(&candidate.bin)?);
                    Ok(version)
                });
            result.record(
                Installation {
                    bin: candidate.bin,
                    version: String::new(),
                    install_dir: candidate.install_dir,
                    source: candidate.source.into(),
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    aliases: candidate.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        result
            .items
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut accepted = lock(&self.verified)?;
        permit.check()?;
        *accepted = known;
        Ok(result)
    }
}
