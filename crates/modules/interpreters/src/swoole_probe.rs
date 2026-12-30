use flyenv_platform::{
    scan::ScanPermit,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{path::Path, process::Command, sync::LazyLock, time::Duration};

static VERSION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?im)^\s*Version\s*=>\s*v?([0-9]+(?:\.[0-9]+){1,3})").ok());
static SWOOLE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)swoole(?:-cli)?[^\n]*?v?([0-9]+(?:\.[0-9]+){1,3})").ok());
static PHP: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)PHP\s+v?([0-9]+(?:\.[0-9]+){1,3})").ok());

pub(super) fn parse(text: &str) -> Option<String> {
    [VERSION.as_ref()?, SWOOLE.as_ref()?, PHP.as_ref()?]
        .into_iter()
        .find_map(|pattern| {
            pattern
                .captures(text)
                .map(|captures| captures[1].to_owned())
        })
}

#[derive(Serialize, Deserialize)]
struct Cached {
    version: String,
    ini: Option<Fingerprint>,
}

fn ini_identity(path: &Path) -> Result<Option<Fingerprint>> {
    match Fingerprint::read(path) {
        Ok(identity) => Ok(Some(identity)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn probe(
    cache: &VersionCache,
    permit: &ScanPermit<'_>,
    bin: &Path,
    rule: &'static str,
    command: impl Fn() -> Command,
) -> Result<(String, Fingerprint)> {
    let ini = bin.with_file_name("php.ini");
    let (cached, identity) = cache.probe_with_fingerprint(
        bin,
        rule,
        || permit.check(),
        |entry: &Cached| {
            flyenv_platform::discovery::version_components(&entry.version).is_some()
                && ini_identity(&ini).is_ok_and(|current| current == entry.ini)
        },
        |_| -> Result<Cached> {
            let before = ini_identity(&ini)?;
            let version = detect(permit, command, before.as_ref().map(|_| ini.as_path()))?;
            if ini_identity(&ini)? != before {
                return Err(Error::new(
                    "probe",
                    "php.ini changed during Swoole CLI detection",
                ));
            }
            Ok(Cached {
                version,
                ini: before,
            })
        },
    )?;
    Ok((cached.version, identity))
}

pub(super) fn detect(
    permit: &ScanPermit<'_>,
    command: impl Fn() -> Command,
    ini: Option<&Path>,
) -> Result<String> {
    let mut failure = Error::new("version", "No Swoole CLI version reported");
    let info = &["--ri", "swoole"][..];
    for (config, args) in [
        (ini, info),
        (ini, &["-v"]),
        (None, info),
        (None, &["-v"]),
        (None, &["--version"]),
    ] {
        permit.check()?;
        let mut cmd = command();
        if let Some(path) = config {
            cmd.arg("-c").arg(path);
        }
        let output = match permit.isolated_output(cmd.args(args), Duration::from_secs(5)) {
            Ok(output) => output,
            Err(error) => {
                failure = error.into();
                continue;
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if output.status.success() {
            if let Some(version) = parse(&format!("{stdout}\n{stderr}")) {
                return Ok(version);
            }
        } else {
            let detail = stderr
                .lines()
                .chain(stdout.lines())
                .find(|line| !line.is_empty())
                .unwrap_or("");
            failure = Error::new(
                "probe",
                format!(
                    "swoole-cli {}: {}",
                    output.status,
                    detail.chars().take(256).collect::<String>()
                ),
            );
        }
    }
    permit.check()?;
    Err(failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_banner_priority() {
        assert_eq!(
            parse("PHP 8.3.2\r\nSwoole 5.0\r\nVersion => v6.0.2").as_deref(),
            Some("6.0.2")
        );
        assert_eq!(parse("Swoole-CLI v5.1.8 (cli)").as_deref(), Some("5.1.8"));
        assert_eq!(parse("PHP v8.3.2").as_deref(), Some("8.3.2"));
        assert_eq!(parse("dyld: symbol missing"), None);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod discovery_tests {
    use crate::{InterpreterModule, Runtime};
    use flyenv_module_api::module::InstallationProvider;
    use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
    use std::{fs, os::unix::fs::PermissionsExt, path::Path, sync::Arc};

    fn module(root: &Path) -> InterpreterModule {
        InterpreterModule::new(
            Runtime::SwooleCli,
            root,
            Arc::new(VersionCache::new(root.join("cache"))),
            Arc::new(DiscoveryEnvironment::default()),
            Arc::new(|| Ok(false)),
        )
        .unwrap()
    }

    #[test]
    fn a_broken_project_list_does_not_disable_the_version_provider() {
        use flyenv_module_api::module::SoftwareModule;
        let root = tempfile::tempdir().unwrap();
        let file = module(root.path()).projects.root().join("projects.json");
        fs::write(&file, "[broken").unwrap();
        let app = module(root.path());
        assert!(app.versions().is_some());
        assert!(app.projects.project_directory("old").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "[broken");
        fs::write(&file, r#"[{"id":"old","path":"/tmp/api"}]"#).unwrap();
        assert_eq!(
            app.projects.project_directory("old").unwrap(),
            Path::new("/tmp/api")
        );
    }

    #[test]
    fn ini_changes_invalidate_cached_nested_runtime_and_failures_retry() {
        let root = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let nested = external.path().join("runtime/swoole-cli");
        fs::create_dir_all(&nested).unwrap();
        let bin = nested.join("swoole-cli");
        let ini = nested.join("php.ini");
        let calls = nested.join("calls");
        fs::write(
            &bin,
            r#"#!/bin/sh
echo "$*" >> calls
if [ -f broken ]; then exit 1; fi
if [ "$1" = "-c" ]; then
    [ "$3" = "-v" ] || exit 2
    cat "$2" >&2
else
    echo "Version => 5.1.8"
fi
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let app = module(root.path());
        let dir = external.path().canonicalize().unwrap();
        let version = || {
            // The aggregate scan may fail when this is the only available
            // installation. Assert the same per-binary result on both hosts.
            let report = app
                .scan_report_in_batch(std::slice::from_ref(&dir), &Default::default())
                .unwrap();
            let target = bin.canonicalize().unwrap();
            let version = report
                .items
                .into_iter()
                .find(|row| row.bin == target)
                .map(|row| row.version);
            assert_eq!(
                report
                    .issues
                    .iter()
                    .any(|issue| issue.bin == target && issue.error.code == "probe"),
                version.is_none()
            );
            version
        };
        assert_eq!(version().as_deref(), Some("5.1.8"));
        assert_eq!(version().as_deref(), Some("5.1.8"));
        assert_eq!(fs::read_to_string(&calls).unwrap(), "--ri swoole\n");
        assert!(!ini.exists());
        fs::write(&ini, "Swoole CLI v6.0.1").unwrap();
        assert_eq!(version().as_deref(), Some("6.0.1"));
        assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 3);
        fs::write(&ini, "Swoole CLI v6.0.2").unwrap();
        assert_eq!(version().as_deref(), Some("6.0.2"));
        fs::remove_file(&ini).unwrap();
        fs::write(nested.join("broken"), "").unwrap();
        assert_eq!(version(), None);
        fs::remove_file(nested.join("broken")).unwrap();
        assert_eq!(version().as_deref(), Some("5.1.8"));
        assert!(!nested.join("php").exists());
        let primary = dir.join("swoole-cli");
        fs::copy(&bin, &primary).unwrap();
        let rows = app.scan(std::slice::from_ref(&dir)).unwrap();
        assert!(rows.iter().any(|item| item.bin == primary));
        assert!(
            !rows
                .iter()
                .any(|item| item.bin == bin.canonicalize().unwrap())
        );
    }

    #[test]
    #[ignore = "requires the official macOS Swoole CLI directory"]
    fn official_runtime() {
        let dir = std::path::PathBuf::from(std::env::var_os("FLYENV_SWOOLE_DIR").unwrap());
        let bin = dir.join("swoole-cli").canonicalize().unwrap();
        let root = tempfile::tempdir().unwrap();
        let app = module(root.path());
        let rows = app.scan(&[dir]).unwrap();
        let found = rows.iter().find(|row| row.bin == bin).unwrap();
        assert_eq!(
            found.version,
            std::env::var("FLYENV_SWOOLE_VERSION").unwrap()
        );
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn no_ini_retries_both_plain_probes_before_version() {
    use flyenv_platform::scan::ScanControl;
    use std::fs;
    let work = tempfile::tempdir().unwrap();
    let run = || {
        let mut command = Command::new("/bin/sh");
        command.current_dir(work.path()).args([
            "-c",
            r#"
echo "$*" >> calls
case "$(wc -l < calls | tr -d ' ')" in
    4) echo 'Swoole-CLI 5.1.8' ;;
    *) exit 1 ;;
esac"#,
            "probe",
        ]);
        command
    };
    let control = ScanControl::default();
    let permit = control.start().unwrap();
    let found = detect(&permit, run, None);
    assert_eq!(
        fs::read_to_string(work.path().join("calls")).unwrap(),
        "--ri swoole\n-v\n--ri swoole\n-v\n"
    );
    assert_eq!(found.unwrap(), "5.1.8");
}
