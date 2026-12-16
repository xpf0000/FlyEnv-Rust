use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

use sha2::{Digest, Sha256};
use std::process::Command;

#[derive(Clone)]
pub(super) struct Install {
    pub bin: PathBuf,
    pub root: PathBuf,
    pub version: String,
    pub id: String,
    pub identity: String,
    files: BTreeMap<PathBuf, Fingerprint>,
}
impl Install {
    fn identify(bin: &Path) -> Result<Self> {
        let root = bin
            .parent()
            .filter(|dir| dir.ends_with("bin"))
            .and_then(Path::parent)
            .ok_or_else(|| {
                Error::new(
                    "installation",
                    "Expected an Elasticsearch distribution bin directory",
                )
            })?;
        let lib = root.join("lib");
        if lib.canonicalize()? != lib {
            return Err(Error::new(
                "ownership",
                "Redirected Elasticsearch library directory",
            ));
        }
        let mut jars = Vec::new();
        for entry in fs::read_dir(&lib)? {
            let path = entry?.path();
            let version = path
                .file_name()
                .and_then(|v| v.to_str())
                .and_then(|s| s.strip_prefix("elasticsearch-"))
                .and_then(|s| s.strip_suffix(".jar"));
            if let Some(v) = version
                && v.split('.').count() == 3
                && v.split('.')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            {
                jars.push((v.to_owned(), path));
            }
        }
        let [(version, jar)] = jars.as_slice() else {
            return Err(Error::new(
                "installation",
                "Expected one Elasticsearch engine JAR",
            ));
        };
        let java = if cfg!(target_os = "macos") {
            "jdk.app/Contents/Home/bin/java"
        } else {
            "jdk/bin/java"
        };
        let mut files = BTreeMap::new();
        let mut members = vec![
            bin.to_owned(),
            root.join("bin/elasticsearch-env"),
            root.join(java),
            jar.clone(),
        ];
        for relative in [
            "bin/elasticsearch-cli",
            "lib/tools/server-launcher/server-launcher",
        ] {
            let path = root.join(relative);
            if path.try_exists()? {
                members.push(path);
            }
        }
        for path in members {
            if path.canonicalize()? != path {
                return Err(Error::new(
                    "ownership",
                    "Redirected Elasticsearch executable or library",
                ));
            }
            files.insert(path.clone(), Fingerprint::read(&path)?);
        }
        let identity = format!(
            "{:x}",
            Sha256::digest(
                serde_json::to_vec(&files)
                    .map_err(|_| Error::new("installation", "Fingerprint unavailable"))?
            )
        );
        let id = format!(
            "{:x}",
            Sha256::digest(
                serde_json::to_vec(&(bin, version))
                    .map_err(|_| Error::new("installation", "Profile identity unavailable"))?
            )
        );
        Ok(Self {
            bin: bin.into(),
            root: root.into(),
            version: version.to_owned(),
            id,
            identity,
            files,
        })
    }

    pub fn verify(&self) -> Result<()> {
        for (path, expected) in &self.files {
            if path.canonicalize().ok().as_ref() != Some(path)
                || Fingerprint::read(path).ok().as_ref() != Some(expected)
            {
                return Err(Error::new(
                    "selection",
                    "Elasticsearch launcher, Java or engine JAR changed; refresh installations",
                ));
            }
        }
        Ok(())
    }

