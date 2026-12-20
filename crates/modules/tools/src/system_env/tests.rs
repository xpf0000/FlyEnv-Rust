use super::*;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

fn request(path: &Path, doc: &Document) -> Save {
    Save {
        path: path.to_owned(),
        text: "export SAMPLE=二\n".into(),
        identity: doc.identity.clone(),
        revision: doc.revision.clone(),
    }
}

#[test]
fn inventory_uses_original_order_and_rejects_unknown_entries() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    fs::create_dir_all(home.join(".config/fish")).unwrap();
    for name in USER.iter().rev() {
        fs::write(home.join(name), "").unwrap()
    }
    let mut expected = USER.map(|name| home.join(name)).to_vec();
    expected.extend(
        ["/etc/paths", "/etc/profile"]
            .map(PathBuf::from)
            .into_iter()
            .filter(|p| p.exists()),
    );
    assert_eq!(existing(home), expected);
    for path in [
        home.join("./.bashrc"),
        home.join(".ssh/id_rsa"),
        home.join("../.profile"),
        PathBuf::from("/etc/hosts"),
    ] {
        assert!(Profile::select(home, &path).is_err())
    }
    fs::remove_file(home.join(".bashrc")).unwrap();
    assert!(!existing(home).contains(&home.join(".bashrc")));
    assert!(
        matches!(Profile::select(home,&home.join(".bashrc")),Err(e) if e.code=="systemEnvMissing")
    );
}

#[test]
fn atomic_resave_preserves_mode_bom_crlf_and_other_files() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join(".zshrc");
    fs::write(&path, "\u{feff}# first\r\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let peer = temp.path().join(".profile");
    fs::write(&peer, "keep").unwrap();
    let p = Profile::select(temp.path(), &path).unwrap();
    let doc = p.read().unwrap();
    let saved = with_profile_edit(|| p.save(request(&path, &doc))).unwrap();
    assert_ne!(doc.identity, saved.identity);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "\u{feff}export SAMPLE=二\r\n"
    );
    assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o640);
    let mut next = request(&path, &saved);
    next.text.clear();
    p.save(next).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "\u{feff}");
    assert_eq!(fs::read_to_string(&peer).unwrap(), "keep");
}

#[test]
fn rejects_edits_replacements_links_and_missing_files() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join(".profile");
    let peer = temp.path().join("peer");
    fs::write(&path, "old").unwrap();
    let p = Profile::select(temp.path(), &path).unwrap();
    let doc = p.read().unwrap();
    fs::write(&path, "external").unwrap();
    assert!(p.save(request(&path, &doc)).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "external");
    fs::rename(&path, &peer).unwrap();
    assert!(p.save(request(&path, &doc)).is_err());
    assert!(!path.exists());
    fs::write(&path, "old").unwrap();
    assert!(p.save(request(&path, &doc)).is_err());
    fs::remove_file(&path).unwrap();
    fs::hard_link(&peer, &path).unwrap();
    assert!(p.read().is_err());
    fs::remove_file(&path).unwrap();
    symlink(&peer, &path).unwrap();
    assert!(p.read().is_err());
    assert!(p.save(request(&path, &doc)).is_err());
    assert_eq!(fs::read_to_string(&peer).unwrap(), "external");
}

#[test]
fn system_policy_is_enforced_without_touching_system_files() {
    let temp = tempfile::tempdir().unwrap();
    assert!(
        candidates(temp.path())
            .filter(|(_, _, system)| *system)
            .map(|(base, name, _)| base.join(name))
            .eq(["/etc/paths", "/etc/profile"].map(PathBuf::from))
    );
    let path = temp.path().join(".zprofile");
    fs::write(&path, "protected").unwrap();
    let mut p = Profile::select(temp.path(), &path).unwrap();
    p.read_only = true;
    let doc = p.read().unwrap();
    assert!(doc.read_only);
    assert!(p.save(request(&path, &doc)).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "protected");
    fs::write(&path, [0xff]).unwrap();
    assert!(p.read().is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn actual_system_paths_are_read_only() {
    let temp = tempfile::tempdir().unwrap();
    for file in ["/etc/paths", "/etc/profile"] {
        let path = Path::new(file);
        if path.exists() {
            assert!(Profile::select(temp.path(), path).unwrap().read_only);
        }
    }
}
