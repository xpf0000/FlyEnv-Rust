use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{Candidate, discover, version_components},
    scan::{self, ScanPermit},
    version_cache::Fingerprint,
};
use flyenv_shared::Error;
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{process::Command, time::Duration};

#[derive(Clone)]
pub(super) struct Install {
    pub version: String,
    pub prefix: PathBuf,
    #[cfg(target_os = "macos")]
    pub source: &'static str,
    pub fingerprint: Fingerprint,
    #[cfg(target_os = "macos")]
    pub cli_fingerprint: Option<Fingerprint>,
}
fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
    let out =
        permit.command_output(Command::new(bin).args(["-n", "-v"]), Duration::from_secs(5))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let banner = text
        .lines()
        .find(|s| s.starts_with("PHP ") && s.contains("(fpm-fcgi)"));
    banner
        .and_then(|s| s.split_whitespace().nth(1))
        // PHP development builds report e.g. 8.7.0-dev. FlyEnv uses the numeric part.
        .map(|v| v.split_once('-').map_or(v, |(number, _)| number))
        .filter(|v| out.status.success() && version_components(v).is_some())
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", "The executable did not report a PHP-FPM version"))
}
pub(super) fn cli(install: &Install, bin: &Path) -> PathBuf {
    let suffix = bin
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("php-fpm"))
        .unwrap_or("");
    install.prefix.join("bin").join(format!("php{suffix}"))
}

fn companion_paths(
    install: &Install,
    bin: &Path,
    paths: &mut BTreeMap<String, PathBuf>,
) -> Option<Fingerprint> {
    let php = cli(install, bin);
    // Php.allInstalledVersions publishes the MacPorts companion path even
    // without the optional development package. It is not a php.ini path or
    // authority to execute anything. Extension actions verify it separately.
    #[cfg(target_os = "macos")]
    if install.source == "MacPorts"
        && let Ok(config) = extension_folder::config_for(&php)
    {
        paths.insert("phpConfig".into(), config);
    }
    // A CLI alias is bound to this program independently of FPM.
    let fingerprint = Fingerprint::read(&php).ok()?;
    paths.insert("phpBin".into(), php);
    Some(fingerprint)
}

impl InstallationProvider for PhpModule {
    #[cfg(target_os = "macos")]
    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }

    fn command_path<'a>(&self, item: &'a Installation) -> Option<&'a Path> {
        item.paths.get("phpBin").map(PathBuf::as_path)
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
        #[cfg(target_os = "macos")]
        {
            self.with_scan_owner(|| self.discover(dirs, batch))
        }
        #[cfg(not(target_os = "macos"))]
        self.discover(dirs, batch)
    }
}
impl PhpModule {
    // Restoring a saved project and refreshing the installation list can overlap.
    // Do not invalidate each other's permits or wait inside a shared scan slot.
    #[cfg(target_os = "macos")]
    fn with_scan_owner<T>(&self, run: impl FnOnce() -> Result<T>) -> Result<T> {
        let limit = scan::deadline();
        scan::with_deadline(limit, || {
            loop {
                scan::check_deadline(limit)?;
                match self.scan_owner.try_lock() {
                    Ok(_guard) => return run(),
                    Err(std::sync::TryLockError::WouldBlock) => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(std::sync::TryLockError::Poisoned(_)) => {
                        return Err(Error::new("lock", "PHP scan unavailable"));
                    }
                }
            }
        })
    }

    #[cfg(target_os = "macos")]
    pub(super) fn discover_binding(&self, bin: &Path) -> Result<()> {
        self.with_scan_owner(|| {
            if self.cli_install(bin)?.is_none() {
                self.environment.generation();
                self.discover(&self.get_preferences()?.dirs, &Default::default())?
                    .verified()?;
            }
            Ok(())
        })
    }

