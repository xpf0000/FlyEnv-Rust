use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
#[cfg(windows)]
use flyenv_platform::discovery::windows::{external_path, installations, probe, version_output};
#[cfg(unix)]
use flyenv_platform::discovery::{DiscoveryLayout, discover_with_layout};
use flyenv_platform::{
    discovery::version_components,
    scan::{self, ScanPermit},
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};
use serde::{Deserialize, Serialize};
use std::time::Duration;
#[cfg(unix)]
use std::{env, process::Command};

// Debian's ServerInfo prints a distributor suffix. Keep the original
// banner in the installation and use only its version for numeric sorting.
fn server_version(version: &str) -> Option<Vec<u32>> {
    #[cfg(target_os = "linux")]
    let version = version.strip_suffix(" (Debian)").unwrap_or(version);
    version_components(version)
}

#[cfg(windows)]
pub(super) const LAUNCHER: &str = "bin/startup.bat";
#[cfg(unix)]
pub(super) const LAUNCHER: &str = "bin/catalina.sh";
#[cfg(windows)]
const INSTALLATION_FILES: [&str; 7] = [
    LAUNCHER,
    "bin/catalina.bat",
    "bin/setclasspath.bat",
    "bin/version.bat",
    "bin/bootstrap.jar",
    "bin/tomcat-juli.jar",
    "lib/catalina.jar",
];

#[cfg(unix)]
pub(super) const INSTALLATION_FILES: [&str; 5] = [
    "bin/catalina.sh",
    "bin/setclasspath.sh",
    "bin/version.sh",
    "bin/bootstrap.jar",
    "lib/catalina.jar",
];

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Distribution {
    pub home: PathBuf,
    pub version: String,
    receipt: Vec<(PathBuf, Fingerprint)>,
}

impl Distribution {
    pub fn matches(&self) -> bool {
        self.receipt.iter().all(|(path, fingerprint)| {
            path.canonicalize().ok().as_ref() == Some(path)
                && Fingerprint::read(path).ok().as_ref() == Some(fingerprint)
        })
    }
}

pub(super) struct Java {
    pub home: PathBuf,
    pub version: String,
    pub(super) bin: PathBuf,
    fingerprint: Fingerprint,
}

impl Java {
    pub fn verify(&self) -> Result<()> {
        if self.bin.canonicalize().ok().as_ref() != Some(&self.bin)
            || Fingerprint::read(&self.bin).ok().as_ref() != Some(&self.fingerprint)
        {
            return Err(Error::new(
                "java",
                "The JDK changed; refresh Tomcat installations",
            ));
        }
        Ok(())
    }
}

fn java(home: &Path, cache: &VersionCache, permit: &ScanPermit<'_>) -> Result<Java> {
    let home = home.canonicalize()?;
    let bin = home.join(if cfg!(windows) {
        "bin/java.exe"
    } else {
        "bin/java"
    });
    if bin.canonicalize()? != bin {
        return Err(Error::new(
            "java",
            "Java does not belong to the selected JDK",
        ));
    }
    let fingerprint = Fingerprint::read(&bin)?;
    let version = cache.version(
        &bin,
        "java/-version/1",
        || permit.check(),
        |version| flyenv_platform::java::major(version).is_some_and(|value| value >= 8),
        |bin| {
            let mut command = flyenv_platform::java::probe(bin, &home);
            #[cfg(unix)]
            command.env("PATH", "/usr/bin:/bin");
            flyenv_platform::java::version(
                permit.command_output(&mut command, Duration::from_secs(4))?,
            )
        },
    )?;
    let java = Java {
        home,
        version,
        bin,
        fingerprint,
    };
    java.verify()?;
    Ok(java)
}

impl TomcatModule {
    #[cfg(windows)]
    pub(super) fn java(&self, permit: &ScanPermit<'_>, batch: &DirectoryBatch) -> Result<Java> {
        let variables = flyenv_platform::windows_environment::snapshot();
        for name in ["jre_home", "java_home"] {
            if let Some(home) = variables.get(name).filter(|value| !value.trim().is_empty()) {
                let home = Path::new(home.trim_matches('"'));
                if !home.is_absolute() {
                    return Err(Error::new(
                        "java",
                        "An absolute Java runtime directory is required",
                    ));
                }
                return java(home, &self.cache, permit);
            }
        }
        let mut candidates = installations("java.exe", &[], self.data_root()?, permit, batch)?;
        candidates.sort_by_key(|item| !item.in_path);
        for row in candidates {
            permit.check()?;
            if let Some(home) = row.bin.parent().and_then(Path::parent)
                && let Ok(found) = java(home, &self.cache, permit)
            {
                return Ok(found);
            }
        }
        Err(Error::new(
            "java",
            "Install a JDK or set JAVA_HOME for Tomcat",
        ))
    }

