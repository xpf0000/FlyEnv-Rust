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
    app: "qdrant",
    repository: "qdrant/qdrant",
    tag_prefix: "v",
    filename,
};
fn filename(_version: &str) -> String {
    format!("qdrant-{}-apple-darwin.tar.gz", std::env::consts::ARCH)
}

#[derive(Default)]
pub(super) struct Publisher(github_release::Pins);
impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = "qdrant";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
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
                "Qdrant archive contains no executable",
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
                "The archive reports another Qdrant version",
            ));
        }
        Ok(())
    }
    fn prepare(ctx: &InstallContext, bin: &Path, cache: &Path) -> Result<Option<String>> {
        let dashboard = super::static_dir(bin)?;
        // A pre-existing tree was not created by this repair. Never claim it.
        if dashboard.is_symlink() || dashboard.try_exists()? {
            return Err(protected(&dashboard));
        }
        super::web_ui::repair(bin, cache, Some(ctx))?;
        ctx.ensure_active()?;
        if !dashboard.try_exists()? {
            return Ok(None);
        }
        static_identity(&dashboard).map(Some)
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            match entry.file_name().to_str() {
                Some(Self::BIN | managed_zip::RECEIPT) if ty.is_file() => {}
                Some("static") if ty.is_dir() => {}
                _ => return Err(protected(&entry.path())),
            }
        }
        Ok(())
    }
    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        let dir = root.join("static");
        match expected {
            None if !dir.is_symlink() && !dir.try_exists()? => Ok(()),
            Some(id) if dir.try_exists()? && static_identity(&dir)? == id => Ok(()),
            _ => Err(protected(&dir)),
        }
    }
}

fn protected(path: &Path) -> Error {
    Error::new(
        "ownership",
        format!(
            "Qdrant configuration, data or unrecognized files must be preserved. Review the installation in Finder: {}",
            path.display()
        ),
    )
}