    pub fn command(&self, home: &Path, config: &Path, tmp: &Path) -> Command {
        let mut cmd = Command::new(&self.bin);
        cmd.env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", home)
            .env("TMPDIR", tmp)
            .env("ES_TMPDIR", tmp)
            .env("ES_PATH_CONF", config)
            .env("LANG", "en_US.UTF-8")
            .current_dir(home);
        cmd
    }
}
impl InstallationProvider for ElasticsearchModule {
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
        let layout = DiscoveryLayout {
            name: "elasticsearch",
            formula: "elasticsearch",
            alternatives: &[],
            system_roots: &[],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            let version = (|| {
                let install = Install::identify(&c.bin)?;
                let (version, _) = self.cache.probe(
                    &c.bin,
                    "elasticsearch/version-and-distribution/1",
                    || permit.check(),
                    |v: &(String, String)| v.0 == install.version && v.1 == install.identity,
                    |_| {
                        let workspace = tempfile::Builder::new()
                            .prefix("probe-")
                            .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?;
                        let mut cmd =
                            install.command(workspace.path(), workspace.path(), workspace.path());
                        cmd.arg("--version");
                        let output =
                            permit.command_output(&mut cmd, std::time::Duration::from_secs(10))?;
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        let reported = stdout
                            .lines()
                            .find_map(|line| line.strip_prefix("Version: "))
                            .and_then(|rest| rest.split_once(','))
                            .map(|(v, _)| v);
                        if !output.status.success() || reported != Some(&install.version) {
                            return Err(Error::new(
                                "version",
                                "Elasticsearch launcher did not confirm the engine JAR version",
                            ));
                        }
                        Ok((install.version.clone(), install.identity.clone()))
                    },
                )?;
                install.verify()?;
                verified.insert(c.bin.clone(), install);
                Ok(version)
            })();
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
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_java_or_main_jar_replacement_invalidates_the_scanned_identity() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let java = if cfg!(target_os = "macos") {
            "jdk.app/Contents/Home/bin/java"
        } else {
            "jdk/bin/java"
        };
        for relative in [
            "bin/elasticsearch",
            "bin/elasticsearch-env",
            "bin/elasticsearch-cli",
            java,
            "lib/elasticsearch-8.19.19.jar",
            "lib/tools/server-launcher/server-launcher",
        ] {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "fixture").unwrap();
        }
        let bin = root.join("bin/elasticsearch");
        for part in [
            "bin/elasticsearch",
            "bin/elasticsearch-env",
            "bin/elasticsearch-cli",
            java,
            "lib/elasticsearch-8.19.19.jar",
            "lib/tools/server-launcher/server-launcher",
        ] {
            let install = Install::identify(&bin).unwrap();
            install.verify().unwrap();
            let path = root.join(part);
            let tmp = path.with_extension("replacement");
            fs::write(&tmp, "fixture").unwrap();
            fs::rename(tmp, path).unwrap();
            assert_eq!(install.verify().unwrap_err().code, "selection");
            assert_ne!(install.identity, Install::identify(&bin).unwrap().identity);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn managed_files_elasticsearch_are_read_only() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let home = temp.path().canonicalize()?;
        let module = ElasticsearchModule::new(
            &home,
            Arc::new(VersionCache::new(home.join("versions"))),
            Default::default(),
        )?;
        let root = &module.owner.path;
        assert!(
            module
                .managed_files(Some("8.11.1"), None, false)?
                .is_empty()
        );
        let dist = home.join("distribution");
        for member in [
            "bin/elasticsearch",
            "bin/elasticsearch-env",
            "lib/elasticsearch-8.11.1.jar",
            "jdk.app/Contents/Home/bin/java",
        ] {
            let file = dist.join(member);
            fs::create_dir_all(file.parent().unwrap())?;
            fs::write(file, "fixture")?;
        }
        let bin = dist.join("bin/elasticsearch");
        let install = Install::identify(&bin)?;
        let profile = root.join("profiles").join(&install.id);
        lock(&module.verified)?.insert(bin.clone(), install);
        let configs = module.managed_files(Some("8.11.1"), Some(&bin), false)?;
        assert_eq!(configs.len(), 3);
        assert_eq!(configs[0].1, profile.join("config/elasticsearch.yml"));
        let logs = module.managed_files(None, Some(&bin), true)?;
        assert_eq!(logs.len(), 4);
        assert_eq!(logs[3].1, profile.join("logs/gc.log"));
        assert!(!profile.exists());
        assert!(module.managed_files(Some("9.0"), Some(&bin), true).is_err());
        Ok(())
    }
}
