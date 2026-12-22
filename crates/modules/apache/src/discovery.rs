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
    fingerprint: Fingerprint,
    pub(super) prefix: PathBuf,
}

impl Install {
    pub(super) fn verify(&self, bin: &Path) -> Result<()> {
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&self.fingerprint)
        {
            return Err(Error::new(
                "installation",
                "Apache executable changed. Refresh installations.",
            ));
        }
        Ok(())
    }
}

fn version(banner: &str) -> Option<&str> {
    let version = banner
        .lines()
        .find_map(|line| line.strip_prefix("Server version: Apache/"))?
        .split_whitespace()
        .next()?;
    version_components(version).map(|_| version)
}

impl InstallationProvider for ApacheModule {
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
        let roots = [
            (Path::new("/usr/sbin"), "System"),
            (Path::new("/opt/local/apache2"), "MacPorts"),
        ];
        let layout = DiscoveryLayout {
            name: "httpd",
            formula: "httpd",
            alternatives: &["apache2"],
            system_roots: &roots,
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            let before = Fingerprint::read(&c.bin);
            let result = self
                .cache
                .version(
                    &c.bin,
                    "apache/-v/1",
                    || permit.check(),
                    |v| version_components(v).is_some(),
                    |bin| {
                        let (ok, text) = permit.version_output(bin, "-v")?;
                        version(&text)
                            .filter(|_| ok)
                            .map(str::to_owned)
                            .ok_or_else(|| {
                                Error::new("version", "Expected an Apache server version banner")
                            })
                    },
                )
                .and_then(|value| {
                    let fingerprint = before?;
                    if Fingerprint::read(&c.bin)? != fingerprint {
                        return Err(Error::new(
                            "installation",
                            "Apache executable changed during discovery",
                        ));
                    }
                    verified.insert(
                        c.bin.clone(),
                        Install {
                            fingerprint,
                            prefix: c.install_dir.clone(),
                        },
                    );
                    Ok(value)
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
                result,
            );
        }
        report
            .items
            .sort_by_key(|i| std::cmp::Reverse(version_components(&i.version)));
        let mut published = lock(&self.verified)?;
        permit.check()?;
        *published = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn managed_files_apache_never_seeds_a_configuration() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let module = ApacheModule::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )?;
        assert!(module.managed_files(Some("2.4"), None, false)?.is_empty());
        let bin = root.join("httpd");
        fs::write(&bin, "fixture")?;
        lock(&module.verified)?.insert(
            bin.clone(),
            Install {
                prefix: bin.parent().unwrap().to_owned(),
                fingerprint: Fingerprint::read(&bin)?,
            },
        );
        let config = module.managed_files(None, Some(&bin), false)?;
        assert_eq!(config, [("main".into(), module.config_location(&bin)?)]);
        assert!(!config[0].1.exists());
        let logs = module.managed_files(None, None, true)?;
        assert_eq!(logs[0].1, root.join("apache/common/logs/error_log"));
        assert_eq!(logs[1].1, root.join("apache/common/logs/access_log"));
        Ok(())
    }

    #[test]
    fn reset_reads_relative_install_source_only_on_first_launch() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let module = ApacheModule::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )?;
        let prefix = root.join("installed Apache");
        let bin = prefix.join("bin/httpd");
        fs::create_dir_all(prefix.join("bin"))?;
        fs::write(
            &bin,
            "#!/bin/sh\n[ \"$1\" = -V ] || exit 3\necho ' -D SERVER_CONFIG_FILE=\"httpd.conf\"'\n",
        )?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
        lock(&module.verified)?.insert(
            bin.clone(),
            Install {
                prefix: prefix.clone(),
                fingerprint: Fingerprint::read(&bin)?,
            },
        );
        let main = module.config_location(&bin)?;
        let backup = main.with_extension("default.conf");
        assert!(module.reset_config(&bin).is_err());
        assert!(!main.exists() && !backup.exists());
        let source = prefix.join("httpd.conf");
        let contents = "# distribution\nListen 8080\nCustomLog \"old\" common\n";
        fs::write(&source, contents)?;
        module.reset_config(&bin)?;
        assert_eq!(fs::read_to_string(&source)?, contents);
        assert_eq!(fs::read(&main)?, fs::read(&backup)?);
        let pristine = fs::read(&backup)?;
        fs::remove_file(&main)?;
        use sha2::{Digest, Sha256};
        let key = format!("{:x}", Sha256::digest(bin.as_os_str().as_encoded_bytes()));
        let previous = main.with_file_name(format!("{key}.conf"));
        let edited = "Listen 127.0.0.1:51234\nLogLevel info\nTimeout 98\n";
        fs::write(&previous, edited)?;
        module.reset_config(&bin)?;
        assert_eq!(fs::read_to_string(&main)?, edited);
        assert_eq!(fs::read_to_string(previous)?, edited);
        assert_eq!(fs::read(&backup)?, pristine);
        fs::remove_file(source)?;
        fs::remove_file(&backup)?;
        fs::write(&main, "# user text\n")?;
        module.reset_config(&bin)?;
        assert_eq!(fs::read_to_string(&main)?, "# user text\n");
        assert!(!backup.exists());
        fs::write(&main, "Define SRVROOT \"/previous\"\n# user text\n")?;
        module.reset_config(&bin)?;
        assert_eq!(
            fs::read_to_string(&main)?,
            format!("Define SRVROOT \"{}\"\n# user text\n", prefix.display())
        );
        assert_eq!(fs::read(&main)?, fs::read(&backup)?);
        Ok(())
    }

    #[test]
    fn apache_server_banner_and_executable_identity_are_independent_of_the_folder_name() {
        assert_eq!(
            version("Server version: Apache/2.4.66 (Unix)\nServer built: fixture"),
            Some("2.4.66")
        );
        assert_eq!(version("Server version: Other/2.4.66"), None);
        assert_eq!(version("Server version: Apache/unknown (Unix)"), None);
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().canonicalize().unwrap().join("httpd");
        fs::write(&bin, "first").unwrap();
        let first = Install {
            prefix: bin.parent().unwrap().to_owned(),
            fingerprint: Fingerprint::read(&bin).unwrap(),
        };
        first.verify(&bin).unwrap();
        let replacement = bin.with_file_name("new");
        fs::write(&replacement, "second").unwrap();
        fs::rename(&replacement, &bin).unwrap();
        assert_eq!(first.verify(&bin).unwrap_err().code, "installation");
    }
}
