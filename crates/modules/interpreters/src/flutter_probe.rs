//! The installed list uses the numeric Flutter banner. General resolves the
//! command independently, preferring PATH and preserving prerelease labels.
use super::{InterpreterModule, Runtime};
use flyenv_module_api::preferences::VersionPreferencesProvider;
use flyenv_platform::{
    discovery::{Candidate, DiscoveryLayout, discover_with_layout, version_components},
    scan::ScanPermit,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch};
use regex::Regex;
use serde::Serialize;
use std::{
    collections::HashSet,
    env,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

// The SDK serializes --version, --machine and doctor on its startup lock.
// A cold macOS SDK can spend more than 15s there. ScanPermit still caps the
// entire installed list at the caller's deadline, including queue time.
const TIMEOUT: Duration = if cfg!(target_os = "macos") {
    Duration::from_secs(30)
} else {
    Duration::from_secs(15)
};

pub(super) use super::flutter_version::{Cached, metadata, parse};

fn configure(command: &mut Command) -> &mut Command {
    command
        .env("FLUTTER_SUPPRESS_ANALYTICS", "true")
        .env("CI", "true")
        .env("LANG", "en_US.UTF-8")
}

pub(super) fn probe(
    cache: &VersionCache,
    permit: &ScanPermit<'_>,
    bin: &Path,
    rule: &'static str,
    mut command: Command,
) -> Result<(Cached, Fingerprint)> {
    cache.probe_with_fingerprint(
        bin,
        rule,
        || permit.check(),
        |item: &Cached| {
            version_components(&item.version).is_some()
                && metadata(bin).is_ok_and(|id| id == item.metadata)
        },
        |_| -> Result<Cached> {
            let out = permit.isolated_output(configure(&mut command).arg("--version"), TIMEOUT)?;
            let version = Runtime::Flutter.parse(out)?;
            // The first invocation can create the version file.
            Ok(Cached {
                version,
                metadata: metadata(bin)?,
            })
        },
    )
}

fn roots(
    custom: &[PathBuf],
    batch: &DirectoryBatch,
    permit: &ScanPermit<'_>,
) -> Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    if let Some(root) = env::var_os("FLUTTER_ROOT")
        .map(|value| match value.to_str() {
            Some(text) => PathBuf::from(text.trim()),
            None => PathBuf::from(value),
        })
        .filter(|p| p.is_absolute())
    {
        dirs.push(root);
    }
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        dirs.extend(["development/flutter", "flutter"].map(|sub| home.join(sub)));
    }
    dirs.extend(["/opt/flutter", "/usr/local/flutter"].map(PathBuf::from));
    dirs.extend_from_slice(custom);
    if let Ok(paths) = flyenv_platform::paths::ServerPaths::current() {
        if let Ok(entries) = batch.listing(&paths.app, || permit.check()) {
            let mut legacy = entries
                .directories()
                .filter(|path| {
                    path.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("static-flutter-"))
                })
                .map(Path::to_owned)
                .collect::<Vec<_>>();
            legacy.sort_by(|a, b| b.cmp(a));
            dirs.extend(legacy);
        }
        permit.check()?;
    }
    let mut seen = HashSet::new();
    dirs.retain(|p| seen.insert(p.clone()));
    Ok(dirs)
}

#[derive(Serialize)]
pub(super) struct Location {
    #[serde(rename = "flutterBin")]
    pub(super) bin: PathBuf,
    pub(super) source: &'static str,
    #[serde(rename = "searchDirs")]
    pub(super) search_dirs: Vec<PathBuf>,
}

