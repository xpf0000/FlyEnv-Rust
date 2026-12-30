use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}
pub(super) fn probe_in(bin: &Path, home: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(bin);
    cmd.current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .env("MP_DISABLE_VERSION_CHECK", "true")
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .env("HTTPS_PROXY", "http://127.0.0.1:9");
    cmd
}

pub(super) fn probe_version(
    mut run: impl FnMut(&[&str]) -> Result<std::process::Output>,
) -> Result<String> {
    let first = run(&["version", "--no-release-check"])?;
    parse_version(first).or_else(|_| parse_version(run(&["version"])?))
}

fn parse_version(output: std::process::Output) -> Result<String> {
    if !output.status.success() {
        return Err(Error::new(
            "version",
            "Mailpit offline version probe failed",
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let (prefix, _) = text
        .trim()
        .split_once(" compiled with ")
        .ok_or_else(|| Error::new("version", "Expected a Mailpit version banner"))?;
    let (name, version) = prefix
        .rsplit_once(" v")
        .ok_or_else(|| Error::new("version", "Expected mailpit vX.Y.Z"))?;
    if Path::new(name).file_name() != Some(std::ffi::OsStr::new("mailpit"))
        || version_components(version).is_none()
    {
        return Err(Error::new(
            "version",
            "Expected the Mailpit executable version",
        ));
    }
    Ok(version.to_owned())
}

impl InstallationProvider for MailpitModule {
    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }
    #[cfg(target_os = "macos")]
    fn check_command_target(&self, bin: &Path) -> Result<()> {
        self.verified_version(bin).map(|_| ())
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
        let layout = DiscoveryLayout {
            name: "mailpit",
            formula: "mailpit",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(releases::MailpitRelease::DIRECTORY);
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
        for c in candidates {
            permit.check()?;
            if (c.source == "PoC" || c.bin.starts_with(&packages))
                && !Packages::<releases::MailpitRelease>::owned_bin(&packages, &c.bin)
            {
                continue;
            }
            let version = self
                .cache
                .probe_with_fingerprint(
                    &c.bin,
                    "mailpit/version-offline/2",
                    || permit.check(),
                    |s: &String| version_components(s).is_some(),
                    |bin| {
                        let home = self.owner.create_subdirectory(Path::new("home"))?;
                        probe_version(|args| {
                            let mut cmd = probe_in(bin, &home);
                            cmd.args(args);
                            Ok(permit
                                .command_output(&mut cmd, std::time::Duration::from_secs(5))?)
                        })
                    },
                )
                .map(|(version, identity)| {
                    verified.insert(
                        c.bin.clone(),
                        Install {
                            version: version.clone(),
                            identity,
                        },
                    );
                    version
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
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[test]
fn missing_banner_retries_but_a_cancelled_probe_does_not() -> Result<()> {
    use std::os::unix::process::ExitStatusExt;
    let mut calls = vec![];
    let version = probe_version(|args| {
        calls.push(args.join(" "));
        Ok(std::process::Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: if args.len() == 1 {
                b"mailpit v1.20.0 compiled with Go".to_vec()
            } else {
                b"usage".to_vec()
            },
            stderr: vec![],
        })
    })?;
    assert_eq!(version, "1.20.0");
    assert_eq!(calls, ["version --no-release-check", "version"]);
    let mut attempts = 0;
    let result = probe_version(|_| {
        attempts += 1;
        Err(Error::new("cancelled", "probe cancelled"))
    });
    assert_eq!(result.unwrap_err().code, "cancelled");
    assert_eq!(attempts, 1);
    Ok(())
}
