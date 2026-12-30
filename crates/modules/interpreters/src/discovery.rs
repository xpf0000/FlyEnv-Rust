use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_port_binaries, version_components},
    scan,
};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    process::{Command, Output},
    time::Duration,
};

impl Runtime {
    fn version_arg(self) -> &'static str {
        match self {
            Self::Ruby => "-v",
            Self::Flutter
            | Self::Perl
            | Self::DotNet
            | Self::Rust
            | Self::SwooleCli
            | Self::RoadRunner => "--version",
            Self::Erlang => "-version",
            Self::Zig => "version",
        }
    }

    fn banner(self, line: &str) -> Option<String> {
        let marker = match self {
            Self::Flutter => return flutter_probe::parse(line),
            Self::RoadRunner => return roadrunner_probe::parse(line),
            Self::SwooleCli => return swoole_probe::parse(line),
            Self::DotNet => return dotnet_probe::sdk_version(line),
            Self::Ruby => "ruby ",
            Self::Rust => "rustc ",
            Self::Perl => "v",
            Self::Erlang => "version ",
            Self::Zig => return zig_release::installed_key(line).map(|_| line.to_owned()),
        };
        line.match_indices(marker).find_map(|(at, _)| {
            let digits = line[at + marker.len()..]
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()?;
            let parts = digits
                .split('.')
                .take(5)
                .take_while(|n| !n.is_empty())
                .collect::<Vec<_>>();
            let version = version_components(&parts.join("."))?;
            Some(
                version
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join("."),
            )
        })
    }

    pub(super) fn parse(self, output: Output) -> Result<String> {
        let out = String::from_utf8_lossy(&output.stdout);
        let err = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            let reason = err
                .lines()
                .chain(out.lines())
                .find(|s| !s.trim().is_empty())
                .unwrap_or("");
            return Err(Error::new(
                "probe",
                format!(
                    "{} {} ({}): {}",
                    self.id(),
                    self.version_arg(),
                    output.status,
                    reason.chars().take(256).collect::<String>()
                ),
            ));
        }
        if self == Self::Zig {
            return self
                .banner(out.trim())
                .ok_or_else(|| Error::new("version", "Invalid Zig version output"));
        }
        out.lines()
            .chain(err.lines())
            .find_map(|line| self.banner(line))
            .ok_or_else(|| {
                Error::new(
                    "version",
                    format!("Executable did not report a {} version", self.id()),
                )
            })
    }
}

fn ruby_bin(name: &str) -> bool {
    name.strip_prefix("ruby")
        .and_then(version_components)
        .is_some_and(|v| v.len() == 2)
}
fn perl_bin(name: &str) -> bool {
    name == "perl5"
        || name
            .strip_prefix("perl")
            .and_then(version_components)
            .is_some_and(|v| v[0] == 5)
}

impl InstallationProvider for InterpreterModule {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }
    fn installation_revision(&self) -> u64 {
        self.archive.as_ref().map_or(0, |a| a.revision())
    }
    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        self.scans.with_owner(|| self.discover(dirs, batch))
    }
}

impl InterpreterModule {
    pub(super) fn discover_binding(&self, bin: &Path) -> Result<()> {
        self.scans.with_owner(|| {
            if !lock(&self.verified)?.contains_key(bin) {
                self.environment.generation();
                self.discover(&self.get_preferences()?.dirs, &Default::default())?
                    .verified()?;
            }
            Ok(())
        })
    }

