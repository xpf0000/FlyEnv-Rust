//! Transactional local npm installations owned by a native companion.
use crate::files::checked_private_file;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde_json::Value;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

pub struct NodeBinding {
    pub bin: PathBuf,
    pub confirm: Box<dyn Fn() -> Result<()> + Send + Sync>,
}
pub type NodeSelection = Arc<dyn Fn() -> Result<NodeBinding> + Send + Sync>;

/// Both the metadata name and the exact binary entry belong to the feature's trusted spec.
pub struct Package {
    pub name: &'static str,
    pub entry: &'static str,
    pub version: Option<&'static str>,
    pub lifecycle_scripts: bool,
    pub timeout: Duration,
    pub install_error: &'static str,
}

pub fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing parent"))?;
    if path.try_exists()? || path.is_symlink() {
        checked_private_file(path, parent)?;
    }
    let mut stage = tempfile::NamedTempFile::new_in(parent)?;
    stage.write_all(bytes)?;
    stage.as_file().sync_all()?;
    stage.persist(path).map_err(|err| err.error)?;
    Ok(())
}

impl Package {
    pub fn entry(&self, root: &Path) -> Result<Option<PathBuf>> {
        let path = root.join(self.entry);
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(None);
        }
        let path = checked_private_file(&path, root)?;
        let metadata = root
            .join("node_modules")
            .join(self.name)
            .join("package.json");
        if !metadata.try_exists()? && !metadata.is_symlink() {
            return Ok(None);
        }
        let metadata = checked_private_file(&metadata, root)?;
        if metadata.metadata()?.len() > 1024 * 1024 {
            return Ok(None);
        }
        let bytes = fs::read(metadata)?;
        let Ok(pkg) = serde_json::from_slice::<Value>(&bytes) else {
            return Ok(None);
        };
        if pkg["name"] != self.name || pkg["version"].as_str().is_none_or(str::is_empty) {
            return Ok(None);
        }
        if self.version.is_some_and(|v| pkg["version"] != v) {
            return Ok(None);
        }
        Ok(Some(path))
    }
}
fn npm(node: &Path) -> Result<Command> {
    let bin = node
        .parent()
        .ok_or_else(|| Error::new("nodeSelection", "Missing Node.js directory"))?;
    for candidate in [
        bin.join("node_modules/npm/bin/npm-cli.js"),
        bin.parent()
            .unwrap_or(bin)
            .join("lib/node_modules/npm/bin/npm-cli.js"),
    ] {
        if candidate.is_file() {
            let mut cmd = Command::new(node);
            cmd.arg(candidate);
            return Ok(cmd);
        }
    }
    #[cfg(unix)]
    if bin.join("npm").is_file() {
        return Ok(Command::new(bin.join("npm")));
    }
    Err(Error::new(
        "npmMissing",
        "No npm found beside the selected Node.js installation",
    ))
}

