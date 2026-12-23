//! Kafka's distribution jars identify a release without launching a JVM.
//! Only layouts without either release jar use the bounded CLI probe.
use super::{KafkaModule, packages, releases::Publisher};
use flyenv_core::download::managed_zip::Publisher as _;
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan::{self, ScanPermit},
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch, lock};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::Ordering,
    time::Duration,
};

type DirectoryId = (u64, u64, i64, i64);

fn library_directory(bin: &Path) -> Result<PathBuf> {
    bin.parent()
        .and_then(Path::parent)
        .map(|root| root.join("libs"))
        .ok_or_else(|| Error::new("version", "Kafka installation has no parent directory"))
}

fn directory_id(dir: &Path) -> io::Result<Option<DirectoryId>> {
    match dir.metadata() {
        Ok(meta) => Ok(Some((
            meta.dev(),
            meta.ino(),
            meta.ctime(),
            meta.ctime_nsec(),
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) struct Install {
    version: String,
    launcher: Fingerprint,
    libs: PathBuf,
    directory: Option<DirectoryId>,
    evidence: PathBuf,
    identity: Fingerprint,
    managed: bool,
}

impl Install {
    pub(super) fn matches(&self, bin: &Path) -> bool {
        bin.canonicalize().ok().as_deref() == Some(bin)
            && Fingerprint::read(bin).ok().as_ref() == Some(&self.launcher)
            && directory_id(&self.libs).ok() == Some(self.directory)
            && self.evidence.canonicalize().ok().as_ref() == Some(&self.evidence)
            && Fingerprint::read(&self.evidence).ok().as_ref() == Some(&self.identity)
    }
}

fn version(value: &str) -> bool {
    version_components(value).is_some_and(|v| v.len() <= 4)
}

fn jar_version(path: &Path) -> Option<&str> {
    let stem = path.file_name()?.to_str()?.strip_suffix(".jar")?;
    let release = stem.strip_prefix("kafka-clients-").or_else(|| {
        let (scala, release) = stem.strip_prefix("kafka_2.")?.split_once('-')?;
        (!scala.is_empty() && scala.bytes().all(|b| b.is_ascii_digit())).then_some(release)
    })?;
    version(release).then_some(release)
}

fn cli_version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
    let mut command = Command::new("./kafka-topics.sh");
    command.arg("--version");
    if let Some(dir) = bin.parent() {
        command.current_dir(dir);
    }
    let output = permit.command_output(&mut command, Duration::from_secs(60))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let error = String::from_utf8_lossy(&output.stderr);
    if output.status.success()
        && let Some(value) = text
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .chain(error.split(|c: char| !c.is_ascii_digit() && c != '.'))
            .find(|s| version(s))
    {
        return Ok(value.into());
    }
    Err(Error::new(
        "version",
        format!(
            "Kafka topics --version failed ({}): {}",
            output.status,
            error.trim().chars().take(512).collect::<String>()
        ),
    ))
}

fn identify(
    bin: &Path,
    managed: bool,
    cache: &VersionCache,
    batch: &DirectoryBatch,
    permit: &ScanPermit<'_>,
) -> Result<Install> {
    let launcher = Fingerprint::read(bin)?;
    let libs = library_directory(bin)?;
    let directory = directory_id(&libs)?;
    let listing = directory
        .map(|_| batch.listing(&libs, || permit.check()))
        .transpose()?;
    let jar = listing
        .iter()
        .flat_map(|list| list.files())
        .filter_map(|path| jar_version(path).map(|v| (path, v)))
        .min_by_key(|(path, _)| *path);
    let (release, evidence, identity) = if let Some((jar, value)) = jar {
        (value.to_owned(), jar.to_owned(), Fingerprint::read(jar)?)
    } else {
        if managed {
            packages::verify_tree(bin)?;
        }
        let topics = bin.with_file_name("kafka-topics.sh");
        if !topics.is_file() || topics.canonicalize()? != topics {
            return Err(Error::new(
                "version",
                "No Kafka release JAR or adjacent kafka-topics.sh",
            ));
        }
        // A helper shared across updates can keep its inode when the launcher
        // or libs directory changes. Cache the entire source identity.
        type Cached = (String, Fingerprint, Option<DirectoryId>);
        let ((release, _, _), identity) = cache.probe_with_fingerprint(
            &topics,
            "kafka/topics-version/1",
            || permit.check(),
            |v: &Cached| version(&v.0) && v.1 == launcher && v.2 == directory,
            |path| cli_version(path, permit).map(|v| (v, launcher.clone(), directory)),
        )?;
        (release, topics, identity)
    };
    let install = Install {
        version: release,
        launcher,
        libs,
        directory,
        evidence,
        identity,
        managed,
    };
    if !install.matches(bin) {
        return Err(Error::new(
            "selection",
            "Kafka installation changed during scan",
        ));
    }
    Ok(install)
}

impl KafkaModule {
    pub(super) fn verified_version(&self, bin: &Path) -> Result<String> {
        self.check_root()?;
        let verified = lock(&self.verified)?;
        let install = verified
            .get(bin)
            .filter(|row| row.matches(bin))
            .ok_or_else(|| {
                Error::new("selection", "Refresh and select an installed Kafka version")
            })?;
        if install.managed && !packages::owned_bin(&self.owner, bin) {
            return Err(Error::new(
                "selection",
                "Kafka release changed during selection",
            ));
        }
        Ok(install.version.clone())
    }

    pub(super) fn external_installed(&self, version: &str) -> bool {
        self.verified.lock().is_ok_and(|rows| {
            rows.iter()
                .any(|(bin, row)| !row.managed && row.version == version && row.matches(bin))
        })
    }
}

impl InstallationProvider for KafkaModule {
    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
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
        self.check_root()?;
        let permit = self.scans.start()?;
        let revision = self.installation_revision();
        let layout = DiscoveryLayout {
            name: "kafka-server-start",
            formula: "kafka",
            alternatives: &[
                packages::BIN,
                "kafka-server-start.sh",
                "libexec/bin/kafka-server-start.sh",
            ],
            system_roots: &[],
        };
        let managed = self.owner.path.join(Publisher::DIRECTORY);
        let local_app = self.owner.path.with_file_name("app");
        let app = flyenv_platform::paths::ServerPaths::for_profile(
            self.owner
                .path
                .parent()
                .ok_or_else(|| Error::new("path", "Missing profile"))?,
        )?
        .map_or(&local_app, |p| &p.app);
        // Never let a symlink in our private packages root be canonicalized
        // into an external discovery candidate. Only admit exact release paths.
        let mut roots: Vec<_> = dirs
            .iter()
            .filter(|dir| !dir.starts_with(&self.owner.path))
            .cloned()
            .collect();
        roots.extend([app.join("kafka"), app.clone()]);
        let mut candidates =
            discover_with_layout(layout, None, &roots, &permit, &self.environment, batch)?;
        if managed.is_symlink() || (managed.try_exists()? && managed.canonicalize()? != managed) {
            return Err(Error::new("ownership", managed.display()));
        }
        if managed.is_dir() {
            let listing = batch.listing(&managed, || permit.check())?;
            let search = batch.search_path().directories(|| permit.check())?;
            let mut seen = std::collections::BTreeSet::new();
            for row in &candidates {
                seen.insert(row.bin.clone());
            }
            for dir in listing.directories() {
                permit.check()?;
                if dir.is_symlink()
                    || !dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(packages::valid)
                {
                    continue;
                }
                let bin = dir.join(packages::BIN);
                if !seen.insert(bin.clone()) {
                    continue;
                }
                candidates.push(flyenv_platform::discovery::Candidate {
                    bin,
                    install_dir: dir.to_owned(),
                    source: "PoC",
                    in_path: false,
                    in_environment: search.contains(&dir.join("bin")),
                    aliases: vec![],
                });
            }
        }
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            let bin = candidate.bin;
            let owned = bin.starts_with(&managed);
            if bin.starts_with(&self.owner.path) && !owned {
                continue;
            }
            let source = if owned {
                "PoC"
            } else if bin.starts_with(app) {
                "FlyEnv"
            } else {
                candidate.source
            };
            let found = (|| {
                let expected = owned
                    .then(|| packages::managed_version(&self.owner, &bin))
                    .transpose()?;
                let row = identify(&bin, owned, &self.cache, batch, &permit)?;
                if expected.is_some_and(|v| v != row.version) {
                    return Err(Error::new(
                        "version",
                        "Kafka JAR version differs from the managed release",
                    ));
                }
                let version = row.version.clone();
                verified.insert(bin.clone(), row);
                Ok(version)
            })();
            let mut components = BTreeMap::new();
            if let Ok(v) = &found {
                components.insert("num".into(), v.split('.').take(2).collect::<String>());
            }
            report.record(
                Installation {
                    bin,
                    install_dir: candidate.install_dir,
                    version: String::new(),
                    source: source.into(),
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    aliases: candidate.aliases,
                    components,
                    paths: Default::default(),
                },
                found,
            );
        }
        report
            .items
            .sort_by_cached_key(|row| Reverse(version_components(&row.version)));
        let mut current = lock(&self.verified)?;
        permit.check()?;
        if revision != self.installation_revision() {
            return Err(Error::new(
                "selection",
                "Kafka packages changed during scan",
            ));
        }
        self.bindings_ready
            .store(report.issues.is_empty(), Ordering::Release);
        *current = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) fn remember(kafka: &KafkaModule, bin: &Path) -> Result<()> {
    let permit = kafka.scans.start()?;
    let row = identify(
        bin,
        false,
        &kafka.cache,
        &DirectoryBatch::default(),
        &permit,
    )?;
    lock(&kafka.verified)?.insert(bin.into(), row);
    Ok(())
}