    fn discover(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let name = match self.runtime {
            Runtime::RoadRunner => "rr",
            Runtime::Erlang => "erl",
            Runtime::Rust => "rustc",
            _ => self.runtime.id(),
        };
        let rust_dirs = if self.runtime == Runtime::Rust {
            rust_roots::search_dirs(batch, &permit)?
        } else {
            Vec::new()
        };
        let system_roots = match self.runtime {
            Runtime::Ruby | Runtime::Erlang => vec![(Path::new("/opt/local/lib"), "MacPorts")],
            Runtime::Rust => rust_dirs
                .iter()
                .map(|(dir, source)| (dir.as_path(), *source))
                .collect(),
            _ => Vec::new(),
        };
        let layout = DiscoveryLayout {
            name,
            formula: self.runtime.id(),
            alternatives: if self.runtime == Runtime::SwooleCli {
                &[
                    "swoole-cli",
                    "bin/swoole-cli",
                    "runtime/swoole-cli/swoole-cli",
                ]
            } else {
                &[]
            },
            system_roots: &system_roots,
        };
        let packages = self.projects.root().join("packages");
        let rows = if self.runtime == Runtime::Flutter {
            self.flutter_candidates(dirs, batch, &permit)?.0
        } else {
            discover_with_port_binaries(
                layout,
                self.archive.as_ref().map(|_| packages.as_path()),
                dirs,
                &permit,
                &self.environment,
                batch,
                match self.runtime {
                    Runtime::Ruby => Some(ruby_bin),
                    Runtime::Perl => Some(perl_bin),
                    Runtime::Flutter
                    | Runtime::Erlang
                    | Runtime::Zig
                    | Runtime::DotNet
                    | Runtime::Rust
                    | Runtime::RoadRunner
                    | Runtime::SwooleCli => None,
                },
            )?
        };
        let mut verified = BTreeMap::new();
        let mut report = InstallationScan::default();
        let rule = match self.runtime {
            Runtime::Flutter => "flutter/--version/1",
            Runtime::RoadRunner => "rr/--version/version/1",
            Runtime::SwooleCli => "swoole-cli/ri-swoole/1",
            Runtime::Ruby => "ruby/-v/1",
            Runtime::Perl => "perl/--version/1",
            Runtime::Erlang => "erl/-version/1",
            Runtime::Zig => "zig/version/2",
            Runtime::DotNet => "dotnet/--version/--info/1",
            Runtime::Rust => "rustc/--version/1",
        };
        let home = self.projects.root().join("probe-home");
        if home.canonicalize()? != home {
            return Err(Error::new("ownership", "Invalid runtime probe directory"));
        }
        let version_key = |version: &str| match self.runtime {
            Runtime::Zig => zig_release::installed_key(version),
            Runtime::DotNet => dotnet_probe::version_key(version),
            _ => version_components(version),
        };
        let dispatcher = if self.runtime == Runtime::Rust {
            rust_roots::Dispatcher::detect()
        } else {
            None
        };
        for row in rows {
            // A rustup proxy can select a different compiler without changing
            // its inode. Bind the real toolchain underneath RUSTUP_HOME instead.
            if self.runtime == Runtime::Rust
                && (row.bin.ends_with("rustup")
                    || dispatcher
                        .as_ref()
                        .is_some_and(|proxy| proxy.matches(&row.bin)))
            {
                continue;
            }
            // Discovery resolves symlinks before returning paths. An external target
            // found through managed storage still needs a matching receipt.
            if let Some(archive) = &self.archive
                && (row.source == "PoC" || row.bin.starts_with(&packages))
                && !archive.owns(&packages, &row.bin)
            {
                continue;
            }
            let command = |bin: &Path| {
                let mut command = Command::new(bin);
                command
                    .env_clear()
                    .current_dir(bin.parent().unwrap_or(&home))
                    .env("HOME", &home)
                    .env("TMPDIR", &home)
                    .env("PATH", "/usr/bin:/bin");
                command
            };
            let mut flutter_metadata = None;
            let detected = if self.runtime == Runtime::Flutter {
                self.flutter_lease(&row.bin)
                    .and_then(|_lease| {
                        flutter_probe::probe(
                            &self.cache,
                            &permit,
                            &row.bin,
                            rule,
                            command(&row.bin),
                        )
                    })
                    .map(|(cached, identity)| {
                        flutter_metadata = Some(cached.metadata);
                        (cached.version, identity)
                    })
            } else if self.runtime == Runtime::SwooleCli {
                let repair = || -> Result<Option<Arc<()>>> {
                    let Some(archive) = self
                        .archive
                        .as_ref()
                        .filter(|_| row.bin.starts_with(&packages))
                    else {
                        return Ok(None);
                    };
                    let lease = archive.lease(&row.bin)?;
                    if !archive.owns(&packages, &row.bin) {
                        return Err(Error::new("ownership", row.bin.display()));
                    }
                    permit.check()?;
                    let root = row
                        .bin
                        .parent()
                        .ok_or_else(|| Error::new("path", row.bin.display()))?;
                    swoole_release::runtime_files(root, root, || {
                        permit.check()?;
                        if !archive.owns(&packages, &row.bin) {
                            return Err(Error::new("ownership", row.bin.display()));
                        }
                        Ok(permit.check()?)
                    })?;
                    Ok(Some(lease))
                };
                repair().and_then(|_lease| {
                    swoole_probe::probe(&self.cache, &permit, &row.bin, rule, || command(&row.bin))
                })
            } else {
                self.cache.probe_with_fingerprint(
                    &row.bin,
                    rule,
                    || permit.check(),
                    |v: &String| version_key(v).is_some(),
                    |bin| {
                        let command = || command(bin);
                        if self.runtime == Runtime::RoadRunner {
                            return roadrunner_probe::detect(&permit, command);
                        }
                        if self.runtime == Runtime::DotNet {
                            return dotnet_probe::detect(&permit, command);
                        }
                        // An Intel rustc moved into its managed directory can
                        // require a second cold Rosetta translation after staging.
                        let seconds = if self.runtime == Runtime::Rust
                            && rust_release::translated_managed_release(bin, &packages)
                        {
                            24
                        } else {
                            5
                        };
                        let out = permit.isolated_output(
                            command().arg(self.runtime.version_arg()),
                            Duration::from_secs(seconds),
                        )?;
                        self.runtime.parse(out)
                    },
                )
            };
            let version = detected.map(|(version, identity)| {
                verified.insert(
                    row.bin.clone(),
                    Installed {
                        version: version.clone(),
                        dir: row.install_dir.clone(),
                        identity,
                        flutter_metadata,
                    },
                );
                version
            });
            report.record(
                Installation {
                    components: Default::default(),
                    install_dir: row.install_dir,
                    bin: row.bin,
                    version: String::new(),
                    in_path: row.in_path,
                    in_environment: row.in_environment,
                    source: row.source.into(),
                    aliases: row.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|r| std::cmp::Reverse(version_key(&r.version)));
        let mut current = lock(&self.verified)?;
        permit.check()?;
        *current = verified;
        Ok(report)
    }
}
