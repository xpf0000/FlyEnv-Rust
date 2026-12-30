// The Java feed identifies the vendor independently of the JDK version.
// Preserve the supplied release URL, including the upstream build suffix.
use flyenv_shared::{Error, Result};
use std::path::{Path, PathBuf};

const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "aarch64"
} else {
    "x64"
};

fn number(v: &str) -> bool {
    !v.is_empty() && v.len() <= 8 && v.bytes().all(|b| b.is_ascii_digit())
}

fn major(version: &str) -> &str {
    version.split('.').next().unwrap_or_default()
}

pub(super) fn temurin(version: &str, url: &str) -> bool {
    let major = major(version);
    let prefix = format!(
        "https://github.com/adoptium/temurin{major}-binaries/releases/download/jdk-{version}"
    );
    let Some(rest) = url
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_prefix("%2B").or_else(|| s.strip_prefix('+')))
    else {
        return false;
    };
    let Some((build, asset)) = rest.split_once('/') else {
        return false;
    };
    number(build)
        && asset == format!("OpenJDK{major}U-jdk_{ARCH}_mac_hotspot_{version}_{build}.tar.gz")
}

pub(super) fn zulu<'a>(version: &str, url: &'a str) -> Option<&'a str> {
    let name = url
        .strip_prefix("https://cdn.azul.com/zulu/bin/")?
        .strip_suffix(".tar.gz")?;
    let build = name
        .strip_prefix(&format!("zulu{}.", major(version)))?
        .strip_suffix(&format!("-ca-jdk{version}-macosx_{ARCH}"))?;
    let (release, update) = build.split_once('.')?;
    (number(release) && number(update)).then_some(name)
}

pub(super) fn bundle(version: &str) -> String {
    format!("zulu-{}.jdk", major(version))
}

fn alias_source(dir: &Path, home: &Path, alias: &Path, link: &Path) -> Result<Option<PathBuf>> {
    let invalid = || Error::new("archivePath", "Unexpected JDK alias");
    if alias.parent() == Some(dir)
        && let Some(name) = alias.file_name()
        && let Ok(relative_home) = home.strip_prefix(dir)
        && link.as_os_str() == relative_home.join(name).as_os_str()
    {
        // These top-level shortcuts are outside the JDK bundle we publish.
        return Ok(None);
    }
    let legal = home.join("legal");
    let Some(name) = alias.file_name() else {
        return Err(invalid());
    };
    if alias.parent().and_then(Path::parent) == Some(&legal)
        && link.as_os_str() == Path::new("../java.base").join(name).as_os_str()
        && matches!(
            name.to_str(),
            Some("LICENSE" | "ADDITIONAL_LICENSE_INFO" | "ASSEMBLY_EXCEPTION" | "cldr.md")
        )
    {
        return Ok(Some(legal.join("java.base").join(name)));
    }
    Err(invalid())
}

pub(super) fn unpack(
    archive: &Path,
    staging: &tempfile::TempDir,
    limit: u64,
    version: &str,
    dir: &str,
    check: impl FnMut() -> Result<()>,
) -> Result<tempfile::TempDir> {
    let dir = Path::new(dir);
    let root = dir.join(bundle(version));
    let home = root.join("Contents/Home");
    let tree = flyenv_shared::archive::unpack_targz_with_file_copies(
        archive,
        staging,
        limit,
        check,
        |alias, link| alias_source(dir, &home, alias, link),
    )?;
    // Expose this exact bundle to the common single-root validator.
    let selected = tempfile::tempdir_in(staging.path())?;
    std::fs::rename(
        tree.path().join(root),
        selected.path().join(bundle(version)),
    )?;
    Ok(selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_only_matching_internal_licenses() {
        let dir = Path::new("zulu");
        let home = dir.join("zulu-21.jdk/Contents/Home");
        let link = home.join("legal/java.rmi/LICENSE");
        let resolve = |name: &Path, value: &str| alias_source(dir, &home, name, Path::new(value));
        assert_eq!(
            resolve(&link, "../java.base/LICENSE").unwrap(),
            Some(home.join("legal/java.base/LICENSE"))
        );
        assert!(
            resolve(&dir.join("bin"), "zulu-21.jdk/Contents/Home/bin")
                .unwrap()
                .is_none()
        );
        for wrong in [
            "../java.base/lib",
            "../java.base/../LICENSE",
            "../../java.base/LICENSE",
            "/etc/passwd",
        ] {
            assert!(resolve(&link, wrong).is_err());
        }
        assert!(resolve(&home.join("bin/java"), "../java.base/LICENSE").is_err());
    }
}