    fn discover(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let mut candidates = discover(
            "php-fpm",
            "php",
            None,
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let ports = Path::new("/opt/local/sbin");
        if cfg!(target_os = "macos") && ports.is_dir() {
            for file in batch.listing(ports, || permit.check())?.files() {
                let suffix = file
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.strip_prefix("php-fpm"))
                    .unwrap_or("");
                if suffix.is_empty() || !suffix.bytes().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let Ok(bin) = file.canonicalize() else {
                    continue;
                };
                if !bin.starts_with("/opt/local") || candidates.iter().any(|r| r.bin == bin) {
                    continue;
                }
                candidates.push(Candidate {
                    bin,
                    install_dir: "/opt/local".into(),
                    source: "MacPorts",
                    in_path: false,
                    in_environment: false,
                    aliases: vec![],
                });
            }
        }
        let mut known = BTreeMap::new();
        let mut report = InstallationScan::default();
        let directories = batch.search_path().directories(|| permit.check())?;
        #[cfg(target_os = "macos")]
        {
            let packages = self.owner.path.join("packages");
            // The default walker selects php* directories. Static PHP uses
            // static-php-* and requires a matching pair receipt before probing.
            let mut known_bins = BTreeMap::new();
            candidates.retain_mut(|c| {
                if !c.bin.starts_with(&packages) {
                    return true;
                }
                known_bins.insert(c.bin.clone(), (c.in_path, std::mem::take(&mut c.aliases)));
                false
            });
            if packages.is_dir() && !packages.is_symlink() {
                for dir in batch.listing(&packages, || permit.check())?.directories() {
                    permit.check()?;
                    if !releases::published(&packages, dir) {
                        continue;
                    }
                    let bin = dir.join("sbin/php-fpm");
                    let (in_path, aliases) = known_bins.remove(&bin).unwrap_or_default();
                    candidates.push(Candidate {
                        bin,
                        install_dir: dir.into(),
                        source: "PoC",
                        in_path,
                        in_environment: false,
                        aliases,
                    });
                }
            }
        }
        // The same real path can also be reached through a legacy alias.
        // Reuse this scan's observed roots before checking the active manager.
        #[cfg(target_os = "macos")]
        let cellars = self.environment.roots_after_observation(&permit)?;
        for c in candidates {
            let result = self.cache.probe_with_fingerprint(
                &c.bin,
                "php-fpm/-n/-v/2",
                || permit.check(),
                |s: &String| version_components(s).is_some(),
                |bin| version(bin, &permit),
            );
            let mut paths = BTreeMap::new();
            let result = result.map(|(v, fingerprint)| {
                let install = Install {
                    version: v.clone(),
                    prefix: c.install_dir.clone(),
                    #[cfg(target_os = "macos")]
                    source: if cellars.iter().any(|root| c.bin.starts_with(root)) {
                        "Homebrew"
                    } else {
                        c.source
                    },
                    fingerprint,
                    #[cfg(target_os = "macos")]
                    cli_fingerprint: None,
                };
                let cli_fingerprint = companion_paths(&install, &c.bin, &mut paths);
                #[cfg(target_os = "macos")]
                let install = Install {
                    cli_fingerprint,
                    ..install
                };
                known.insert(c.bin.clone(), install);
                v
            });
            // FlyEnv displays the CLI directory for PHP, even when FPM is in sbin.
            let cli_directory = c.install_dir.join("bin");
            let in_environment = directories.contains(&cli_directory);
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    install_dir: c.install_dir,
                    source: c.source.into(),
                    version: String::new(),
                    in_path: c.in_path,
                    in_environment,
                    aliases: c.aliases,
                    paths,
                },
                result,
            );
        }
        report
            .items
            .sort_by_key(|r| std::cmp::Reverse(version_components(&r.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = known;
        Ok(report)
    }
}

#[cfg(target_os = "macos")]
#[test]
fn managed_files_php_config_is_the_matching_macports_program() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let prefix = tmp.path().canonicalize()?;
    let bin = prefix.join("sbin/php-fpm84");
    std::fs::create_dir(prefix.join("sbin"))?;
    std::fs::create_dir(prefix.join("bin"))?;
    std::fs::write(&bin, "fixture")?;
    let mut install = Install {
        version: "8.4.0".into(),
        source: "MacPorts",
        prefix: prefix.clone(),
        fingerprint: Fingerprint::read(&bin)?,
        cli_fingerprint: None,
    };
    let mut files = BTreeMap::new();
    assert!(companion_paths(&install, &bin, &mut files).is_none());
    assert_eq!(files["phpConfig"], prefix.join("bin/php-config84"));
    assert!(!files["phpConfig"].exists());
    assert!(!files.contains_key("phpBin"));

    let php = prefix.join("bin/php84");
    std::fs::write(&php, "fixture")?;
    std::fs::write(prefix.join("bin/php-config84"), "fixture")?;
    files.clear();
    assert!(companion_paths(&install, &bin, &mut files).is_some());
    assert_eq!(files["phpBin"], php);
    assert_eq!(files["phpConfig"], prefix.join("bin/php-config84"));

    install.source = "Homebrew";
    files.clear();
    assert!(companion_paths(&install, &bin, &mut files).is_some());
    assert!(!files.contains_key("phpConfig"));
    Ok(())
}
