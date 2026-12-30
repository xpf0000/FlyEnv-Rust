//! FlyEnv's SDK and runtime-only hosts have different version banners.
#[cfg(target_os = "macos")]
use super::Runtime;
use flyenv_platform::scan::ScanPermit;
use flyenv_shared::{Error, Result};
use regex::Regex;
use std::{process::Command, sync::LazyLock, time::Duration};

static SDK: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+){1,4}").ok());
static DIRECT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[0-9]+(?:\.[0-9]+){1,3}(?:[-+]\S+)?$").ok());
static HOST: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?im)^\s*Host:\s*\n\s*Version:\s*([0-9]+(?:\.[0-9]+){1,3}(?:[-+]\S+)?)").ok()
});

pub(super) fn sdk_version(text: &str) -> Option<String> {
    SDK.as_ref()?.find(text).map(|m| m.as_str().to_owned())
}

fn host_version(text: &str) -> Option<&str> {
    HOST.as_ref()?.captures(text)?.get(1).map(|m| m.as_str())
}

fn info_version(text: &str) -> Option<&str> {
    let text = text.trim();
    if DIRECT.as_ref()?.is_match(text) {
        return Some(text);
    }
    host_version(text)
}

// The selected version is used as a label and binding, never as an archive URL.
pub(super) fn version_key(value: &str) -> Option<Vec<u32>> {
    if value.len() > 256 || value.contains(['/', '\\']) || value.chars().any(char::is_control) {
        return None;
    }
    if !DIRECT.as_ref()?.is_match(value) && SDK.as_ref()?.find(value)?.as_str() != value {
        return None;
    }
    value
        .split(['-', '+'])
        .next()?
        .split('.')
        .map(|s| s.parse().ok())
        .collect()
}

pub(super) fn detect(permit: &ScanPermit<'_>, command: impl Fn() -> Command) -> Result<String> {
    let limit = Duration::from_secs(5);
    let first = match permit
        .isolated_output(command().arg("--version"), limit)
        .map_err(Error::from)
        .and_then(|output| {
            #[cfg(target_os = "macos")]
            return Runtime::DotNet.parse(output);
            #[cfg(windows)]
            {
                let output = flyenv_platform::discovery::windows::version_output(output);
                if !output.status.success() {
                    return Err(Error::new("probe", "dotnet --version failed"));
                }
                sdk_version(&String::from_utf8_lossy(&output.stdout))
                    .ok_or_else(|| Error::new("version", "Missing .NET SDK version"))
            }
        }) {
        Ok(version) => return Ok(version),
        Err(error) => error,
    };
    permit.check()?;
    let info = permit
        .isolated_output(
            command().arg("--info").env("DOTNET_CLI_UI_LANGUAGE", "en"),
            limit,
        )
        .map_err(|error| {
            let cause = Error::from(error);
            Error::new(
                cause.code,
                format!("{}\ndotnet --info: {}", first.message, cause.message),
            )
        })?;
    // A runtime without an SDK can return a useful Host block on stderr and exit non-zero.
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&info.stdout),
        String::from_utf8_lossy(&info.stderr)
    );
    info_version(&text).map(str::to_owned).ok_or_else(|| {
        let detail = text.trim().chars().take(256).collect::<String>();
        Error::new(
            if info.status.success() && first.code == "version" {
                "version"
            } else {
                "probe"
            },
            format!(
                "{}\nFailed to parse dotnet --info ({}): {detail}",
                first.message, info.status
            ),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_only_regression_and_sdk_selection() {
        // 885e2c2b^:scripts/dotnet-runtime-version-detection-test.ts
        let runtime = "Host:\r\n  Version:      8.0.28\r\n  Architecture: x64\r\n\
            .NET SDKs installed:\r\n  No SDKs were found.\r\n\
            .NET runtimes installed:\r\n  Microsoft.NETCore.App 8.0.28";
        assert_eq!(info_version("8.0.409\n"), Some("8.0.409"));
        assert_eq!(host_version(runtime), Some("8.0.28"));
        assert_eq!(info_version(runtime), Some("8.0.28"));
        assert_eq!(
            info_version("Usage: dotnet [host-options] [path-to-application]"),
            None
        );
        assert_eq!(info_version(".NET SDKs installed:\n  9.0.303 [sdk]"), None);
        assert_eq!(
            info_version("Host:\n  RID: osx-arm64\n Version: 9.1.3"),
            None
        );
        assert_eq!(
            info_version("  HOST:\n\n version: 10.0.1-preview.7+metadata\n"),
            Some("10.0.1-preview.7+metadata")
        );
        assert_eq!(info_version("9.0.2+build"), Some("9.0.2+build"));
        assert_eq!(
            sdk_version("SDK 10.0.101-preview.1").as_deref(),
            Some("10.0.101")
        );
        assert_eq!(
            version_key("10.0.1-preview.7+metadata"),
            Some(vec![10, 0, 1])
        );
        assert_eq!(version_key("6.7.8.9.10"), Some(vec![6, 7, 8, 9, 10]));
        assert_eq!(version_key("10.0+../../"), None);
        assert_eq!(version_key("9.0.2 [sdk]"), None);
    }
}
