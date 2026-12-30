//! Elasticsearch's Unix distributions include the launcher and their own JDK.
use super::discovery::Install;
use flyenv_core::download::{InstallContext, github_release, managed_zip::Publisher};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_targz_with_file_copies},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Release;

const JDK: &str = if cfg!(target_os = "macos") {
    "jdk.app/Contents/Home"
} else {
    "jdk"
};
const SYSTEM: &str = if cfg!(target_os = "macos") {
    "darwin"
} else {
    "linux"
};
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "aarch64"
} else {
    "x86_64"
};

fn legal_file(home: &Path, alias: &Path, link: &Path) -> Result<PathBuf> {
    let legal = home.join("legal");
    if let Some(name) = alias.file_name()
        && alias.parent().and_then(Path::parent) == Some(&legal)
        && alias.parent() != Some(legal.join("java.base").as_path())
        && matches!(
            name.to_str(),
            Some("ADDITIONAL_LICENSE_INFO" | "ASSEMBLY_EXCEPTION" | "LICENSE" | "cldr.md")
        )
        && link.as_os_str() == Path::new("../java.base").join(name).as_os_str()
    {
        return Ok(legal.join("java.base").join(name));
    }
    Err(Error::new(
        "archivePath",
        "Unexpected Elasticsearch JDK alias",
    ))
}

impl Publisher for Release {
    const BIN: &'static str = "elasticsearch";
    const EXECUTABLE: &'static str = "bin/elasticsearch";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const CACHED_ARCHIVE_PROGRESS: bool = true;

    fn url(version: &str) -> String {
        format!(
            "https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-{version}-{SYSTEM}-{ARCH}.tar.gz"
        )
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(root, Self::BIN, Self::url)
    }

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new(Self::BIN).join(format!("v{version}")),
            format!("static-elasticsearch-{version}.tar.gz"),
        ))
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        version: &str,
    ) -> Result<tempfile::TempDir> {
        let home = Path::new(&Self::dirname(version)).join(JDK);
        // The macOS JDK signature seals the *relative links* as well as their
        // contents. Keep the extractor link-free until every write is complete.
        let mut aliases = Vec::new();
        let tree = unpack_targz_with_file_copies(
            archive,
            staging,
            2 * 1024 * 1024 * 1024,
            || ctx.ensure_active(),
            |alias, link| {
                aliases.push((alias.to_owned(), legal_file(&home, alias, link)?));
                Ok(None)
            },
        )?;
        for (alias, source) in aliases {
            ctx.ensure_active()?;
            let alias = tree.path().join(alias);
            let source =
                flyenv_core::files::checked_private_file(&tree.path().join(source), tree.path())?;
            let parent = alias
                .parent()
                .ok_or_else(|| Error::new("archivePath", alias.display()))?;
            if parent.canonicalize()? != parent || !parent.is_dir() {
                return Err(Error::new("archivePath", parent.display()));
            }
            let name = source
                .file_name()
                .ok_or_else(|| Error::new("archivePath", source.display()))?;
            std::os::unix::fs::symlink(Path::new("../java.base").join(name), &alias)?;
            if alias.canonicalize()? != source {
                return Err(Error::new("archivePath", alias.display()));
            }
        }
        Ok(tree)
    }

    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(Self::dirname(version))
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let install = Install::identify(&root.join(Self::EXECUTABLE))?;
        if install.version != version {
            return Err(Error::new(
                "version",
                "Unexpected Elasticsearch engine JAR version",
            ));
        }
        install.verify()
    }

    fn check_removal(dir: &Path) -> Result<()> {
        // A selected distribution may contain the user's only copy of a local index.
        let data = dir.join("data");
        if data.is_symlink() || (data.try_exists()? && fs::read_dir(data)?.next().is_some()) {
            return Err(Error::new(
                "ownership",
                "Preserve the Elasticsearch data directory before removing this version",
            ));
        }
        Ok(())
    }
}

#[test]
fn jdk_legal_copies_cannot_redirect_the_extractor() {
    let home = Path::new("root/jdk");
    let alias = home.join("legal/java.xml/LICENSE");
    assert_eq!(
        legal_file(home, &alias, Path::new("../java.base/LICENSE")).unwrap(),
        home.join("legal/java.base/LICENSE")
    );
    for bad in [
        "/etc/passwd",
        "../java.base/other",
        "../java.base/../../LICENSE",
    ] {
        assert!(legal_file(home, &alias, Path::new(bad)).is_err());
    }
    assert!(
        legal_file(
            home,
            Path::new("root/bin/LICENSE"),
            Path::new("../java.base/LICENSE")
        )
        .is_err()
    );
}
