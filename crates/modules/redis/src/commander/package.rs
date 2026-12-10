//! Redis Commander package policy, using the common private npm installer.
pub(super) use flyenv_core::node_package::store;
use flyenv_core::{files::checked_private_file, node_package::Package};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};
pub(super) const ENTRY: &str = "node_modules/redis-commander/bin/redis-commander.js";
const SPEC: Package = Package {
    name: "redis-commander",
    version: None,
    entry: ENTRY,
    lifecycle_scripts: false,
    timeout: Duration::from_secs(180),
    install_error: "commanderInstall",
};
pub(super) fn entry(root: &Path) -> Result<Option<PathBuf>> {
    SPEC.entry(root)
}
pub(super) fn install(
    owner: &ManagedDirectory,
    node: &Path,
    check: impl Fn() -> io::Result<()>,
) -> Result<PathBuf> {
    let manifest = serde_json::to_vec_pretty(&manifest(&owner.path)?)
        .map_err(|_| Error::new("commanderPackage", "Invalid manifest"))?;
    SPEC.install(&manifest, owner, node, check)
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

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    const PACKAGE: &str = "node_modules/redis-commander/package.json";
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
