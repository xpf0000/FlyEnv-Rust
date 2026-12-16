use super::*;
use managed_zip::Publisher as _;
use std::os::unix::fs::symlink;

#[test]
fn strict_version_target_and_package_limits() {
    assert_eq!(Publisher::MAX_PACKAGE, 32 * 1024 * 1024);
    assert_eq!(Publisher::dirname("0.0.3"), "0.0.3");
    assert_eq!(
        Publisher::BIN,
        if cfg!(target_arch = "aarch64") {
            "ntp-server-darwin-arm64"
        } else {
            "ntp-server-darwin-amd64"
        }
    );
    for bad in [
        "",
        "00.1.2",
        "0.1",
        "1.2.3.4",
        "1.2.3-beta",
        "v1.2.3",
        "+1.2.3",
        "1.2.3/",
        "１.２.３",
    ] {
        assert!(!Publisher::valid(bad));
    }
    assert!(Publisher::valid("1.2.3"));
}

#[test]
fn cached_tags_keep_aliases_and_reject_malformed_paths() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let name = format!("{BIN}-github-tags.json");
    preferences::write(&root, &name, ["v1.2.3", "1.2.2"]).unwrap();
    let rows = catalog(&root).unwrap();
    assert_eq!(rows[0].url, format!("{DOWNLOAD}/v1.2.3/{BIN}.zip"));
    assert_eq!(rows[1].url, format!("{DOWNLOAD}/1.2.2/{BIN}.zip"));
    preferences::write(&root, &name, ["../1.2.2"]).unwrap();
    assert!(cached(&root, &name).is_none());
    preferences::write(&root, &name, ["1.2.3"]).unwrap();
    fs::File::open(root.join(&name))
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();
    assert!(cached(&root, &name).is_none());
}

#[test]
fn exact_regular_executable_at_archive_root_only() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let nested = root.join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join(BIN), b"fixture").unwrap();
    assert!(prepare_binary(&root).is_err());
    let bin = root.join(BIN);
    symlink(nested.join(BIN), &bin).unwrap();
    assert!(prepare_binary(&root).is_err());
    fs::remove_file(&bin).unwrap();
    fs::write(&bin, b"fixture").unwrap();
    prepare_binary(&root).unwrap();
    assert_eq!(bin.metadata().unwrap().permissions().mode() & 0o777, 0o755);
    assert!(Publisher::check_removal(&root).is_err());
}

#[test]
fn bundled_license_and_examples_are_preserved_until_an_unchanged_removal() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("archive");
    fs::create_dir(&root).unwrap();
    assert!(resource_identity(&root).unwrap().is_none());
    for name in RESOURCES {
        fs::write(root.join(name), b"published").unwrap();
    }
    let original = resource_identity(&root).unwrap();
    assert!(Publisher::check_resources(&root, None).is_err());
    Publisher::check_removal(&root).unwrap();
    Publisher::check_resources(&root, original.as_deref()).unwrap();
    let moved = root.with_file_name("quarantine");
    fs::rename(root, &moved).unwrap();
    Publisher::check_resources(&moved, original.as_deref()).unwrap();
    fs::write(moved.join("notes"), b"user").unwrap();
    assert!(Publisher::check_removal(&moved).is_err());
    fs::remove_file(moved.join("notes")).unwrap();
    fs::write(moved.join("server.example.json"), b"user").unwrap();
    assert!(Publisher::check_resources(&moved, original.as_deref()).is_err());
    let replacement = moved.with_file_name("new-license");
    fs::write(&replacement, b"published").unwrap();
    let previous = resource_identity(&moved).unwrap();
    fs::rename(&replacement, moved.join("LICENSE")).unwrap();
    assert!(Publisher::check_resources(&moved, previous.as_deref()).is_err());
    assert_eq!(fs::read(moved.join("LICENSE")).unwrap(), b"published");
}
