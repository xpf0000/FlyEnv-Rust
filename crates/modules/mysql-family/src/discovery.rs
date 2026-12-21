use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

#[derive(Clone)]
pub(super) struct Install {
    pub version: String,
    pub prefix: PathBuf,
    pub client: PathBuf,
    pub initializer: Option<PathBuf>,
    dump: Option<(PathBuf, PathBuf, Fingerprint)>,
    tools: BTreeMap<PathBuf, (PathBuf, Fingerprint)>,
}
impl Install {
    fn new(family: Family, bin: &Path, version: String) -> Result<Self> {
        let prefix = bin
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| Error::new("path", bin.display()))?;
        let mut tools = BTreeMap::new();
        let find = |names: &[&str]| -> Result<PathBuf> {
            for name in names {
                for path in [
                    bin.with_file_name(name),
                    prefix.join("bin").join(name),
                    prefix.join("scripts").join(name),
                ] {
                    if path.is_file() {
                        return Ok(path);
                    }
                }
            }
            Err(Error::new(
                "installation",
                format!("Missing {} in this SQL installation", names[0]),
            ))
        };
        let client = find(&[family.client()])?;
        let initializer = if family == Family::Mariadb {
            Some(find(&["mariadb-install-db", "mysql_install_db"])?)
        } else {
            None
        };
        for path in [Some(bin), Some(client.as_path()), initializer.as_deref()]
            .into_iter()
            .flatten()
        {
            let real = path.canonicalize()?;
            if !real.starts_with(prefix) {
                return Err(Error::new(
                    "installation",
                    "SQL tool outside the scanned installation",
                ));
            }
            use std::os::unix::fs::PermissionsExt;
            if real.metadata()?.permissions().mode() & 0o111 == 0 {
                return Err(Error::new("installation", "The SQL tool is not executable"));
            }
            tools.insert(path.to_owned(), (real.clone(), Fingerprint::read(&real)?));
        }
        // A missing or damaged optional dumper must not hide a working server.
        let tool = bin.with_file_name(match family {
            Family::Mysql => "mysqldump",
            Family::Mariadb => "mariadb-dump",
        });
        let dump = tool.canonicalize().ok().and_then(|path| {
            if !path.starts_with(prefix) || !path.is_file() {
                return None;
            }
            Some((tool, path.clone(), Fingerprint::read(&path).ok()?))
        });
        Ok(Self {
            dump,
            prefix: prefix.into(),
            version,
            client,
            initializer,
            tools,
        })
    }
    pub(super) fn dump(&self) -> Result<PathBuf> {
        self.verify()?;
        if let Some((tool, path, identity)) = &self.dump
            && tool.canonicalize().as_ref().ok() == Some(path)
            && Fingerprint::read(path).as_ref().ok() == Some(identity)
        {
            return Ok(path.clone());
        }
        Err(Error::new(
            "installation",
            "Missing or changed database dump tool; refresh installations",
        ))
    }
    pub fn verify(&self) -> Result<()> {
        for (path, (real, identity)) in &self.tools {
            if path.canonicalize().ok().as_ref() != Some(real)
                || Fingerprint::read(real).ok().as_ref() != Some(identity)
            {
                return Err(Error::new(
                    "selection",
                    "SQL installation changed; refresh installations",
                ));
            }
        }
        Ok(())
    }
}
impl InstallationProvider for SqlModule {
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
        let mut roots = vec![(Path::new("/usr/local/mysql"), "System")];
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
                        path.file_name().is_some_and(|name| {
                            name.to_string_lossy().starts_with(self.family.name())
                        })
                    })
                    .map(|p| (p, "MacPorts")),
            );
        }
        let layout = DiscoveryLayout {
            name: self.family.server(),
            formula: self.family.name(),
            alternatives: &[],
            system_roots: &roots,
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut known = BTreeMap::new();
        for c in candidates {
            if c.bin.file_name().and_then(|v| v.to_str()) != Some(self.family.server()) {
                continue;
            }
            let version = self
                .cache
                .version(
                    &c.bin,
                    self.family.server(),
                    || permit.check(),
                    |v| version_components(v).is_some(),
                    |bin| {
                        let (ok, text) = if self.family == Family::Mysql {
                            let output = permit.command_output(
                                runtime::command(bin)
                                    .args(["--no-defaults", "-V"])
                                    .current_dir(bin.parent().unwrap_or(Path::new("/"))),
                                std::time::Duration::from_secs(5),
                            )?;
                            if !output.status.success() {
                                let stderr = String::from_utf8_lossy(&output.stderr);
                                let reason = stderr
                                    .lines()
                                    .find(|line| line.contains("Library not loaded:"))
                                    .unwrap_or("MySQL version probe failed");
                                return Err(Error::new(
                                    "installation",
                                    format!("{reason} ({})", output.status),
                                ));
                            }
                            (
                                true,
                                format!(
                                    "{}{}",
                                    String::from_utf8_lossy(&output.stderr),
                                    String::from_utf8_lossy(&output.stdout)
                                ),
                            )
                        } else {
                            permit.version_output(bin, "--version")?
                        };
                        let brand = text.to_ascii_lowercase().contains("mariadb");
                        text.split_once("Ver ")
                            .and_then(|(_, v)| v.split_whitespace().next())
                            .and_then(|v| v.split('-').next())
                            .filter(|v| {
                                ok && brand == (self.family == Family::Mariadb)
                                    && version_components(v).is_some()
                            })
                            .map(str::to_owned)
                            .ok_or_else(|| {
                                Error::new("version", "Unexpected SQL engine or version")
                            })
                    },
                )
                .and_then(|version| {
                    known.insert(
                        c.bin.clone(),
                        Install::new(self.family, &c.bin, version.clone())?,
                    );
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
fn managed_files_do_not_seed_private_sql_files() -> Result<()> {
    use std::{fs, os::unix::fs::PermissionsExt};
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let cache = Arc::new(VersionCache::new(root.clone()));
    for (family, version, series) in [
        (Family::Mysql, "8.4.1", "8.4"),
        (Family::Mariadb, "11.5.2", "11.5"),
    ] {
        let db = SqlModule::new(family, &root, cache.clone(), Default::default())?;
        let dir = root.join(family.name());
        let bin = root.join(format!("{}-dist/bin", family.name()));
        fs::create_dir_all(&bin)?;
        for name in [family.server(), family.client(), "mariadb-install-db"] {
            fs::write(bin.join(name), b"fixture")?;
            fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o700))?;
        }
        let server = bin.join(family.server());
        lock(&db.verified)?.insert(
            server.clone(),
            Install::new(family, &server, version.into())?,
        );
        let count = fs::read_dir(&dir)?.count();
        for bin in [None, Some(server.as_path())] {
            assert_eq!(
                db.managed_files(Some(version), bin, false)?,
                vec![("main".into(), dir.join(format!("my-{series}.cnf")))]
            );
            assert_eq!(
                db.managed_files(Some(version), bin, true)?,
                vec![
                    ("error".into(), dir.join(format!("error-{series}.log"))),
                    ("slow".into(), dir.join(format!("slow-{series}.log")))
                ]
            );
        }
        assert!(db.managed_files(Some("../8.4"), None, false)?.is_empty());
        assert!(db.managed_files(None, None, false)?.is_empty());
        assert_eq!(fs::read_dir(&dir)?.count(), count);
    }
    Ok(())
}