impl Package {
    pub fn install(
        &self,
        manifest: &[u8],
        owner: &ManagedDirectory,
        node: &Path,
        check: impl Fn() -> io::Result<()>,
    ) -> Result<PathBuf> {
        let root = &owner.path;
        let mut cmd = npm(node)?;
        let stage = tempfile::Builder::new()
            .prefix("install-")
            .tempdir_in(root)?;
        if self.lifecycle_scripts {
            // npm may build the upstream dependencies. Do not execute local root scripts as an
            // incidental effect of refreshing a companion package.
            let mut staged: Value =
                serde_json::from_slice(manifest).map_err(|e| Error::new("packageManifest", e))?;
            let object = staged
                .as_object_mut()
                .ok_or_else(|| Error::new("packageManifest", "Invalid package manifest"))?;
            object.remove("scripts");
            fs::write(
                stage.path().join("package.json"),
                serde_json::to_vec(&staged).map_err(|e| Error::new("packageManifest", e))?,
            )?;
        } else {
            fs::write(stage.path().join("package.json"), manifest)?;
        }
        let home = owner.create_subdirectory(Path::new("npm-home"))?;
        let cache = owner.create_subdirectory(Path::new("npm-cache"))?;
        let tmp = owner.create_subdirectory(Path::new("tmp"))?;
        let prefix = owner.create_subdirectory(Path::new("npm-prefix"))?;
        for name in ["user.npmrc", "global.npmrc"] {
            store(&home.join(name), b"")?;
        }
        let bin = node
            .parent()
            .ok_or_else(|| Error::new("nodeSelection", "Missing Node directory"))?;
        let path = std::env::join_paths([bin, Path::new("/usr/bin"), Path::new("/bin")])
            .map_err(|_| Error::new("nodeSelection", "Invalid Node directory"))?;
        cmd.env_clear()
            .env("PATH", path)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("TMPDIR", tmp)
            .env("npm_config_cache", cache)
            .env("npm_config_prefix", prefix)
            .env("npm_config_userconfig", home.join("user.npmrc"))
            .env("npm_config_globalconfig", home.join("global.npmrc"))
            .env("npm_config_update_notifier", "false")
            .env("npm_config_fetch_retries", "1")
            .env("npm_config_fetch_timeout", "30000")
            .env("npm_config_prefer_offline", "true")
            .current_dir(stage.path())
            .args([
                "install",
                "--no-audit",
                "--no-fund",
                "--no-package-lock",
                "--loglevel",
                "error",
                "--prefix",
            ])
            .arg(stage.path());
        if !self.lifecycle_scripts {
            cmd.arg("--ignore-scripts");
        }
        for key in [
            "HTTPS_PROXY",
            "https_proxy",
            "HTTP_PROXY",
            "http_proxy",
            "NO_PROXY",
            "no_proxy",
            "SSL_CERT_FILE",
            "NODE_EXTRA_CA_CERTS",
        ] {
            if let Some(value) = std::env::var_os(key) {
                cmd.env(key, value);
            }
        }
        let output = flyenv_platform::command::isolated_output(&mut cmd, self.timeout, &check)?;
        if !output.status.success() {
            return Err(Error::new(
                self.install_error,
                "Private npm install failed; check network and selected Node.js",
            ));
        }
        check()?;
        self.entry(stage.path())?.ok_or_else(|| {
            Error::new(
                "commanderPackage",
                "Private install did not produce the requested package",
            )
        })?;
        publish(root, stage, manifest)?;
        Ok(root.join(self.entry))
    }
}
fn publish(root: &Path, stage: tempfile::TempDir, manifest: &[u8]) -> Result<()> {
    let target = root.join("node_modules");
    let previous = stage.path().join("previous");
    if target.is_symlink() {
        return Err(Error::new(
            "ownership",
            "Unexpected private node_modules link",
        ));
    }
    let replaced = target.try_exists()?;
    if replaced {
        fs::rename(&target, &previous)?;
    }
    let incoming = stage.path().join("node_modules");
    if let Err(error) = fs::rename(&incoming, &target) {
        if replaced && fs::rename(&previous, &target).is_err() {
            return Err(Error::new(
                "commanderRecovery",
                format!("Old dependencies retained in {}", stage.keep().display()),
            ));
        }
        return Err(error.into());
    }
    if let Err(error) = store(&root.join("package.json"), manifest) {
        if fs::rename(&target, &incoming).is_err()
            || (replaced && fs::rename(&previous, &target).is_err())
        {
            return Err(Error::new(
                "commanderRecovery",
                format!("Staged dependencies retained in {}", stage.keep().display()),
            ));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn failed_manifest_publication_restores_old_tree_and_preserves_foreign_file() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let modules = root.join("node_modules");
        fs::create_dir(&modules).unwrap();
        fs::write(modules.join("prior"), "keep").unwrap();
        let foreign = tempfile::NamedTempFile::new().unwrap();
        fs::write(foreign.path(), b"original manifest").unwrap();
        std::os::unix::fs::symlink(foreign.path(), root.join("package.json")).unwrap();
        let stage = tempfile::tempdir_in(&root).unwrap();
        fs::create_dir(stage.path().join("node_modules")).unwrap();
        fs::write(stage.path().join("node_modules/new"), "new").unwrap();
        assert!(publish(&root, stage, b"new manifest").is_err());
        assert_eq!(fs::read(modules.join("prior")).unwrap(), b"keep");
        assert!(!modules.join("new").exists());
        assert_eq!(fs::read(foreign.path()).unwrap(), b"original manifest");
    }
}
