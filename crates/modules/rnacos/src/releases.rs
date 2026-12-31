//! Official R-Nacos release archives.
use flyenv_core::download::{github_release, managed_zip};
#[cfg(unix)]
use flyenv_shared::archive::Format;
use flyenv_shared::{Error, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SOURCE: github_release::Source = github_release::Source {
    app: "r-nacos",
    repository: "nacos-group/r-nacos",
    tag_prefix: "v",
    filename,
};
fn filename(version: &str) -> String {
    if cfg!(windows) {
        return format!("rnacos-x86_64-pc-windows-msvc-v{version}.zip");
    }
    let target = if cfg!(target_os = "linux") {
        "unknown-linux-musl"
    } else {
        "apple-darwin"
    };
    format!(
        "rnacos-{}-{target}-v{version}.tar.gz",
        std::env::consts::ARCH
    )
}

#[derive(Default)]
pub(super) struct Publisher;
impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = "rnacos";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "rnacos.exe";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;
    const INSTALLED_ROW_REMOVAL: bool = cfg!(windows);

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new("rnacos").join(version),
            format!("rnacos-{version}.{}", Self::ARCHIVE.1),
        ))
    }
    #[cfg(unix)]
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const BUNDLED_CONFIG: Option<&'static str> = Some(".env");
    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(root)
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_path_buf()
    }

    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(
                entry.file_name().to_str(),
                Some(Self::EXECUTABLE | managed_zip::RECEIPT | ".env")
            ) || !entry.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Preserve the unrecognized file at {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::{PermissionsExt, symlink};

    use github_release::{CACHE, cached_versions};
    use managed_zip::Publisher as _;
    use serde_json::json;
    use std::{
        sync::Mutex,
        time::{Duration, SystemTime},
    };
    fn entry(version: &str) -> serde_json::Value {
        json!({"version":version,"url":Publisher::url(version)})
    }
    #[test]
    fn only_accept_matching_platform_rows_in_numeric_order() {
        let catalog = |data: Vec<serde_json::Value>| {
            SOURCE.versions(json!({"code":200,"data":data}).to_string().as_bytes())
        };
        assert_eq!(
            catalog(
                ["0.7.9", "0.7.10", "0.8.9", "0.7.10"]
                    .into_iter()
                    .map(entry)
                    .collect()
            )
            .unwrap(),
            ["0.8.9", "0.7.10", "0.7.9"]
        );
        assert!(catalog(vec![]).unwrap().is_empty());
        for version in ["../0.8.9", "0.8", "0.8.9-beta.1"] {
            assert!(catalog(vec![entry(version)]).is_err());
        }
        let original = Publisher::url("0.8.9");
        assert!(original.contains("nacos-group/r-nacos/releases/download/v0.8.9/rnacos-"));
        for url in [
            Publisher::url("0.7.10"),
            original.replace("https://", "http://"),
            original.replace("nacos-group", "other"),
            original.replace(
                if cfg!(windows) {
                    "x86_64"
                } else {
                    std::env::consts::ARCH
                },
                "other",
            ),
            original.replace(if cfg!(windows) { ".zip" } else { ".tar.gz" }, ".other"),
        ] {
            assert!(catalog(vec![json!({"version":"0.8.9","url":url})]).is_err());
        }
    }

    #[test]
    fn empty_invalid_linked_or_expired_catalog_is_not_a_hit() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let cache = root.join(CACHE);
        for text in [r#"[]"#, r#"["../0.8.9"]"#, "invalid"] {
            fs::write(&cache, text).unwrap();
            assert!(cached_versions(&root).is_none());
        }
        fs::write(&cache, br#"["0.8.9"]"#).unwrap();
        assert_eq!(cached_versions(&root).unwrap(), ["0.8.9"]);
        let file = fs::File::options().write(true).open(&cache).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(3600))
            .unwrap();
        assert!(cached_versions(&root).is_none());
        file.set_modified(SystemTime::now()).unwrap();
        fs::rename(&cache, root.join("elsewhere")).unwrap();
        #[cfg(unix)]
        symlink("elsewhere", &cache).unwrap();
        #[cfg(windows)]
        fs::hard_link(root.join("elsewhere"), &cache).unwrap();
        assert!(cached_versions(&root).is_none());
    }

    #[test]
    fn edited_bundled_env_survives_refresh_and_blocks_removal_before_stop() {
        use flyenv_platform::version_cache::Fingerprint;
        use flyenv_shared::managed::ManagedDirectory;
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "rnacos").unwrap();
        let cache = owner.create_subdirectory(Path::new("cache")).unwrap();
        fs::write(cache.join(CACHE), br#"["0.8.9"]"#).unwrap();
        let dir = owner
            .create_subdirectory(Path::new("packages/rnacos-0.8.9"))
            .unwrap();
        let bin = dir.join(Publisher::EXECUTABLE);
        let config = dir.join(".env");
        fs::write(&bin, b"fixture").unwrap();
        #[cfg(unix)]
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(&config, b"sample").unwrap();
        #[cfg(unix)]
        let directory = {
            let meta = dir.metadata().unwrap();
            (meta.dev(), meta.ino())
        };
        #[cfg(windows)]
        let directory = flyenv_platform::windows_private::directory_index(&dir).unwrap();
        let receipt = serde_json::json!({
            "url":Publisher::url("0.8.9"),"sha256":"12".repeat(32),
            "directory":directory,
            "executable":Fingerprint::read(&bin).unwrap(),
            "bundled_config":Fingerprint::read(&config).unwrap(),
        });
        fs::write(dir.join(managed_zip::RECEIPT), receipt.to_string()).unwrap();
        let packages = managed_zip::Packages::<Publisher>::default();
        let token = packages
            .catalog(&owner)
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap();
        fs::write(&config, b"my configuration").unwrap();
        assert!(packages.catalog(&owner).unwrap()[0].installed);
        let result = packages.remove(&owner, &Mutex::new(()), "0.8.9", Some(&token), |_, _| {
            panic!("stop called for a changed installation")
        });
        assert_eq!(result.unwrap_err().code, "ownership");
        assert!(bin.exists());
        assert_eq!(fs::read(config).unwrap(), b"my configuration");
    }
}
