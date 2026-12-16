use super::{OllamaModule, releases::OllamaRelease};
use flyenv_core::download::managed_zip::{Packages, Publisher};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch, lock};
use std::{
    collections::BTreeMap,
    path::Path,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::Ordering,
    time::Duration,
};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Installed {
    pub version: String,
    pub fingerprint: Fingerprint,
}

pub(super) fn probe_in(bin: &Path, root: &Path) -> Result<(tempfile::TempDir, Command)> {
    let directory = tempfile::Builder::new()
        .prefix("ollama-probe-")
        .tempdir_in(root)?;
    let home = directory.path();
    let mut command = Command::new(bin);
    command
        .env_clear()
        .current_dir(
            bin.parent()
                .ok_or_else(|| Error::new("path", "Missing Ollama directory"))?,
        )
        .env("OLLAMA_HOST", "127.0.0.1:0")
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .arg("--version");
    Ok((directory, command))
}

pub(super) fn version_key(version: &str) -> Option<Vec<u32>> {
    let (release, stage) = if let Some((release, rc)) = version.split_once("-rc") {
        if rc.is_empty() || !rc.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        (release, [0, rc.parse().ok()?])
    } else {
        (version, [1, 0])
    };
    let mut key = version_components(release)?;
    key.resize(5, 0);
    key.extend(stage);
    Some(key)
}

pub(super) fn parse_version(output: Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        for marker in ["client version is ", "version is "] {
            for line in stdout.lines().chain(stderr.lines()) {
                if let Some((_, raw)) = line.split_once(marker) {
                    let version = raw.trim();
                    if version_key(version).is_some() {
                        return Ok(version.into());
                    }
                }
            }
        }
    }
    Err(Error::new(
        "version",
        format!(
            "Ollama --version ({}): {}",
            output.status,
            format!("{stdout}{stderr}")
                .chars()
                .take(512)
                .collect::<String>()
        ),
    ))
}

impl InstallationProvider for OllamaModule {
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
            name: OllamaRelease::BIN,
            formula: "ollama",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(OllamaRelease::DIRECTORY);
        let candidates = discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let probe_root = self.owner.create_subdirectory(Path::new("probe"))?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            if (candidate.source == "PoC" || candidate.bin.starts_with(&packages))
                && !Packages::<OllamaRelease>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "ollama/--version/1",
                    || permit.check(),
                    |version: &String| version_key(version).is_some(),
                    |bin| {
                        self.check_bundle(bin)?;
                        let (_private, mut probe) = probe_in(bin, &probe_root)?;
                        parse_version(permit.command_output(&mut probe, Duration::from_secs(10))?)
                    },
                )
                .map(|(version, fingerprint)| {
                    verified.insert(
                        candidate.bin.clone(),
                        Installed {
                            version: version.clone(),
                            fingerprint,
                        },
                    );
                    version
                });
            report.record(
                Installation {
                    version: String::new(),
                    bin: candidate.bin,
                    install_dir: candidate.install_dir,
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
            .sort_by_cached_key(|row| std::cmp::Reverse(version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    #[test]
    fn prefers_client_from_stderr_and_sorts_rc_before_stable() {
        let output = |stdout: &str, stderr: &str, code| Output {
            status: ExitStatus::from_raw(code),
            stdout: stdout.into(),
            stderr: stderr.into(),
        };
        assert_eq!(
            parse_version(output(
                "ollama version is 0.35.1\r\n",
                "Warning: client version is 0.40.23-rc0\r\n",
                0
            ))
            .unwrap(),
            "0.40.23-rc0"
        );
        assert_eq!(
            parse_version(output("", "ollama version is 0.35.1", 0)).unwrap(),
            "0.35.1"
        );
        assert!(parse_version(output("", "", 0)).is_err());
        assert!(parse_version(output("ollama version is 0.35.1", "", 256)).is_err());
        assert!(version_key("0.35.1") > version_key("0.35.1-rc10"));
        assert!(version_key("0.35.1-rc10") > version_key("0.35.1-rc2"));
        assert!(version_key("0.35.1-rc../").is_none());
    }
}