    #[cfg(windows)]
    fn data_root(&self) -> Result<&Path> {
        self.owner
            .path
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing Tomcat data directory"))
    }

    #[cfg(unix)]
    pub(super) fn java(&self, permit: &ScanPermit<'_>, batch: &DirectoryBatch) -> Result<Java> {
        if let Some(home) = env::var_os("JAVA_HOME") {
            let home = PathBuf::from(home);
            if home.is_absolute() {
                return java(&home, &self.cache, permit);
            }
            return Err(Error::new(
                "java",
                "JAVA_HOME must identify an absolute JDK directory",
            ));
        }
        let darwin = Path::new("/Library/Java/JavaVirtualMachines");
        let ports = Path::new("/opt/local/Library/Java/JavaVirtualMachines");
        let linux = Path::new("/usr/lib/jvm");
        let roots = [(darwin, "System"), (ports, "MacPorts"), (linux, "System")];
        let user = env::var_os("SDKMAN_DIR")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".sdkman")))
            .map(|root| root.join("candidates/java"));
        let layout = DiscoveryLayout {
            name: "java",
            formula: "jdk",
            alternatives: &[
                "Contents/Home/bin/java",
                "libexec/openjdk.jdk/Contents/Home/bin/java",
            ],
            system_roots: &roots,
        };
        let mut selected = None;
        for row in discover_with_layout(
            layout,
            None,
            user.as_slice(),
            permit,
            &self.environment,
            batch,
        )? {
            let Some(home) = row.bin.parent().and_then(Path::parent) else {
                continue;
            };
            if home == Path::new("/usr") {
                continue;
            }
            if let Ok(candidate) = java(home, &self.cache, permit) {
                if row.in_path {
                    return Ok(candidate);
                }
                if selected.as_ref().is_none_or(|last: &Java| {
                    flyenv_platform::java::major(&candidate.version)
                        > flyenv_platform::java::major(&last.version)
                }) {
                    selected = Some(candidate);
                }
            }
            permit.check()?;
        }
        selected.ok_or_else(|| Error::new("java", "Install a JDK or set JAVA_HOME for Tomcat"))
    }

    fn identify(
        &self,
        bin: &Path,
        #[cfg(unix)] java: &Java,
        permit: &ScanPermit<'_>,
    ) -> Result<Distribution> {
        let home = bin.parent().and_then(Path::parent).ok_or_else(|| {
            Error::new(
                "installation",
                "Tomcat requires a Catalina installation directory",
            )
        })?;
        #[cfg(unix)]
        let jar = home.join("lib/catalina.jar");
        let receipt = INSTALLATION_FILES
            .iter()
            .map(|name| {
                let path = home.join(name);
                if path.canonicalize()? != path {
                    return Err(Error::new(
                        "installation",
                        "A Tomcat distribution tool points outside its directory",
                    ));
                }
                let fingerprint = Fingerprint::read(&path)?;
                Ok((path, fingerprint))
            })
            .collect::<Result<Vec<_>>>()?;
        self.cache.probe(
            bin,
            "tomcat/version/1",
            || permit.check(),
            |saved: &Distribution| {
                saved.home == home
                    && saved.receipt == receipt
                    && server_version(&saved.version).is_some()
            },
            |_| {
                #[cfg(windows)]
                let output = {
                    use std::os::windows::process::CommandExt;
                    let system = flyenv_platform::windows_helper::system_directory()?;
                    let mut command = probe(&system.join("cmd.exe"));
                    // No user data is interpolated into the command line.
                    // Only the verified installation directory changes.
                    command
                        .current_dir(external_path(&home.join("bin").to_string_lossy()))
                        .raw_arg(r"/d /v:off /c call .\version.bat");
                    version_output(permit.command_output(&mut command, Duration::from_secs(6))?)
                };
                #[cfg(unix)]
                let output = {
                    java.verify()?;
                    // This is the same version entry point used by catalina.sh.
                    // A scan has no reason to source the distribution's setenv.sh.
                    let mut command = Command::new(&java.bin);
                    command
                        .current_dir(home)
                        .env_clear()
                        .env("LC_ALL", "C")
                        .env("PATH", "/usr/bin:/bin")
                        .arg("-classpath")
                        .arg(&jar)
                        .arg("org.apache.catalina.util.ServerInfo");
                    permit.command_output(&mut command, Duration::from_secs(6))?
                };
                let text = String::from_utf8_lossy(&output.stdout);
                let version = text
                    .lines()
                    .filter_map(|line| line.trim().strip_prefix("Server version: Apache Tomcat/"))
                    .find(|version| output.status.success() && server_version(version).is_some())
                    .ok_or_else(|| {
                        Error::new("version", "Expected the Apache Tomcat version banner")
                    })?;
                let found = Distribution {
                    home: home.into(),
                    version: version.into(),
                    receipt: receipt.clone(),
                };
                if !found.matches() {
                    return Err(Error::new(
                        "installation",
                        "Tomcat changed during its version probe",
                    ));
                }
                Ok(found)
            },
        )
    }
}

