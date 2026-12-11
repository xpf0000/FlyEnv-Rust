use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};
use std::time::Duration;

impl CaddyModule {
    pub(super) fn verified_bin(&self, path: &Path) -> Result<String> {
        let known = lock(&self.verified)?;
        let identity = known.get(path).ok_or_else(|| {
            Error::new(
                "selection",
                format!("Select a verified {} executable", self.engine.label()),
            )
        })?;
        if path.canonicalize().ok().as_deref() != Some(path)
            || Fingerprint::read(path).ok().as_ref() != Some(&identity.identity)
        {
            return Err(Error::new(
                "selection",
                format!(
                    "{} executable changed; refresh installations",
                    self.engine.label()
                ),
            ));
        }
        Ok(identity.version.clone())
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
            name: self.engine.manifest().type_flag,
            formula: self.engine.manifest().type_flag,
            alternatives: &[],
            system_roots: &[],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut result = InstallationScan::default();
        let mut known = BTreeMap::new();
        for candidate in candidates {
            let mut components = BTreeMap::new();
            let version = self
                .cache
                .version(
                    &candidate.bin,
                    match self.engine {
                        Engine::Caddy => "caddy/version/2",
                        Engine::FrankenPhp => "frankenphp/components/1",
                    },
                    || permit.check(),
                    |value| match self.engine {
                        Engine::Caddy => version_components(value).is_some(),
                        Engine::FrankenPhp => frankenphp::versions(value).is_some(),
                    },
                    |bin| {
                        let result = permit.command_output(
                            self.command(bin).arg(match self.engine {
                                Engine::Caddy => "version",
                                Engine::FrankenPhp => "--version",
                            }),
                            Duration::from_secs(5),
                        )?;
                        if self.engine == Engine::FrankenPhp {
                            let banner = format!(
                                "{} {}",
                                String::from_utf8_lossy(&result.stdout),
                                String::from_utf8_lossy(&result.stderr)
                            );
                            return result
                                .status
                                .success()
                                .then(|| frankenphp::banner(&banner))
                                .flatten()
                                .ok_or_else(|| {
                                    Error::new(
                                        "version",
                                        "Expected FrankenPHP, PHP and Caddy versions",
                                    )
                                });
                        }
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
                    let version = if self.engine == Engine::FrankenPhp {
                        let (main, fields) = frankenphp::versions(&version).ok_or_else(|| {
                            Error::new("version", "Invalid cached FrankenPHP version")
                        })?;
                        components = fields;
                        main.to_owned()
                    } else {
                        version
                    };
                    known.insert(
                        candidate.bin.clone(),
                        Verified {
                            identity: Fingerprint::read(&candidate.bin)?,
                            version: version.clone(),
                        },
                    );
                    Ok(version)
                });
            result.record(
                Installation {
                    components,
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
