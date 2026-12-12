use super::*;
use std::{os::unix::fs::symlink, process::Command};
use tempfile::{TempDir, tempdir};

fn change(
    owner: &ManagedDirectory,
    bin: &Path,
    command: &Path,
    id: Option<&str>,
    name: Option<&str>,
) -> Result<Vec<Alias>> {
    super::change(owner, bin, command, None, id, name)
}

fn open(tmp: &TempDir) -> Result<ManagedDirectory> {
    let owner = ManagedDirectory::open(tmp.path(), "command-env")?;
    owner.mark_initialized()?;
    Ok(owner)
}

fn program(owner: &ManagedDirectory, name: &str) -> Result<PathBuf> {
    let path = owner.path.join(name);
    fs::write(&path, "#!/bin/sh\nprintf '<%s>\\n' \"$@\"\nexit 17\n")?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
    Ok(path)
}

#[test]
fn cli_and_row_are_distinct_and_arguments_survive_reopening() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let bin = owner.path.join("php-fpm");
    fs::write(&bin, "not the CLI").unwrap();
    let cli = program(&owner, "php ' $(touch injected) $HOME").unwrap();
    let added = change(&owner, &bin, &cli, None, Some(" php8.3 ")).unwrap();
    let id = &added[0].id;
    assert_eq!(id.len(), 8);
    let dir = owner.path.join("alias");
    let path = dir.join("php8.3");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
        0o700
    );
    let output = Command::new(&path)
        .env_clear()
        .env("HOME", tmp.path())
        .current_dir(tmp.path())
        .args(["a b", "", "*", "$HOME", "--foo", "单'引号"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(17), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "<a b>\n<>\n<*>\n<$HOME>\n<--foo>\n<单'引号>\n"
    );
    assert!(!tmp.path().join("injected").exists());
    drop(owner);
    let owner = open(&tmp).unwrap();
    assert_eq!(read(&owner).unwrap(), added);
    change(&owner, &bin, &cli, None, Some("other")).unwrap();
    let edited = change(&owner, &bin, &cli, Some(id), Some("php83")).unwrap();
    assert_eq!(edited[0].id, *id);
    assert_eq!(edited[1].name, "other");
    assert!(!path.exists());
    let remaining = change(&owner, &bin, &cli, Some(id), None).unwrap();
    assert_eq!(remaining, edited[1..]);
    assert!(!dir.join("php83").exists());
    assert!(
        change(&owner, &bin, &cli, Some(&remaining[0].id), None)
            .unwrap()
            .is_empty()
    );
    assert!(read(&owner).unwrap().is_empty());
}

#[test]
fn global_conflicts_invalid_names_and_stale_ids_leave_original_intact() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let a = program(&owner, "a").unwrap();
    let b = program(&owner, "b").unwrap();
    let added = change(&owner, &a, &a, None, Some("php")).unwrap();
    let id = &added[0].id;
    let dir = owner.path.join("alias");
    fs::write(dir.join("Other"), "unmanaged").unwrap();
    for name in [
        "", " ", ".hidden", "..", "../out", "a/b", "/tmp/x", "-x", "$x", "a\nb", "foo;bar", "a b",
    ] {
        assert_eq!(
            change(&owner, &a, &a, Some(id), Some(name))
                .unwrap_err()
                .code,
            "aliasName"
        );
    }
    for name in ["PHP", "php", "other"] {
        assert_eq!(
            change(&owner, &b, &b, None, Some(name)).unwrap_err().code,
            "conflict"
        );
    }
    assert!(change(&owner, &b, &b, Some(id), None).is_err());
    assert!(change(&owner, &a, &a, Some(id), Some("other")).is_err());
    assert_eq!(read(&owner).unwrap(), added);
    assert!(added[0].verify(&dir).unwrap());
    assert_eq!(fs::read_to_string(dir.join("Other")).unwrap(), "unmanaged");
}

#[test]
fn ledger_failure_after_rename_restores_old_wrapper() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let bin = program(&owner, "runtime").unwrap();
    let added = change(&owner, &bin, &bin, None, Some("before")).unwrap();
    let ledger = owner.path.join("alias.json");
    let dir = owner.path.join("alias");
    let inode = dir.join("before").metadata().unwrap().ino();
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o400)).unwrap();
    let rename = || change(&owner, &bin, &bin, Some(&added[0].id), Some("after"));
    assert!(rename().is_err());
    assert_eq!(read(&owner).unwrap(), added);
    assert!(added[0].verify(&dir).unwrap());
    assert_eq!(dir.join("before").metadata().unwrap().ino(), inode);
    assert!(!dir.join("after").exists());
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(rename().unwrap()[0].name, "after");
}

