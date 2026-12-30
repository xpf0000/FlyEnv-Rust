//! Identity shared by Java projects and consumers that launch a JDK.
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    process::{Command, Output},
};

pub fn jdk_home(bin: &Path) -> Option<&Path> {
    let parent = bin.parent()?;
    parent.ends_with("bin").then(|| parent.parent()).flatten()
}

pub fn major(value: &str) -> Option<u32> {
    release_order(value)?.0.first().copied()
}

pub fn release_order(value: &str) -> Option<(Vec<u32>, bool, u32)> {
    if value.is_empty()
        || value.len() > 80
        || !value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'+' | b'-'))
    {
        return None;
    }
    let (release, build) = value.split_once('+').unwrap_or((value, ""));
    let (numeric, pre) = release.split_once('-').unwrap_or((release, ""));
    let numeric = numeric.strip_prefix("1.").unwrap_or(numeric);
    let parts = numeric
        .split(['.', '_'])
        .map(str::parse)
        .collect::<std::result::Result<Vec<u32>, _>>()
        .ok()?;
    let build = build.split('-').next()?.parse().unwrap_or_default();
    Some((parts, pre.is_empty(), build))
}

pub fn probe(bin: &Path, home: &Path) -> Command {
    #[cfg(windows)]
    let mut command = crate::discovery::windows::probe(bin);
    #[cfg(not(windows))]
    let mut command = Command::new(bin);
    command
        .arg("-version")
        .env("JAVA_HOME", home)
        .env_remove("JAVA_TOOL_OPTIONS")
        .env_remove("JDK_JAVA_OPTIONS")
        .env_remove("_JAVA_OPTIONS");
    command
}

pub fn version(output: Output) -> Result<String> {
    let parse = |text: &[u8]| {
        String::from_utf8_lossy(text).lines().find_map(|line| {
            let (vendor, quoted) = line.split_once(" version \"")?;
            if !vendor.eq_ignore_ascii_case("openjdk") && !vendor.eq_ignore_ascii_case("java") {
                return None;
            }
            let (release, _) = quoted.split_once('"')?;
            release_order(release).map(|_| release.to_owned())
        })
    };
    if output.status.success()
        && let Some(version) = parse(&output.stderr).or_else(|| parse(&output.stdout))
    {
        return Ok(version);
    }
    Err(Error::new(
        "java",
        "Expected the version of a usable Java installation",
    ))
}

/// Java/index.ts reports 1.8.0 for a Java 8 update. Accept that historical
/// spelling only for the same installation and a numeric update component.
pub fn same_original_version(stored: &str, current: &str) -> bool {
    stored == current
        || stored == "1.8.0"
            && current
                .strip_prefix("1.8.0_")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}
