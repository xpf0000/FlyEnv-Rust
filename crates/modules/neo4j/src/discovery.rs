use super::{Neo4jModule, policy, releases::Community};
use flyenv_core::download::managed_zip::{Packages, Publisher};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    command::{check_active, command_output},
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan::{self, ScanPermit},
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch, lock};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::Ordering,
    time::Duration,
};

#[derive(Clone)]
pub(super) struct Distribution {
    pub version: String,
    pub root: PathBuf,
    launcher: Fingerprint,
    jar: PathBuf,
    library: Fingerprint,
}

impl Distribution {
    pub fn matches(&self, bin: &Path) -> bool {
        bin.canonicalize().ok().as_deref() == Some(bin)
            && Fingerprint::read(bin).ok().as_ref() == Some(&self.launcher)
            && self.jar.canonicalize().ok().as_deref() == Some(self.jar.as_path())
            && Fingerprint::read(&self.jar).ok().as_ref() == Some(&self.library)
    }
}

impl InstallationProvider for Neo4jModule {
    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
    }

    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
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
        let layout = DiscoveryLayout {
            name: "neo4j",
            formula: "neo4j",
            alternatives: &["libexec/bin/neo4j"],
            system_roots: &[],
        };
        let packages = self.owner.path.join(Community::DIRECTORY);
        let candidates = discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            if candidate.source == "PoC"
                && !Packages::<Community>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = identify(&candidate.bin, batch, &permit).and_then(|image| {
                let allowed = policy::java_majors(&image.version);
                if allowed.is_empty() {
                    return Err(Error::new(
                        "version",
                        format!(
                            "Neo4j {} is not supported; minimum version is {}",
                            image.version,
                            policy::MINIMUM
                        ),
                    ));
                }
                let release = image.version.clone();
                verified.insert(candidate.bin.clone(), image);
                Ok(release)
            });
            let install_dir = verified
                .get(&candidate.bin)
                .map_or(candidate.install_dir, |entry| entry.root.clone());
            report.record(
                Installation {
                    version: String::new(),
                    bin: candidate.bin,
                    install_dir,
                    source: candidate.source.into(),
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    aliases: candidate.aliases,
                    components: Default::default(),
                    paths: Default::default(),
                },
                found,
            );
        }
        report
            .items
            .sort_by_cached_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut current = lock(&self.verified)?;
        permit.check()?;
        *current = verified;
        Ok(report)
    }
}

impl Neo4jModule {
    pub(super) fn verify_launcher(
        &self,
        bin: &Path,
        release: &Distribution,
        java: &Path,
    ) -> Result<()> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let reported = self.cache.version(
            bin,
            "neo4j/version/1",
            check_active,
            |version| version == release.version,
            |bin| {
                let mut command = Command::new(bin);
                command
                    .env_clear()
                    .current_dir(&release.root)
                    .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
                    .env("HOME", &home)
                    .env("NEO4J_HOME", &release.root)
                    .env("JAVA_HOME", java)
                    .arg("version");
                version(command_output(&mut command, Duration::from_secs(15))?)
            },
        )?;
        if reported != release.version {
            return Err(Error::new(
                "version",
                "Neo4j launcher does not match its distribution",
            ));
        }
        Ok(())
    }
}

fn identify(bin: &Path, batch: &DirectoryBatch, permit: &ScanPermit<'_>) -> Result<Distribution> {
    let root = bin
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| Error::new("version", "Missing Neo4j installation directory"))?;
    let files = batch.listing(&root.join("lib"), || permit.check())?;
    let mut jars = files.files().filter_map(|path| {
        let name = path.file_name()?.to_str()?;
        let release = name.strip_prefix("neo4j-")?.strip_suffix(".jar")?;
        version_components(release)
            .filter(|parts| parts.len() == 3)
            .map(|_| (release, path))
    });
    let (version, jar) = jars
        .next()
        .ok_or_else(|| Error::new("version", "No Neo4j release library in this installation"))?;
    if jars.next().is_some() || jar.canonicalize()? != jar {
        return Err(Error::new("version", "Neo4j release library is ambiguous"));
    }
    Ok(Distribution {
        version: version.into(),
        root: root.into(),
        launcher: Fingerprint::read(bin)?,
        jar: jar.to_owned(),
        library: Fingerprint::read(jar)?,
    })
}

fn version(output: std::process::Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = stdout.lines().chain(stderr.lines()).find_map(|line| {
        let line = line.trim().to_ascii_lowercase();
        let value = line
            .strip_prefix("neo4j version ")
            .or_else(|| line.strip_prefix("neo4j "))
            .unwrap_or(&line);
        version_components(value)
            .filter(|parts| parts.len() == 3)
            .map(|_| value.to_owned())
    });
    if let (true, Some(version)) = (output.status.success(), version) {
        Ok(version)
    } else {
        Err(Error::new("version", "Expected a Neo4j version banner"))
    }
}

#[test]
fn managed_files_use_verified_distribution_without_creating_an_instance() -> Result<()> {
    use flyenv_module_api::module::SoftwareModule;
    use std::{fs, sync::Arc};
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = Neo4jModule::new(
        &root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        )),
        Default::default(),
        Arc::new(|_| panic!("No Java query expected")),
    )?;
    let release = root.join("distribution");
    fs::create_dir(&release)?;
    let bin = release.join("neo4j");
    let jar = release.join("neo4j-5.26.0.jar");
    fs::write(&bin, b"fixture")?;
    fs::write(&jar, b"fixture")?;
    lock(&db.verified)?.insert(
        bin.clone(),
        Distribution {
            version: "5.26.0".into(),
            root: release.clone(),
            launcher: Fingerprint::read(&bin)?,
            library: Fingerprint::read(&jar)?,
            jar,
        },
    );
    let dir = root
        .join("neo4j/instances")
        .join(super::settings::instance_key(&release)?);
    assert!(db.managed_files(Some("5.26.0"), None, false)?.is_empty());
    assert_eq!(
        db.managed_files(None, Some(&bin), false)?,
        vec![("neo4j.conf".into(), dir.join("conf/neo4j.conf"))]
    );
    let logs = db.managed_files(Some("5.26.0"), Some(&bin), true)?;
    assert_eq!(logs.len(), 4);
    assert_eq!(logs[0].1, dir.join("logs/start-out.log"));
    assert_eq!(logs[3].1, dir.join("logs/debug.log"));
    assert!(!root.join("neo4j/instances").exists());
    Ok(())
}
