use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    process::{Command, Output},
    time::Duration,
};

pub(crate) fn probe_command(bin: &Path, home: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env_clear()
        .current_dir(bin.parent().unwrap_or(home))
        .arg("--version")
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .env("DENO_NO_UPDATE_CHECK", "1")
        .env("DO_NOT_TRACK", "1");
    cmd
}

fn release(runtime: Runtime, version: &str) -> Option<Vec<u32>> {
    let numbers = match runtime {
        Runtime::Bun => version,
        Runtime::Deno => version.split(['-', '+']).next()?,
    };
    if !version
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
    {
        return None;
    }
    version_components(numbers)
}
pub(crate) fn parse(runtime: Runtime, output: Output) -> Result<String> {
    let error = || {
        Error::new(
            "version",
            format!("Executable did not report a {} version", runtime.id()),
        )
    };
    if !output.status.success() {
        return Err(error());
    }
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    let value = out
        .lines()
        .chain(err.lines())
        .find_map(|line| match runtime {
            Runtime::Bun => line
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .map(|s| s.trim_matches('.'))
                .find(|s| version_components(s).is_some()),
            // The following lines carry the V8 and TypeScript versions, not the runtime.
            Runtime::Deno => line
                .trim_start()
                .strip_prefix("deno ")?
                .split_whitespace()
                .next()
                .filter(|s| release(runtime, s).is_some()),
        });
    value.map(str::to_owned).ok_or_else(error)
}

impl InstallationProvider for JsRuntimeModule {
    fn installation_revision(&self) -> u64 {
        self.packages.revision()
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
        self.scans.with_owner(|| self.discover(dirs, batch))
    }
}

impl JsRuntimeModule {
    pub(super) fn discover_binding(&self, bin: &Path) -> Result<()> {
        self.scans.with_owner(|| {
            if !lock(&self.verified)?.contains_key(bin) {
                self.environment.generation();
                self.discover(&self.get_preferences()?.dirs, &Default::default())?
                    .verified()?;
            }
            Ok(())
        })
    }

    fn discover(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let name = self.runtime.id();
        let layout = DiscoveryLayout {
            name,
            formula: name,
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.projects.root().join("packages");
        let rows = discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut verified = BTreeMap::new();
        let mut report = InstallationScan::default();
        let rule = match self.runtime {
            Runtime::Bun => "bun/--version/1",
            Runtime::Deno => "deno/--version/1",
        };
        let home = self.projects.root().join("probe-home");
        if home.canonicalize()? != home {
            return Err(Error::new("ownership", "Invalid runtime probe directory"));
        }
        for row in rows {
            if row.source == "PoC" && !self.packages.owned_bin(&row.bin) {
                continue;
            }
            let version = self
                .cache
                .probe_with_fingerprint(
                    &row.bin,
                    rule,
                    || permit.check(),
                    |v: &String| release(self.runtime, v).is_some(),
                    |bin| {
                        let out = permit.isolated_output(
                            &mut probe_command(bin, &home),
                            Duration::from_secs(5),
                        )?;
                        parse(self.runtime, out)
                    },
                )
                .map(|(version, identity)| {
                    verified.insert(
                        row.bin.clone(),
                        Installed {
                            version: version.clone(),
                            dir: row.install_dir.clone(),
                            identity,
                        },
                    );
                    version
                });
            report.record(
                Installation {
                    components: Default::default(),
                    install_dir: row.install_dir,
                    bin: row.bin,
                    version: String::new(),
                    in_path: row.in_path,
                    in_environment: row.in_environment,
                    source: row.source.into(),
                    aliases: row.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|r| std::cmp::Reverse(release(self.runtime, &r.version)));
        let mut current = lock(&self.verified)?;
        permit.check()?;
        *current = verified;
        Ok(report)
    }
}

#[test]
fn js_runtime_probes_replace_ambient_settings_but_keep_deno_flags() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let root = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    for runtime in [Runtime::Bun, Runtime::Deno] {
        let bin = dir.path().canonicalize().unwrap().join(runtime.id());
        fs::write(&bin, r#"#!/bin/sh
[ -z "$CARGO_MANIFEST_DIR" ] && [ "$DENO_NO_UPDATE_CHECK" = 1 ] && [ "$DO_NOT_TRACK" = 1 ] || exit 47
echo 'deno 2.1.1'
"#).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let app = JsRuntimeModule::new(
            runtime,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let scan = app
            .scan_report_in_batch(&[dir.path().to_owned()], &Default::default())
            .unwrap();
        assert!(
            scan.items
                .iter()
                .any(|row| row.bin == bin && row.version == "2.1.1"),
            "{}",
            bin.display()
        );
    }
}
