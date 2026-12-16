use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

const TOOLS: [&str; 4] = ["pg_ctl", "postgres", "initdb", "psql"];
#[derive(Clone)]
pub(super) struct Install {
    pub version: String,
    fingerprints: BTreeMap<PathBuf, Fingerprint>,
}
impl Install {
    fn new(bin: &Path, version: String) -> Result<Self> {
        let parent = bin
            .parent()
            .ok_or_else(|| Error::new("path", bin.display()))?;
        let mut fingerprints = BTreeMap::new();
        for name in TOOLS {
            let path = parent.join(name);
            if path.canonicalize().ok().as_deref() != Some(&path) {
                return Err(Error::new(
                    "installation",
                    format!("Missing or redirected PostgreSQL tool: {}", path.display()),
                ));
            }
            fingerprints.insert(path.clone(), Fingerprint::read(&path)?);
        }
        Ok(Self {
            version,
            fingerprints,
        })
    }
    pub fn verify(&self) -> Result<()> {
        for (path, identity) in &self.fingerprints {
            if path.canonicalize().ok().as_deref() != Some(path)
                || Fingerprint::read(path).ok().as_ref() != Some(identity)
            {
                return Err(Error::new(
                    "selection",
                    "PostgreSQL tools changed; refresh installations",
                ));
            }
        }
        Ok(())
    }
}
impl InstallationProvider for PostgresModule {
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
        let ports_lib = Path::new("/opt/local/lib");
        let mut roots = vec![(Path::new("/usr/lib/postgresql"), "System")];
        let ports = if cfg!(target_os = "macos") && ports_lib.is_dir() {
            Some(batch.listing(ports_lib, || permit.check())?)
        } else {
            None
        };
        if let Some(ports) = &ports {
            roots.extend(
                ports
                    .directories()
                    .filter(|path| {
                        path.file_name()
                            .is_some_and(|name| name.to_string_lossy().starts_with("postgresql"))
                    })
                    .map(|p| (p, "MacPorts")),
            );
        }
        let layout = DiscoveryLayout {
            name: "pg_ctl",
            formula: "postgresql",
            alternatives: &[],
            system_roots: &roots,
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut known = BTreeMap::new();
        for c in candidates {
            let version = self
                .cache
                .version(
                    &c.bin,
                    "pg_ctl/--version/1",
                    || permit.check(),
                    |v| version_components(v).is_some(),
                    |bin| {
                        let (ok, text) = permit.version_output(bin, "--version")?;
                        text.trim()
                            .strip_prefix("pg_ctl (PostgreSQL) ")
                            .and_then(|s| s.split_whitespace().next())
                            .filter(|s| ok && version_components(s).is_some())
                            .map(str::to_owned)
                            .ok_or_else(|| {
                                Error::new("version", "Expected pg_ctl (PostgreSQL) version")
                            })
                    },
                )
                .and_then(|version| {
                    known.insert(c.bin.clone(), Install::new(&c.bin, version.clone())?);
                    Ok(version)
                });
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    version: String::new(),
                    install_dir: c.install_dir,
                    source: c.source.into(),
                    in_path: c.in_path,
                    in_environment: c.in_environment,
                    aliases: c.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|i| std::cmp::Reverse(version_components(&i.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = known;
        Ok(report)
    }
}

#[test]
fn managed_files_follow_verified_profile_without_initdb_or_pgadmin() -> Result<()> {
    use std::fs;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = PostgresModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?;
    for name in TOOLS {
        fs::write(root.join(name), b"fixture")?
    }
    let bin = root.join("postgres");
    let dir = root.join("postgresql");
    let profile = dir.join("profiles/demo");
    lock(&db.verified)?.insert(bin.clone(), Install::new(&bin, "17.2".into())?);
    flyenv_shared::preferences::write(
        &dir,
        "data-profiles.json",
        BTreeMap::from([(bin.clone(), profile.clone())]),
    )
    .map_err(|e| Error::new("preferences", e))?;
    let config = db.managed_files(Some("17.2"), Some(&bin), false)?;
    assert_eq!(
        config,
        vec![("main".into(), profile.join("postgresql.conf"))]
    );
    let logs = db.managed_files(Some("17.2"), Some(&bin), true)?;
    assert_eq!(logs.len(), 4);
    assert_eq!(logs[0].1, profile.join("pg.log"));
    assert_eq!(logs[3].1, dir.join("pgadmin4/log/pgadmin4.start.err.log"));
    assert_eq!(
        db.managed_files(Some("9.6.7"), None, false)?[0].1,
        dir.join("postgresql9.6/postgresql.conf")
    );
    assert!(db.managed_files(Some("17/other"), None, true)?.is_empty());
    for path in [profile, dir.join("pgadmin4"), dir.join("postgresql9.6")] {
        assert!(!path.exists());
    }
    Ok(())
}