#[test]
fn replaced_wrapper_or_ledger_is_never_adopted() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let bin = program(&owner, "runtime").unwrap();
    let added = change(&owner, &bin, &bin, None, Some("app")).unwrap();
    let alias = owner.path.join("alias/app");
    let external = owner.path.join("external");
    fs::write(&external, "private").unwrap();
    let delete = || change(&owner, &bin, &bin, Some(&added[0].id), None);
    let moved = owner.path.join("moved");
    fs::rename(&alias, &moved).unwrap();
    fs::copy(&moved, &alias).unwrap();
    assert!(delete().is_err());
    assert_eq!(fs::read(&alias).unwrap(), fs::read(&moved).unwrap());
    fs::write(&alias, "edited").unwrap();
    assert!(delete().is_err());
    assert_eq!(fs::read_to_string(&alias).unwrap(), "edited");
    fs::remove_file(&alias).unwrap();
    symlink(&external, &alias).unwrap();
    assert!(delete().is_err());
    assert!(alias.is_symlink());
    fs::remove_file(&alias).unwrap();
    fs::hard_link(&external, &alias).unwrap();
    assert!(delete().is_err());
    assert_eq!(read(&owner).unwrap(), added);
    let ledger = owner.path.join("alias.json");
    fs::remove_file(&ledger).unwrap();
    symlink(&external, &ledger).unwrap();
    assert!(read(&owner).is_err());
    assert!(delete().is_err());
    assert_eq!(fs::read_to_string(&external).unwrap(), "private");
}

#[test]
fn malformed_registration_and_linked_alias_directory_cannot_redirect_writes() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let bin = program(&owner, "runtime").unwrap();
    let ledger = owner.path.join("alias.json");
    let dir = owner.path.join("alias");
    let add = || change(&owner, &bin, &bin, None, Some("app"));
    symlink(tmp.path(), &dir).unwrap();
    assert!(add().is_err());
    assert!(!tmp.path().join("app").exists());
    fs::remove_file(&dir).unwrap();
    let mut entries = add().unwrap();
    entries[0].name = "../runtime".to_owned();
    fs::write(&ledger, serde_json::to_vec(&entries).unwrap()).unwrap();
    assert!(read(&owner).is_err());
    assert!(add().is_err());
    assert!(bin.is_file());
    assert!(dir.join("app").is_file());
}

#[test]
fn cleanup_only_after_edit_and_only_for_proven_missing_targets() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let bin = program(&owner, "runtime").unwrap();
    let cli = program(&owner, "cli").unwrap();
    let other = program(&owner, "other").unwrap();
    change(&owner, &bin, &cli, None, Some("dead")).unwrap();
    let before = change(&owner, &other, &other, None, Some("uncertain")).unwrap();
    let dir = owner.path.join("alias");
    fs::write(dir.join("unrelated"), "unmanaged").unwrap();
    fs::remove_file(&cli).unwrap();
    fs::remove_file(&other).unwrap();
    symlink(&other, &other).unwrap(); // ELOOP is not ENOENT
    assert_eq!(read(&owner).unwrap(), before);
    assert!(dir.join("dead").exists());
    let saved = change(&owner, &bin, &bin, None, Some("live")).unwrap();
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[1].name, "uncertain");
    assert!(dir.join("uncertain").exists());
    assert!(!dir.join("dead").exists());
    assert_eq!(
        fs::read_to_string(dir.join("unrelated")).unwrap(),
        "unmanaged"
    );
}

#[test]
fn a_missing_interpreter_retires_only_the_bound_alias_on_the_next_edit() {
    let tmp = tempdir().unwrap();
    let owner = open(&tmp).unwrap();
    let phar = program(&owner, "cmd ' run").unwrap();
    let cli = program(&owner, "php ' 8").unwrap();
    let ledger = owner.path.join("alias.json");
    let dir = owner.path.join("alias");
    change(&owner, &phar, &phar, None, Some("default")).unwrap();
    let mut stored: serde_json::Value =
        serde_json::from_slice(&fs::read(&ledger).unwrap()).unwrap();
    assert!(stored[0].get("interpreter").is_none());
    stored.as_array_mut().unwrap().push(serde_json::json!({
        "id": "e9e7cc37", "name": "bound", "bin": phar, "command": cli,
        "interpreter": {"bin": cli, "version": "8.4.23"}
    }));
    fs::write(&ledger, serde_json::to_vec(&stored).unwrap()).unwrap();
    let both = read(&owner).unwrap();
    both[1].publish(&dir).unwrap();
    let output = Command::new(dir.join("bound"))
        .env_clear()
        .env("HOME", tmp.path())
        .args(["", "a b", "*"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(17));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("<{}>\n<>\n<a b>\n<*>\n", phar.display())
    );
    fs::remove_file(cli).unwrap();
    assert_eq!(read(&owner).unwrap(), both);
    let current = change(&owner, &phar, &phar, None, Some("new")).unwrap();
    assert_eq!(current.len(), 2);
    assert_eq!(current[1], both[0]);
    assert!(dir.join("default").is_file());
    assert!(!dir.join("bound").exists());
    fs::remove_file(&phar).unwrap();
    let other = program(&owner, "other").unwrap();
    let current = change(&owner, &other, &other, None, Some("keep")).unwrap();
    assert_eq!(current.len(), 1);
    assert!(!dir.join("default").exists());
    assert!(!dir.join("new").exists());
    assert!(dir.join("keep").is_file());
}
