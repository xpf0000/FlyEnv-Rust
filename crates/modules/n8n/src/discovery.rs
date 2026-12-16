use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{discovery::version_components, scan, version_cache::Fingerprint};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{os::unix::fs::PermissionsExt, process::Command, time::Duration};

pub(super) struct Verified {
    pub version: String,
    pub identity: Fingerprint,
}

fn parse(text: &str) -> Result<String> {
    text.split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|s| s.trim_matches('.'))
        .find_map(version_components)
        .map(|parts| {
            parts
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(".")
        })
        .ok_or_else(|| Error::new("version", "Missing n8n version"))
}
fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

impl InstallationProvider for N8n {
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
        let profile = self.profile(true)?;
        let mut candidates = Vec::new();
        if !profile.fixture {
            candidates.extend(
                [
                    "/usr/local/bin/n8n",
                    "/usr/bin/n8n",
                    "/opt/homebrew/bin/n8n",
                ]
                .map(PathBuf::from),
            );
            candidates.extend(
                [".npm-global", ".yarn", ".volta", ".nvm/default"]
                    .map(|dir| profile.home.join(dir).join("bin/n8n")),
            );
        }
        let active = std::env::split_paths(&profile.search)
            .filter(|p| !profile.fixture || p.starts_with(&profile.home))
            .map(|p| p.join("n8n"))
            .find(|p| executable(p));
        candidates.extend(active.clone());
        for dir in dirs {
            permit.check()?;
            if profile.fixture && !dir.starts_with(&profile.home) {
                continue;
            }
            for base in [dir.to_owned(), dir.join("bin")] {
                if let Ok(entries) = batch.listing(&base, || permit.check()) {
                    candidates.extend(
                        entries
                            .files_and_links()
                            .filter(|path| path.file_name().is_some_and(|n| n == "n8n"))
                            .map(Path::to_owned),
                    );
                }
            }
        }
        let active = active.and_then(|p| p.canonicalize().ok());
        let mut report = InstallationScan::default();
        let mut seen = std::collections::HashSet::new();
        let mut verified = BTreeMap::new();
        for path in candidates {
            permit.check()?;
            if !executable(&path) {
                continue;
            }
            let bin = path.canonicalize()?;
            if profile.fixture && !bin.starts_with(&profile.home) || !seen.insert(bin.clone()) {
                continue;
            }
            let version = self
                .cache
                .version(
                    &bin,
                    "n8n/--version/2",
                    || permit.check(),
                    |v| version_components(v).is_some(),
                    |exe| {
                        let mut command = Command::new(exe);
                        command
                            .arg("--version")
                            .current_dir(exe.parent().ok_or_else(invalid)?)
                            .env("PATH", &profile.search)
                            .env("HOME", &profile.home);
                        let timeout = Duration::from_secs(8);
                        let output = if profile.fixture {
                            flyenv_platform::command::isolated_output(
                                &mut command,
                                timeout,
                                || permit.check(),
                            )?
                        } else {
                            permit.command_output(&mut command, timeout)?
                        };
                        if !output.status.success() {
                            return Err(Error::new("version", "n8n --version failed"));
                        }
                        let mut text = output.stdout;
                        text.extend(output.stderr);
                        parse(&String::from_utf8_lossy(&text))
                    },
                )
                .and_then(|version| {
                    verified.insert(
                        bin.clone(),
                        Verified {
                            version: version.clone(),
                            identity: Fingerprint::read(&bin)?,
                        },
                    );
                    Ok(version)
                });
            let parent = bin.parent().ok_or_else(invalid)?;
            let install_dir = if parent.ends_with("bin") {
                parent.parent().unwrap_or(parent)
            } else {
                parent
            };
            let in_path = active.as_ref() == Some(&bin);
            report.record(
                Installation {
                    components: Default::default(),
                    version: String::new(),
                    install_dir: install_dir.into(),
                    source: "npm".into(),
                    in_path,
                    in_environment: in_path,
                    aliases: vec![],
                    paths: Default::default(),
                    bin,
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|v| std::cmp::Reverse(version_components(&v.version)));
        let mut saved = lock(&self.verified)?;
        permit.check()?;
        *saved = verified;
        Ok(report)
    }
}