// Bind removal to the files extracted in this install's private stage.
// The dashboard can be repaired later, but that must never authorize deletion
// of a replacement tree or any files added after the server has started.
fn static_identity(root: &Path) -> Result<String> {
    use flyenv_platform::version_cache::Fingerprint;
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::MetadataExt;
    let mut tree = std::collections::BTreeMap::new();
    if root.is_symlink() || root.canonicalize()? != root {
        return Err(protected(root));
    }
    checked_private_file(&root.join("index.html"), root)?;
    let mut stack = vec![root.to_owned()];
    while let Some(path) = stack.pop() {
        flyenv_platform::command::check_active()?;
        let meta = path.symlink_metadata()?;
        let file = if meta.is_dir() {
            for entry in fs::read_dir(&path)? {
                if stack.len() + tree.len() >= 10_000 {
                    return Err(protected(root));
                }
                stack.push(entry?.path());
            }
            None
        } else if meta.is_file() && meta.nlink() == 1 {
            Some(Fingerprint::read(&path)?)
        } else {
            return Err(protected(&path));
        };
        let name = path
            .strip_prefix(root)
            .ok()
            .and_then(Path::to_str)
            .ok_or_else(|| protected(root))?;
        tree.insert(name.to_string(), (meta.dev(), meta.ino(), file));
    }
    let bytes = serde_json::to_vec(&tree).map_err(|e| Error::new("ownership", e))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_platform::version_cache::Fingerprint;
    use flyenv_shared::managed::ManagedDirectory;
    use managed_zip::Publisher as _;
    use serde_json::json;
    use std::{
        os::unix::fs::{MetadataExt, symlink},
        sync::Mutex,
    };

    #[test]
    fn exact_macos_tarball_and_tag_are_required() {
        let name = format!("qdrant-{}-apple-darwin.tar.gz", std::env::consts::ARCH);
        let url = format!("https://github.com/qdrant/qdrant/releases/download/v1.18.3/{name}");
        let list = |url: &str| {
            SOURCE.versions(
                json!({"code":200,"data":[{"version":"1.18.3","url":url}]})
                    .to_string()
                    .as_bytes(),
            )
        };
        assert_eq!(list(&url).unwrap(), ["1.18.3"]);
        for wrong in [
            url.replace("qdrant/qdrant", "other/qdrant"),
            url.replace("1.18.3", "1.18.2"),
            url.replace("tar.gz", "zip"),
            url.replace(std::env::consts::ARCH, "other"),
        ] {
            assert!(list(&wrong).is_err());
        }
        let hash = "ab".repeat(32);
        let resolve =
            |tag: &str| {
                SOURCE.resolve("1.18.3",json!({"tag_name":tag,"assets":[{
            "name":name,"id":12,"browser_download_url":url,"digest":format!("sha256:{hash}")
        }]}).to_string().as_bytes())
            };
        assert_eq!(resolve("v1.18.3").unwrap(), (12, hash.clone()));
        assert!(resolve("v1.18.2").is_err());
    }

    fn managed(
        root: &Path,
    ) -> (
        ManagedDirectory,
        PathBuf,
        managed_zip::Packages<Publisher>,
        String,
    ) {
        let owner = ManagedDirectory::open(root, "qdrant").unwrap();
        let cache = owner.create_subdirectory(Path::new("cache")).unwrap();
        fs::write(cache.join(github_release::CACHE), br#"["1.18.3"]"#).unwrap();
        let dir = owner
            .create_subdirectory(Path::new("packages/qdrant-1.18.3"))
            .unwrap();
        let bin = dir.join("qdrant");
        fs::write(&bin, "fixture").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let web = dir.join("static");
        fs::create_dir(&web).unwrap();
        fs::write(web.join("index.html"), b"dashboard").unwrap();
        let metadata = dir.metadata().unwrap();
        let receipt = json!({
            "url":Publisher::url("1.18.3"),"sha256":"ab".repeat(32),
            "directory":(metadata.dev(),metadata.ino()),
            "executable":Fingerprint::read(&bin).unwrap(),
            "resources":static_identity(&web).unwrap(),
        });
        fs::write(dir.join(managed_zip::RECEIPT), receipt.to_string()).unwrap();
        let packages = managed_zip::Packages::<Publisher>::default();
        let token = packages
            .catalog(&owner)
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap();
        (owner, dir, packages, token)
    }

    #[test]
    fn configuration_data_snapshots_and_unknown_files_block_stop_and_delete() {
        let temp = tempfile::tempdir().unwrap();
        let (owner, dir, packages, token) = managed(temp.path());
        let lock = Mutex::new(());
        for name in [
            "config",
            "storage",
            "snapshots",
            "user-files",
            "static/other",
        ] {
            let path = dir.join(name);
            fs::create_dir(&path).unwrap();
            fs::write(path.join("private"), b"keep").unwrap();
            let error = packages
                .remove(&owner, &lock, "1.18.3", Some(&token), |_, _| {
                    panic!("unexpected stop")
                })
                .unwrap_err();
            assert_eq!(error.code, "ownership");
            assert_eq!(fs::read(path.join("private")).unwrap(), b"keep");
            fs::rename(path, temp.path().join(name.replace('/', "-"))).unwrap();
        }
        assert!(dir.join("qdrant").is_file());
        assert_eq!(
            packages
                .remove(&owner, &lock, "1.18.3", Some(&token), |_, verify| verify())
                .unwrap(),
            None
        );
        assert!(!dir.exists());
    }

    #[test]
    fn dashboard_replacement_and_late_additions_preserve_the_installation() {
        let temp = tempfile::tempdir().unwrap();
        let (owner, dir, packages, token) = managed(temp.path());
        let lock = Mutex::new(());
        let late = dir.join("private");
        let result = packages.remove(&owner, &lock, "1.18.3", Some(&token), |_, verify| {
            verify()?;
            fs::write(&late, b"do not delete")?;
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&late).unwrap(), b"do not delete");
        fs::remove_file(&late).unwrap();
        let static_dir = dir.join("static");
        assert!(Publisher::check_resources(&dir, None).is_err());
        let html = static_dir.join("index.html");
        let previous = temp.path().join("old");
        fs::rename(&html, &previous).unwrap();
        fs::copy(&previous, &html).unwrap();
        let next = packages
            .catalog(&owner)
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap();
        for identity in [token, next] {
            assert!(
                packages
                    .remove(&owner, &lock, "1.18.3", Some(&identity), |_, _| panic!(
                        "unexpected stop"
                    ))
                    .is_err()
            );
        }
        assert_eq!(fs::read(html).unwrap(), b"dashboard");
        symlink(&previous, static_dir.join("asset")).unwrap();
        assert!(static_identity(&static_dir).is_err());
    }

    #[test]
    #[ignore = "Requires the official v0.2.13 dashboard archive in FLYENV_QDRANT_WEB_UI"]
    fn genuine_dashboard_tree_identity_survives_publication_and_quarantine() {
        let zip = PathBuf::from(std::env::var_os("FLYENV_QDRANT_WEB_UI").unwrap());
        let stage = tempfile::tempdir().unwrap();
        let tree = flyenv_shared::archive::unpack(&zip, &stage, Format::Zip).unwrap();
        let install = stage.path().canonicalize().unwrap().join("stage");
        fs::create_dir(&install).unwrap();
        fs::rename(tree.path().join("dist"), install.join("static")).unwrap();
        let fingerprint = static_identity(&install.join("static")).unwrap();
        let dest = install.with_file_name("qdrant-1.18.3");
        fs::rename(&install, &dest).unwrap();
        Publisher::check_resources(&dest, Some(&fingerprint)).unwrap();
        let trash = dest.with_file_name("quarantine");
        fs::rename(&dest, &trash).unwrap();
        Publisher::check_resources(&trash, Some(&fingerprint)).unwrap();
    }
}
