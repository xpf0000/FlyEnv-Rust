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
    #[cfg(target_os = "macos")]
    fn installation_revision(&self) -> u64 {
        self.packages.revision()
    }
    #[cfg(target_os = "macos")]
    fn check_command_target(&self, bin: &Path) -> Result<()> {
        self.verified_bin(bin).map(drop)
    }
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
        #[cfg(target_os = "macos")]
        let packages = self.owner.path.join(self.packages.directory());
        #[cfg(not(target_os = "macos"))]
        let managed = None;
        #[cfg(target_os = "macos")]
        let managed = Some(packages.as_path());
        let candidates =
            discover_with_layout(layout, managed, dirs, &permit, &self.environment, batch)?;
        let mut result = InstallationScan::default();
        let mut known = BTreeMap::new();
        for candidate in candidates {
            #[cfg(target_os = "macos")]
            if (candidate.source == "PoC" || candidate.bin.starts_with(&packages))
                && !self.packages.owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let mut components = BTreeMap::new();
            let version = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    match self.engine {
                        Engine::Caddy => "caddy/version/2",
                        // The first rule could cache a partial Caddy version at a stream boundary.
                        Engine::FrankenPhp => "frankenphp/components/2",
                    },
                    || permit.check(),
                    |value: &String| match self.engine {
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
                            // Legacy binVersionRaw concatenates stdout and stderr verbatim.
                            let banner = format!(
                                "{}{}",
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
                        parse_version(result)
                    },
                )
                .and_then(|(version, identity)| {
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
                            identity,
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

pub(super) fn probe_in(bin: &Path, home: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(bin);
    command
        .current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .arg("version");
    command
}
pub(super) fn parse_version(output: std::process::Output) -> Result<String> {
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .next()
        .and_then(|s| s.strip_prefix('v'))
        .filter(|s| output.status.success() && version_components(s).is_some())
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", "Expected caddy version"))
}
pub(super) fn installed(directory: &Path, name: &str, timeout: Duration) -> Result<Option<String>> {
    if !name
        .strip_prefix("caddy")
        .is_some_and(|suffix| suffix.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::new("catalogFormat", "Unexpected Caddy port name"));
    }
    let bin = directory.join(name);
    if !bin.try_exists()? {
        return Ok(None);
    }
    let home = tempfile::tempdir()?;
    let mut probe = probe_in(&bin, home.path());
    let out =
        flyenv_platform::command::command_output(&mut probe, timeout.min(Duration::from_secs(8)))
            .map_err(|error| match error.kind() {
            std::io::ErrorKind::Interrupted => Error::new("closing", error),
            std::io::ErrorKind::TimedOut => Error::new("managerTimeout", error),
            _ => Error::new("managerFailed", error),
        })?;
    parse_version(out).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn live_port_probe_only_runs_caddy_and_never_reuses_old_results() {
        let dir = tempfile::tempdir().unwrap();
        let read = |name| installed(dir.path(), name, Duration::from_secs(2));
        let bin = dir.path().join("caddy12");
        assert!(read("caddy12").unwrap().is_none());
        assert!(read("caddy/../caddy12").is_err());
        for version in ["1.22.7", "2.1.1"] {
            fs::write(
                &bin,
                format!("#!/bin/sh\ntest \"$*\" = version || exit 2\necho 'v{version}'\n"),
            )
            .unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
            assert_eq!(read("caddy12").unwrap().as_deref(), Some(version));
        }
        fs::write(&bin, "#!/bin/sh\nexit 3\n").unwrap();
        assert!(read("caddy12").is_err());
    }
}
