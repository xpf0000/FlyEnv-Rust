use flyenv_core::files::{export_config, import_config};
use std::fs;

#[test]
fn exchange_respects_managed_paths_encoding_and_import_limits() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("application");
    fs::create_dir(&root).unwrap();
    let managed = root.join("fixture.conf");
    fs::write(&managed, "preserve").unwrap();
    assert!(export_config(&managed, &root, "replace").is_err());
    let dest = temp.path().join("custom.conf");
    export_config(&dest, &root, "first").unwrap();
    export_config(&dest, &root, "second").unwrap();
    assert_eq!(import_config(&dest).unwrap(), "second");
    fs::write(&dest, [0xff, 0xfe, 0x60, 0x4f]).unwrap();
    assert_eq!(import_config(&dest).unwrap(), "你");
    let file = fs::File::create(&dest).unwrap();
    file.set_len(5 * 1024 * 1024).unwrap();
    assert_eq!(import_config(&dest).unwrap().len(), 5 * 1024 * 1024);
    file.set_len(5 * 1024 * 1024 + 1).unwrap();
    assert_eq!(import_config(&dest).unwrap_err().code, "size");
    #[cfg(unix)]
    {
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&managed, &alias).unwrap();
        assert!(export_config(&alias, &root, "replace").is_err());
        let parent_alias = temp.path().join("directory-link");
        std::os::unix::fs::symlink(&root, &parent_alias).unwrap();
        assert!(export_config(&parent_alias.join("fixture.conf"), &root, "replace").is_err());
    }
    assert_eq!(fs::read_to_string(managed).unwrap(), "preserve");
}