fn resolve(rows: Vec<Candidate>, search_dirs: Vec<PathBuf>, custom: &[PathBuf]) -> Location {
    // Directory aliases can be symlinks. Compare resolved paths, but display
    // the original strings in the search diagnostics.
    let canonical = |path: &PathBuf| path.canonicalize().unwrap_or_else(|_| path.clone());
    let roots = search_dirs.iter().map(canonical).collect::<Vec<_>>();
    let chosen = rows.into_iter().min_by_key(|row| {
        if row.in_path {
            return 0;
        }
        if matches!(row.source, "System" | "MacPorts") {
            return 1;
        }
        2 + roots
            .iter()
            .position(|dir| row.bin.starts_with(dir))
            .unwrap_or(roots.len())
    });
    let Some(row) = chosen else {
        return Location {
            bin: PathBuf::new(),
            source: "unknown",
            search_dirs,
        };
    };
    if row.in_path {
        return Location {
            bin: row.bin,
            source: "path",
            search_dirs: vec![],
        };
    }
    let source = if matches!(row.source, "PoC" | "FlyEnv") {
        "flyenv"
    } else if custom.iter().any(|dir| row.bin.starts_with(canonical(dir))) {
        "custom"
    } else {
        "default"
    };
    Location {
        bin: row.bin,
        source,
        search_dirs,
    }
}

impl InterpreterModule {
    pub(super) fn flutter_candidates(
        &self,
        custom: &[PathBuf],
        batch: &DirectoryBatch,
        permit: &ScanPermit<'_>,
    ) -> Result<(Vec<Candidate>, Vec<PathBuf>)> {
        let dirs = roots(custom, batch, permit)?;
        let packages = self.projects.root().join("packages");
        let layout = DiscoveryLayout {
            name: "flutter",
            formula: "flutter",
            alternatives: &["flutter", "bin/flutter", "flutter/bin/flutter"],
            system_roots: &[],
        };
        let rows = discover_with_layout(
            layout,
            Some(&packages),
            &dirs,
            permit,
            &self.environment,
            batch,
        )?;
        Ok((rows, dirs))
    }

    pub(super) fn flutter_location(&self) -> Result<Location> {
        self.scans.with_owner(|| {
            let batch = DirectoryBatch::default();
            let packages = self.projects.root().join("packages");
            // As in _resolveFlutterBinInfo, a PATH match needs neither an SDK
            // directory walk nor a package-manager lookup.
            for root in batch.search_path().entries().filter(|p| p.is_absolute()) {
                flyenv_platform::command::check_active()?;
                if let Ok(bin) = root.join("flutter").canonicalize()
                    && bin
                        .metadata()
                        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                    && (!bin.starts_with(&packages)
                        || self
                            .archive
                            .as_ref()
                            .is_some_and(|archive| archive.owns(&packages, &bin)))
                {
                    return Ok(Location {
                        bin,
                        source: "path",
                        search_dirs: vec![],
                    });
                }
            }
            let custom = self.get_preferences()?.dirs;
            self.environment.generation();
            let permit = self.scans.start()?;
            let (mut rows, dirs) = self.flutter_candidates(&custom, &batch, &permit)?;
            rows.retain(|row| {
                !(row.source == "PoC" || row.bin.starts_with(&packages))
                    || self
                        .archive
                        .as_ref()
                        .is_some_and(|archive| archive.owns(&packages, &row.bin))
            });
            let location = resolve(rows, dirs, &custom);
            permit.check()?;
            Ok(location)
        })
    }

    pub(super) fn flutter_bin(&self) -> Result<PathBuf> {
        let location = self.flutter_location()?;
        if location.bin.as_os_str().is_empty() {
            return Err(Error::new("missing", "Flutter binary not found"));
        }
        Ok(location.bin)
    }

    pub(super) fn flutter_sdk_info(&self) -> Result<SdkInfo> {
        let location = self.flutter_location()?;
        let home = self.projects.root().join("probe-home");
        if home.canonicalize()? != home {
            return Err(Error::new("ownership", "Invalid runtime probe directory"));
        }
        let details = if location.bin.as_os_str().is_empty() {
            Err(Error::new("missing", "Flutter binary not found"))
        } else {
            self.flutter_lease(&location.bin)
                .and_then(|_lease| sdk_details(&location.bin, &home))
        };
        let ok = details.is_ok();
        let (details, message) = match details {
            Ok(details) => (details, String::new()),
            Err(error) => (Details::default(), error.message),
        };
        Ok(SdkInfo {
            ok,
            message,
            location,
            details,
        })
    }
}

