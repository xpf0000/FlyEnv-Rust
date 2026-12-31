use super::*;
use std::os::unix::fs::PermissionsExt;

fn install(base: &Path, name: &str, command: &str) -> Result<Installation> {
    let install_dir = base.canonicalize()?.join(name);
    let bin = install_dir.join(command);
    fs::create_dir_all(
        bin.parent()
            .ok_or_else(|| Error::new("fixture", "Missing parent"))?,
    )?;
    fs::write(&bin, b"#!/bin/sh\nexit 0\n")?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    Ok(Installation {
        bin,
        install_dir,
        source: "fixture".into(),
        version: "3.12".into(),
        in_path: false,
        in_environment: false,
        aliases: vec![],
        paths: Default::default(),
        components: Default::default(),
    })
}

#[test]
fn slots_survive_reopen_and_only_remove_the_current_version() {
    let base = tempfile::tempdir().unwrap();
    let owner = ManagedDirectory::open(base.path(), "command-env").unwrap();
    let first = install(base.path(), "nginx one", "sbin/nginx").unwrap();
    let second = install(base.path(), "nginx two", "sbin/nginx").unwrap();
    let side = install(base.path(), "ruby", "ruby").unwrap();
    fs::create_dir(second.install_dir.join("bin")).unwrap();
    assert!(read(&owner).unwrap().is_empty());
    assert!(!owner.path.join("env").exists());
    change(&owner, "ruby", &side, true, false).unwrap();
    change(&owner, "nginx", &first, true, false).unwrap();
    let path = installation_link(&owner.path.join("env/nginx"));
    let old = read(&owner).unwrap();
    assert_eq!(old[0].paths, [path.clone(), path.join("sbin")]);
    assert_eq!(
        old[1].paths,
        [installation_link(&owner.path.join("env/ruby"))]
    );
    change(&owner, "nginx", &second, true, false).unwrap();
    drop(owner);
    let owner = ManagedDirectory::open(base.path(), "command-env").unwrap();
    assert!(change(&owner, "nginx", &first, false, false).is_err());
    let current = read(&owner).unwrap();
    assert_eq!(current[0].paths, [path.clone(), path.join("bin")]);
    assert_eq!(current[0].bin, second.bin);
    assert_eq!(current[0].root, second.install_dir);
    assert_eq!(fs::read_link(path).unwrap(), second.install_dir);
    assert!(lgetxattr(&second.install_dir, ATTRIBUTE, &mut [0; MAX_RECORD][..]).is_err());
    change(&owner, "nginx", &second, false, false).unwrap();
    change(&owner, "nginx", &second, false, false).unwrap();
    assert_eq!(read(&owner).unwrap()[0].bin, side.bin);
    assert!(first.bin.is_file() && second.bin.is_file());
}

#[test]
fn python_only_exposes_siblings_of_the_same_interpreter_and_switches_cleanly() {
    let base = tempfile::tempdir().unwrap();
    let owner = ManagedDirectory::open(base.path(), "command-env").unwrap();
    let py = install(base.path(), "Framework", "bin/python3.12").unwrap();
    let mut old = install(base.path(), "Legacy", "bin/interpreter").unwrap();
    old.version = " 2.7 ".into();
    let siblings = py.bin.parent().unwrap();
    for name in ["python3.1", "python3.12.1", "python3-config", "python."] {
        symlink(&py.bin, siblings.join(name)).unwrap();
    }
    symlink(&old.bin, siblings.join("python2")).unwrap();
    change(&owner, "python", &py, true, true).unwrap();
    let path = owner.path.join("env/python");
    let dir = path.join("bin");
    let current = read(&owner).unwrap();
    assert_eq!(current[0].root, path);
    assert_eq!(current[0].paths, [path, dir.clone()]);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 4);
    for name in ["python", "python3", "python3.1", "python3.12"] {
        assert_eq!(fs::read_link(dir.join(name)).unwrap(), py.bin);
    }
    assert!(!siblings.join("python").exists());
    let mut invalid = old.clone();
    invalid.bin = old.install_dir.clone();
    assert!(change(&owner, "python", &invalid, true, true).is_err());
    assert_eq!(dir.join("python").canonicalize().unwrap(), py.bin);
    change(&owner, "python", &old, true, true).unwrap();
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(fs::read_link(dir.join("python")).unwrap(), old.bin);
    let legacy = install(base.path(), "Named", "bin/python2.7").unwrap();
    change(&owner, "python", &legacy, true, true).unwrap();
    assert!(!dir.join("python3").exists());
    assert!(dir.join("python2.7").is_file());
    change(&owner, "python", &legacy, false, true).unwrap();
    assert!(!dir.exists());
}

#[test]
fn damaged_or_missing_installation_cannot_hide_or_replace_other_slots() {
    let base = tempfile::tempdir().unwrap();
    let owner = ManagedDirectory::open(base.path(), "command-env").unwrap();
    let ruby = install(base.path(), "ruby", "bin/ruby").unwrap();
    let perl = install(base.path(), "perl", "bin/perl").unwrap();
    change(&owner, "ruby", &ruby, true, false).unwrap();
    change(&owner, "perl", &perl, true, false).unwrap();
    fs::remove_file(&ruby.bin).unwrap();
    assert_eq!(read(&owner).unwrap().len(), 1);
    assert!(change(&owner, "perl", &ruby, true, false).is_err());
    assert_eq!(read(&owner).unwrap()[0].bin, perl.bin);
    change(&owner, "ruby", &perl, true, false).unwrap();
    let slot = installation_link(&owner.path.join("env/ruby"));
    let displaced = owner.path.join("displaced");
    fs::rename(&slot, &displaced).unwrap();
    symlink(&perl.install_dir, &slot).unwrap();
    assert!(change(&owner, "ruby", &perl, false, false).is_err());
    assert!(change(&owner, "ruby", &perl, true, false).is_err());
    assert_eq!(read(&owner).unwrap().len(), 1);
    assert!(slot.is_symlink());
}

#[test]
fn foreign_shim_and_unknown_paths_are_preserved() {
    let base = tempfile::tempdir().unwrap();
    let owner = ManagedDirectory::open(base.path(), "command-env").unwrap();
    let py = install(base.path(), "Framework", "bin/python3.12").unwrap();
    assert!(change(&owner, "../escape", &py, true, false).is_err());
    let env = owner.path.join("env");
    symlink(&py.install_dir, &env).unwrap();
    assert!(read(&owner).is_err());
    assert!(change(&owner, "python", &py, true, true).is_err());
    fs::remove_file(env).unwrap();
    change(&owner, "python", &py, true, true).unwrap();
    let dir = owner.path.join("env/python/bin");
    fs::write(dir.join("unrelated"), "keep").unwrap();
    assert!(change(&owner, "python", &py, true, true).is_err());
    assert_eq!(fs::read_to_string(dir.join("unrelated")).unwrap(), "keep");
    fs::remove_file(dir.join("unrelated")).unwrap();
    let shim = dir.join("python3");
    fs::remove_file(&shim).unwrap();
    symlink(&py.bin, &shim).unwrap();
    assert!(change(&owner, "python", &py, false, true).is_err());
    assert_eq!(fs::read_link(shim).unwrap(), py.bin);
}
