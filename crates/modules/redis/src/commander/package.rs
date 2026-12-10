//! Local npm install using the selected Node, a private npm configuration and a staged tree.
use flyenv_core::files::checked_private_file;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub(super) const ENTRY: &str = "node_modules/redis-commander/bin/redis-commander.js";
const PACKAGE: &str = "node_modules/redis-commander/package.json";

pub(super) fn store(path: &Path, bytes: &[u8]) -> Result<()> {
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

pub(super) fn entry(root: &Path) -> Result<Option<PathBuf>> {
    let path = root.join(ENTRY);
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(None);
    }
    let path = checked_private_file(&path, root)?;
    let metadata = root.join(PACKAGE);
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
    if pkg["name"] != "redis-commander" || pkg["version"].as_str().is_none_or(str::is_empty) {
        return Ok(None);
    }
    Ok(Some(path))
}

fn manifest(root: &Path) -> Result<Value> {
    let file = root.join("package.json");
    let mut value: Value = if file.try_exists()? || file.is_symlink() {
        let safe = checked_private_file(&file, root)?;
        if safe.metadata()?.len() > 1024 * 1024 {
            return Err(Error::new(
                "commanderPackage",
                "Private manifest is too large",
            ));
        }
        serde_json::from_slice(&fs::read(safe)?)
            .map_err(|_| Error::new("commanderPackage", "Private package manifest is unreadable"))?
    } else {
        json!({})
    };
    let obj = value
        .as_object_mut()
        .ok_or_else(|| Error::new("commanderPackage", "Invalid private manifest"))?;
    obj.entry("name").or_insert(json!("flyenv-redis-commander"));
    obj.insert("private".into(), true.into());
    let deps = obj
        .entry("dependencies")
        .or_insert(json!({}))
        .as_object_mut()
        .ok_or_else(|| Error::new("commanderPackage", "Invalid private dependency list"))?;
    deps.insert("redis-commander".into(), "latest".into());
    Ok(value)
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

pub(super) fn install(
    owner: &ManagedDirectory,
    node: &Path,
    check: impl Fn() -> io::Result<()>,
) -> Result<PathBuf> {
    let root = &owner.path;
    let mut cmd = npm(node)?;
    let stage = tempfile::Builder::new()
        .prefix("install-")
        .tempdir_in(root)?;
    let manifest = serde_json::to_vec_pretty(&manifest(root)?)
        .map_err(|_| Error::new("commanderPackage", "Invalid manifest"))?;
    fs::write(stage.path().join("package.json"), &manifest)?;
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
            "--ignore-scripts",
            "--no-audit",
            "--no-fund",
            "--no-package-lock",
            "--loglevel",
            "error",
            "--prefix",
        ])
        .arg(stage.path());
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
    let output =
        flyenv_platform::command::isolated_output(&mut cmd, Duration::from_secs(180), &check)?;
    if !output.status.success() {
        return Err(Error::new(
            "commanderInstall",
            "Private npm install failed; check network and selected Node.js",
        ));
    }
    check()?;
    entry(stage.path())?.ok_or_else(|| {
        Error::new(
            "commanderPackage",
            "Private install did not produce Redis Commander",
        )
    })?;
    publish(root, stage, &manifest)?;
    Ok(root.join(ENTRY))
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
    #[test]
    fn corrupt_metadata_can_be_reinstalled_and_foreign_links_cannot_be_promoted() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::create_dir_all(root.join(ENTRY).parent().unwrap()).unwrap();
        fs::write(root.join(ENTRY), "// entry").unwrap();
        assert!(entry(&root).unwrap().is_none());
        fs::write(root.join(PACKAGE), "broken").unwrap();
        assert!(entry(&root).unwrap().is_none());
        fs::remove_file(root.join(PACKAGE)).unwrap();
        let external = tempfile::NamedTempFile::new().unwrap();
        std::os::unix::fs::symlink(external.path(), root.join(PACKAGE)).unwrap();
        assert!(entry(&root).is_err());
        fs::write(
            root.join("package.json"),
            br#"{"name":"project","dependencies":{"another":"1.2.3"}}"#,
        )
        .unwrap();
        let updated = manifest(&root).unwrap();
        assert_eq!(updated["dependencies"]["another"], "1.2.3");
        assert_eq!(updated["dependencies"]["redis-commander"], "latest");
        assert_eq!(updated["private"], true);
    }
}
