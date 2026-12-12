//! Only the matching macOS release asset and its publisher SHA-256 are eligible.
use super::discovery;
use flyenv_core::{
    download::{InstallContext, github_release, managed_zip},
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result, archive::Format};
use reqwest::{Client, Response};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const SOURCE: github_release::Source = github_release::Source {
    app: "r-nacos",
    repository: "nacos-group/r-nacos",
    tag_prefix: "v",
    filename,
};
fn filename(version: &str) -> String {
    format!(
        "rnacos-{}-apple-darwin-v{version}.tar.gz",
        std::env::consts::ARCH
    )
}

#[derive(Default)]
pub(super) struct Publisher(github_release::Pins);
impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = "rnacos";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const BUNDLED_CONFIG: Option<&'static str> = Some(".env");
    const METADATA_SOURCE: &'static str = "GitHub release asset digest";
    type Asset = u64;
    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(root)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        SOURCE.verified_asset(&self.0, client, version).await
    }
    async fn asset(client: &Client, id: u64) -> Result<Response> {
        SOURCE.asset(client, id).await
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_path_buf()
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        let mode = bin.metadata()?.permissions().mode();
        if mode & 0o111 == 0 {
            return Err(Error::new(
                "version",
                "R-Nacos archive contains no executable",
            ));
        }
        let mut command = discovery::probe(&bin, root);
        let output = isolated_output(&mut command, Duration::from_secs(8), || {
            ctx.ensure_active().map_err(std::io::Error::other)
        });
        ctx.ensure_active()?;
        if discovery::parse(output?)? != version {
            return Err(Error::new(
                "version",
                "The archive reports another R-Nacos version",
            ));
        }
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(
                entry.file_name().to_str(),
                Some(Self::BIN | managed_zip::RECEIPT | ".env")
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
    use std::os::unix::fs::symlink;

    use github_release::{CACHE, cached_versions};
    use managed_zip::Publisher as _;
    use serde_json::json;
    use std::{sync::Mutex, time::SystemTime};
    fn entry(version: &str) -> serde_json::Value {
        json!({"version":version,"url":Publisher::url(version)})
    }
    #[test]
    fn only_accept_matching_macos_rows_in_numeric_order() {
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
            original.replace(std::env::consts::ARCH, "other"),
            original.replace(".tar.gz", ".zip"),
        ] {
            assert!(catalog(vec![json!({"version":"0.8.9","url":url})]).is_err());
        }
    }
    #[test]
    fn release_requires_one_exact_asset_with_publisher_sha256() {
        let hash = "b1".repeat(32);
        let asset = || json!({"id":23,"name":filename("0.8.9"),"browser_download_url":Publisher::url("0.8.9"),"digest":format!("sha256:{hash}")});
        let resolve = |tag: &str, assets: Vec<serde_json::Value>| {
            SOURCE.resolve(
                "0.8.9",
                json!({"tag_name":tag,"assets":assets})
                    .to_string()
                    .as_bytes(),
            )
        };
        assert_eq!(
            resolve("v0.8.9", vec![asset()]).unwrap(),
            (23, hash.clone())
        );
        assert!(resolve("v0.8.9", vec![asset(), asset()]).is_err());
        assert!(resolve("v0.8.8", vec![asset()]).is_err());
        for (key, value) in [
            ("id", json!(0)),
            ("name", json!(filename("0.7.10"))),
            ("browser_download_url", json!(Publisher::url("0.7.10"))),
            ("digest", json!(null)),
            ("digest", json!("sha256:bad")),
        ] {
            let mut incorrect = asset();
            incorrect[key] = value;
            assert!(resolve("v0.8.9", vec![incorrect]).is_err());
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
        symlink("elsewhere", &cache).unwrap();
        assert!(cached_versions(&root).is_none());
    }

    #[test]
    fn edited_bundled_env_survives_refresh_and_blocks_removal_before_stop() {
        use flyenv_platform::version_cache::Fingerprint;
        use flyenv_shared::managed::ManagedDirectory;
        use std::os::unix::fs::MetadataExt;

        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "rnacos").unwrap();
        let cache = owner.create_subdirectory(Path::new("cache")).unwrap();
        fs::write(cache.join(CACHE), br#"["0.8.9"]"#).unwrap();
        let dir = owner
            .create_subdirectory(Path::new("packages/rnacos-0.8.9"))
            .unwrap();
        let bin = dir.join("rnacos");
        let config = dir.join(".env");
        fs::write(&bin, b"fixture").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(&config, b"sample").unwrap();
        let metadata = dir.metadata().unwrap();
        let receipt = serde_json::json!({
            "url":Publisher::url("0.8.9"),"sha256":"12".repeat(32),
            "directory":(metadata.dev(),metadata.ino()),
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
