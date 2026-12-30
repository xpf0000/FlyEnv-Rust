use flyenv_platform::scan::ScanPermit;
use flyenv_shared::{Error, Result};
use regex::Regex;
use std::{
    process::{Command, Output},
    sync::LazyLock,
    time::Duration,
};

// The original parser prefers the rr banner even when stdout begins with a
// different tool's bare version and rr writes its own version to stderr.
static BANNER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:rr|roadrunner).*?(?:version)?[^0-9v]*v?([0-9]+(?:\.[0-9]+){1,3})").ok()
});
static BARE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^v?([0-9]+(?:\.[0-9]+){1,3})").ok());

pub(super) fn parse(text: &str) -> Option<String> {
    BANNER
        .as_ref()?
        .captures(text)
        .or_else(|| BARE.as_ref()?.captures(text.trim()))
        .map(|captures| captures[1].to_owned())
}

fn version(arg: &str, output: Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.success() {
        return parse(&format!("{stdout}\n{stderr}"))
            .ok_or_else(|| Error::new("version", format!("rr {arg} did not report a version")));
    }
    let detail = stderr
        .lines()
        .chain(stdout.lines())
        .find(|s| !s.trim().is_empty())
        .unwrap_or("");
    Err(Error::new(
        "probe",
        format!(
            "rr {arg} ({}): {}",
            output.status,
            detail.chars().take(256).collect::<String>()
        ),
    ))
}

pub(super) fn detect(permit: &ScanPermit<'_>, command: impl Fn() -> Command) -> Result<String> {
    probe(
        || Ok(permit.check()?),
        |arg| Ok(permit.isolated_output(command().arg(arg), Duration::from_secs(5))?),
    )
}

pub(super) fn probe(
    check: impl Fn() -> Result<()>,
    output: impl Fn(&str) -> Result<Output>,
) -> Result<String> {
    let run = |arg: &str| {
        check()?;
        let result = output(arg)?;
        check()?;
        version(arg, result)
    };
    let first = match run("--version") {
        Ok(value) => return Ok(value),
        Err(error) => error,
    };
    check()?;
    run("version")
        .map_err(|last| Error::new(last.code, format!("{}\n{}", first.message, last.message)))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::{InterpreterModule, Runtime};
    use flyenv_module_api::module::InstallationProvider;
    use flyenv_platform::version_cache::VersionCache;
    use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};

    #[test]
    fn original_banners_and_bare_versions() {
        assert_eq!(
            parse("rr version 2025.1.15 (build time: 2026-06-17, go1.26.4)").as_deref(),
            Some("2025.1.15")
        );
        assert_eq!(
            parse("1.2\r\nRoadRunner VERSION v2.3.4.5").as_deref(),
            Some("2.3.4.5")
        );
        assert_eq!(parse("  v2.3-beta").as_deref(), Some("2.3"));
        assert_eq!(parse("go1.26.4"), None);
    }

    #[test]
    fn fallback_uses_binary_directory_caches_success_and_retries_failure() {
        let root = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let dir = external.path().canonicalize().unwrap();
        let bin = dir.join("rr");
        let calls = dir.join("calls");
        let write = |body: &str| {
            fs::write(&bin, format!("#!/bin/sh\necho \"$1\" >> calls\n{body}\n")).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        };
        write(
            r#"if [ "$1" = "--version" ]; then echo "rr v9.9"; exit 1; fi
if [ ! -f ready ]; then exit 2; fi
if [ -n "$CARGO_MANIFEST_DIR" ]; then exit 47; fi
echo 1.2
echo "RoadRunner version v2025.1.15" >&2"#,
        );
        let app = InterpreterModule::new(
            Runtime::RoadRunner,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let scan = || {
            // The aggregate scan may fail when this is the only available
            // installation. Assert the same per-binary result on both hosts.
            let report = app
                .scan_report_in_batch(std::slice::from_ref(&dir), &Default::default())
                .unwrap();
            let target = bin.clone();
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
        assert_eq!(scan(), None);
        fs::write(dir.join("ready"), "").unwrap();
        assert_eq!(scan().as_deref(), Some("2025.1.15"));
        assert_eq!(scan().as_deref(), Some("2025.1.15"));
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "--version\nversion\n--version\nversion\n"
        );
        write("echo 'rr v2025.1.16'");
        assert_eq!(scan().as_deref(), Some("2025.1.16"));
        assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 5);
    }
}