impl InstallationProvider for TomcatModule {
    #[cfg(windows)]
    fn check_command_target(&self, bin: &Path) -> Result<()> {
        self.distribution(bin).map(drop)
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
        #[cfg(windows)]
        let candidates = installations("catalina.bat", dirs, self.data_root()?, &permit, batch)?;
        #[cfg(unix)]
        let candidates = {
            let layout = DiscoveryLayout {
                name: "catalina.sh",
                formula: "tomcat",
                alternatives: &["libexec/bin/catalina.sh"],
                system_roots: &[],
            };
            let packages = self.owner.path.join("packages");
            let mut candidates = discover_with_layout(
                layout,
                Some(&packages),
                dirs,
                &permit,
                &self.environment,
                batch,
            )?;
            #[cfg(target_os = "macos")]
            include_login_command(&mut candidates, &permit)?;
            candidates.retain(|item| {
                item.source != "PoC" || packages::Packages::owned_bin(&packages, &item.bin)
            });
            candidates
        };
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        if !candidates.is_empty() {
            #[cfg(unix)]
            let java = self.java(&permit, batch)?;
            for item in candidates {
                #[cfg(windows)]
                let item = {
                    let mut item = item;
                    item.bin.set_file_name("startup.bat");
                    item
                };
                let result = self
                    .identify(
                        &item.bin,
                        #[cfg(unix)]
                        &java,
                        &permit,
                    )
                    .map(|distribution| {
                        let version = distribution.version.clone();
                        verified.insert(item.bin.clone(), distribution);
                        version
                    });
                let home = item
                    .bin
                    .parent()
                    .and_then(Path::parent)
                    .unwrap_or(&item.install_dir)
                    .to_owned();
                report.record(
                    Installation {
                        bin: item.bin,
                        version: String::new(),
                        source: item.source.into(),
                        install_dir: home,
                        in_path: item.in_path,
                        in_environment: item.in_environment,
                        aliases: item.aliases,
                        components: Default::default(),
                        paths: Default::default(),
                    },
                    result,
                );
            }
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(server_version(&row.version)));
        let mut slot = lock(&self.verified)?;
        permit.check()?;
        *slot = verified;
        Ok(report)
    }
}

// The original macOS lookup used "which catalina.sh" with the login
// environment. Reuse its first executable without walking shell directories.
#[cfg(target_os = "macos")]
fn include_login_command(
    candidates: &mut Vec<flyenv_platform::discovery::Candidate>,
    permit: &ScanPermit<'_>,
) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    for dir in flyenv_platform::macos_login::homebrew_path().iter() {
        permit.check()?;
        if !dir.is_absolute() {
            continue;
        }
        let path = dir.join("catalina.sh");
        let Ok(meta) = path.metadata() else { continue };
        if !meta.is_file() || meta.permissions().mode() & 0o111 == 0 {
            continue;
        }
        let Ok(bin) = path.canonicalize() else {
            continue;
        };
        let Some(home) = bin.parent().and_then(Path::parent) else {
            break;
        };
        let existing = candidates.iter().position(|row| row.bin == bin);
        for row in candidates.iter_mut() {
            row.in_path = row.bin == bin;
        }
        if let Some(index) = existing {
            candidates[index].in_environment = true;
        } else {
            candidates.push(flyenv_platform::discovery::Candidate {
                install_dir: home.to_owned(),
                bin,
                source: "PATH",
                in_path: true,
                in_environment: true,
                aliases: Default::default(),
            });
        }
        break;
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn tomcat_distributor_banner_still_requires_a_numeric_version() {
    assert_eq!(
        server_version("10.1.60 (Debian)").is_some(),
        cfg!(target_os = "linux")
    );
    assert_eq!(server_version("10.1.60"), Some(vec![10, 1, 60]));
    assert!(server_version("10.1.60 (Debian) invalid").is_none());
    assert!(server_version("unknown (Debian)").is_none());
}