#[derive(Serialize)]
pub(super) struct SdkInfo {
    ok: bool,
    message: String,
    #[serde(flatten)]
    location: Location,
    #[serde(flatten)]
    details: Details,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct Details {
    flutter_version: String,
    dart_version: String,
    channel: String,
    engine_revision: String,
    build_date: String,
    raw: String,
}

fn machine(raw: &str) -> Option<Details> {
    let value = serde_json::from_str::<serde_json::Value>(raw).ok()?;
    let field = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| value[*name].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    let flutter_version = field(&["flutterVersion", "frameworkVersion"]);
    if flutter_version.is_empty() {
        return None;
    }
    Some(Details {
        flutter_version,
        dart_version: field(&["dartSdkVersion", "dart"]),
        channel: field(&["channel"]),
        engine_revision: field(&["engineRevision", "engineVersion"]),
        build_date: field(&["buildDate"]),
        raw: raw.to_owned(),
    })
}

fn banner(raw: String) -> Result<Details> {
    let read = |pattern: &str| -> Result<String> {
        let re = Regex::new(pattern).map_err(|e| Error::new("version", e))?;
        Ok(re
            .captures(&raw)
            .map(|c| c[1].to_owned())
            .unwrap_or_default())
    };
    let flutter_version = read(r"Flutter\s+([0-9][\w.\-]*)")?;
    if flutter_version.is_empty() {
        return Err(Error::new(
            "version",
            "Executable did not report a Flutter version",
        ));
    }
    Ok(Details {
        flutter_version,
        dart_version: read(r"Dart\s+([0-9][\w.\-]*)")?,
        channel: read(r"(?i)\bchannel\s+(\w+)")?,
        engine_revision: read(r"(?i)Engine\s+(?:[•·]\s*)?revision\s+([a-f0-9]+)")?,
        build_date: read(r"([0-9]{4}-[0-9]{2}-[0-9]{2}\s+[0-9]{2}:[0-9]{2})")?,
        raw,
    })
}

fn sdk_details(bin: &Path, home: &Path) -> Result<Details> {
    let run = |args: &[&str]| {
        let mut cmd = Command::new(bin);
        cmd.env_clear()
            .env("HOME", home)
            .env("TMPDIR", home)
            .env("PATH", "/usr/bin:/bin")
            .current_dir(bin.parent().unwrap_or(home))
            .args(args);
        flyenv_platform::command::isolated_output(
            configure(&mut cmd),
            TIMEOUT,
            flyenv_platform::command::check_active,
        )
    };
    if let Ok(output) = run(&["--version", "--machine"])
        && output.status.success()
        && let Some(details) = machine(String::from_utf8_lossy(&output.stdout).trim())
    {
        return Ok(details);
    }
    let output = run(&["--version"])?;
    if !output.status.success() {
        return Err(Error::new(
            "probe",
            format!(
                "flutter --version ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
                    .chars()
                    .take(256)
                    .collect::<String>()
            ),
        ));
    }
    banner(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_platform::scan::ScanControl;
    use std::fs;

    #[test]
    fn machine_aliases_and_plain_version_fallback() {
        let sdk=machine(r#"{"frameworkVersion":"3.52.0-0.1.pre","dart":"3.6","channel":"beta","engineVersion":"abc","buildDate":"2025"}"#).unwrap();
        assert_eq!(sdk.flutter_version, "3.52.0-0.1.pre");
        assert_eq!(sdk.dart_version, "3.6");
        assert_eq!(sdk.engine_revision, "abc");
        assert_eq!(sdk.build_date, "2025");
        assert!(machine("{}").is_none());
        let text = "Flutter 3.52.0-0.1.pre • channel beta\nFramework • revision 88 (2026-05-02 10:20)\nEngine • revision a1b2\nTools • Dart 3.12.2";
        assert_eq!(parse(text).as_deref(), Some("3.52.0"));
        assert_eq!(parse("Dart 3.1 • Flutter unknown"), None);
        let fallback = banner(text.to_owned()).unwrap();
        assert_eq!(fallback.flutter_version, "3.52.0-0.1.pre");
        assert_eq!(fallback.channel, "beta");
        assert_eq!(fallback.engine_revision, "a1b2");
        assert_eq!(fallback.dart_version, "3.12.2");
        assert_eq!(fallback.build_date, "2026-05-02 10:20");
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "models the startup lock during Flutter doctor on a cold SDK"]
    fn cold_doctor_lock_can_clear_during_the_scan_budget() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let bin = root.join("flutter");
        fs::write(
            &bin,
            r#"#!/bin/sh
test "$*" = "--version" || exit 3
echo 'Waiting for another flutter command to release the startup lock...' >&2
/bin/sleep 16
echo 'Flutter 3.50.4 • channel stable'
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let cache = VersionCache::new(root.join("cache"));
        let control = ScanControl::default();
        let permit = control.start().unwrap();
        let (row, _) = probe(
            &cache,
            &permit,
            &bin,
            "flutter/--version/1",
            Command::new(&bin),
        )
        .unwrap();
        assert_eq!(row.version, "3.50.4");
    }

    #[test]
    fn installed_cache_invalidates_on_sdk_change_without_replacing_launcher() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let bin = root.join("bin/flutter");
        let version = root.join("version");
        fs::create_dir(root.join("bin")).unwrap();
        fs::write(
            &bin,
            r#"#!/bin/sh
echo "$*" >> calls
if [ "$2" = "--machine" ]; then echo invalid; exit 0; fi
if [ ! -f version ]; then exit 4; fi
printf 'Flutter %s • channel stable\n' "$(cat version)" >&2
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let cache = VersionCache::new(root.join("cache"));
        let control = ScanControl::default();
        let permit = control.start().unwrap();
        let scan = || {
            let mut command = Command::new(&bin);
            command.current_dir(&root);
            probe(&cache, &permit, &bin, "flutter/--version/1", command)
        };
        assert!(scan().is_err());
        fs::write(&version, "3.0.0").unwrap();
        assert_eq!(scan().unwrap().0.version, "3.0.0");
        let (cached, identity) = scan().unwrap();
        assert_eq!(cached.version, "3.0.0");
        // A project may start without a second scan. Its verified row must
        // retain the same SDK metadata that the version cache actually read.
        use crate::{Installed, ProjectRuntime};
        use std::sync::Arc;
        let app = InterpreterModule::new(
            Runtime::Flutter,
            &root,
            Arc::new(VersionCache::new(root.join("app-cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        app.verified.lock().unwrap().insert(
            bin.clone(),
            Installed {
                version: cached.version,
                flutter_metadata: Some(cached.metadata),
                dir: root.clone(),
                identity,
            },
        );
        assert_eq!(app.known(&bin).unwrap().0, "3.0.0");
        fs::write(&version, "3.10.0").unwrap();
        assert_eq!(app.known(&bin).unwrap_err().code, "selection");
        assert_eq!(scan().unwrap().0.version, "3.10.0");
        assert_eq!(
            fs::read_to_string(root.join("calls")).unwrap(),
            "--version\n--version\n--version\n"
        );
        fs::write(root.join("bin/version"), "3.10.0").unwrap();
        let info = sdk_details(&bin, &root).unwrap();
        assert_eq!(info.flutter_version, "3.10.0");
        assert_eq!(
            fs::read_to_string(root.join("bin/calls")).unwrap(),
            "--version --machine\n--version\n"
        );
    }

    #[test]
    fn path_wins_and_custom_selection_uses_input_order() {
        let row = |dir: &str, in_path| Candidate {
            bin: Path::new(dir).join("bin/flutter"),
            install_dir: dir.into(),
            source: "Custom",
            in_path,
            in_environment: in_path,
            aliases: vec![],
        };
        let custom = vec![PathBuf::from("/fixture/z"), PathBuf::from("/fixture/a")];
        let location = resolve(
            vec![row("/fixture/a", false), row("/fixture/z", false)],
            custom.clone(),
            &custom,
        );
        assert_eq!(location.bin, custom[0].join("bin/flutter"));
        assert_eq!(location.source, "custom");
        let location = resolve(
            vec![row("/fixture/z", false), row("/fixture/a", true)],
            custom.clone(),
            &custom,
        );
        assert_eq!(location.source, "path");
        assert!(location.search_dirs.is_empty());
        assert_eq!(location.bin, custom[1].join("bin/flutter"));
    }
}
