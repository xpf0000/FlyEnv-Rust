use super::*;
use flyenv_module_api::module::VersionProvider;
use std::os::unix::fs::symlink;

#[test]
fn only_the_selected_module_and_exact_legacy_paths_are_visible() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let client = FrpModule::<true>::new(&root)?;
    let server = FrpModule::<false>::new(&root)?;
    let old = root.join("app/frpc");
    for v in ["0.3.0", "0.52.1", "0.100.0", "0.100", "stable", "v0.99.0"] {
        let dir = old.join(v);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("frpc"), "existing file")?;
    }
    let bad = old.join("1.2.3");
    fs::create_dir(&bad)?;
    let unrelated = root.join("frpc-other");
    fs::create_dir(&unrelated)?;
    fs::write(unrelated.join("frpc"), "foreign")?;
    symlink(unrelated.join("frpc"), bad.join("frpc"))?;
    let rows = client.scan(std::slice::from_ref(&unrelated))?;
    let found: Vec<_> = rows
        .iter()
        .filter(|r| r.bin.starts_with(&root))
        .map(|r| r.version.as_str())
        .collect();
    assert_eq!(found, ["0.100.0", "0.52.1", "0.3.0"]);
    assert!(rows.iter().all(|r| client.command_path(r).is_none()));
    let bin = old.join("0.3.0/frpc");
    assert_eq!(client.verified_version(&bin)?, "0.3.0");
    assert!(server.verified_version(&bin).is_err());
    assert!(client.verified_version(&bad.join("frpc")).is_err());
    assert!(client.verified_version(&unrelated.join("frpc")).is_err());
    assert!(
        client
            .verified_version(&old.join("0.3.0/../0.3.0/frpc"))
            .is_err()
    );
    assert!(client.install("0.3.0")?.bytes == 0);
    assert!(client.uninstall_confirmed("0.3.0", Some("wrong")).is_err());
    assert_eq!(fs::read_to_string(bin)?, "existing file");
    Ok(())
}

#[test]
fn managed_receipts_reject_replaced_executables_and_preserve_unknown_files() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let client = FrpModule::<true>::new(tmp.path())?;
    let server = FrpModule::<false>::new(tmp.path())?;
    let bin = fixture::<true>(&client.owner, "0.61.0", b"fixture")?;
    let other = fixture::<false>(&server.owner, "0.61.0", b"server")?;
    assert_eq!(client.verified_version(&bin)?, "0.61.0");
    assert!(client.verified_version(&other).is_err());
    fs::write(&bin, "replaced")?;
    assert!(client.verified_version(&bin).is_err());
    assert_eq!(server.verified_version(&other)?, "0.61.0");
    Ok(())
}
