use super::*;
use std::os::unix::fs::{chown, symlink};

#[test]
fn ordinary_inputs_preserve_errors_and_limit_json_envelope() -> Result<()> {
    let root = tempfile::tempdir()?;
    let alias = root.path().join("alias");
    let real = root.path().join("accounts");
    fs::create_dir(&real)?;
    symlink(&real, &alias)?;
    assert_eq!(inputs(&alias)?, "");
    let passwd = real.join(PASSWD);
    let content = "alice:hash:0:0::/shared/home\n";
    fs::write(&passwd, content)?;
    fs::set_permissions(&passwd, fs::Permissions::from_mode(0o444))?;
    assert_eq!(inputs(&alias)?, content);
    if passwd.metadata()?.uid() != 0 {
        fs::set_permissions(&passwd, fs::Permissions::from_mode(0o000))?;
        assert_eq!(inputs(&alias).unwrap_err().code, "permission");
    }
    fs::set_permissions(&passwd, fs::Permissions::from_mode(0o600))?;
    fs::write(&passwd, vec![b'x'; LIMIT as usize + 1])?;
    assert!(inputs(&alias).is_err());
    fs::write(&passwd, "\n".repeat(600 * 1024))?;
    assert!(inputs(&alias).is_err());
    fs::remove_file(&passwd)?;
    fs::create_dir(&passwd)?;
    assert!(inputs(&alias).is_err());
    fs::remove_dir(&passwd)?;
    symlink(real.join("missing"), &passwd)?;
    assert!(inputs(&alias).is_err());
    Ok(())
}

#[test]
fn exact_match_and_bad_json_do_not_drop_other_accounts() -> Result<()> {
    assert!(!contains("alice-other:hash\n", "alice"));
    assert!(contains("other:hash\nalice:hash\n", "alice"));
    let root = tempfile::tempdir()?;
    let file = root.path().join(JSON);
    fs::write(&file, b"[broken")?;
    assert!(list(root.path()).is_err());
    assert!(remove(root.path(), Path::new("/missing"), "", "alice").is_err());
    assert_eq!(fs::read(&file)?, b"[broken");
    Ok(())
}

#[test]
fn later_publish_failure_restores_the_previous_passwd_and_db() -> Result<()> {
    let root = tempfile::tempdir()?;
    let stage = tempfile::tempdir_in(root.path())?;
    for name in [PASSWD, PDB] {
        write(root.path(), name, b"old")?;
        write(stage.path(), name, b"new")?;
    }
    assert!(publish(root.path(), stage.path(), &[PASSWD, PDB, JSON]).is_err());
    for name in [PASSWD, PDB] {
        assert_eq!(fs::read(root.path().join(name))?, b"old")
    }
    Ok(())
}

#[test]
#[ignore = "Requires FLYENV_PURE_FTPD_BIN pointing to an installed Pure-FTPd with pure-pw"]
fn real_account_round_trip_uses_only_private_files() -> Result<()> {
    let bin = std::env::var_os("FLYENV_PURE_FTPD_BIN").expect("set FLYENV_PURE_FTPD_BIN");
    let daemon = Path::new(&bin).canonicalize()?;
    let parent = daemon.parent().expect("daemon directory");
    let install_dir = if parent.ends_with("sbin") || parent.ends_with("bin") {
        parent.parent().expect("installation prefix")
    } else {
        parent
    };
    let work = tempfile::tempdir()?;
    let root = work.path().canonicalize()?;
    let dir = root.join("test account");
    fs::create_dir(&dir)?;
    // macOS temporary directories commonly inherit group wheel (0), which pure-pw rejects.
    // SAFETY: getgid has no parameters or preconditions.
    chown(&dir, None, Some(unsafe { libc::getgid() }))?;
    let make = || User {
        user: "flyenvfixture".into(),
        pass: format!("{:032x}", rand::random::<u128>()),
        dir: dir.display().to_string(),
    };
    let initial = list(&root)?.1;
    save(&root, install_dir, &initial, make(), false)?;
    let (entries, revision) = list(&root)?;
    assert_eq!(entries.len(), 1);
    let old = inputs(&root)?;
    let fields: Vec<_> = old.split(':').collect();
    let meta = dir.metadata()?;
    assert_eq!(fields[0], "flyenvfixture");
    assert_eq!(fields[2], meta.uid().to_string());
    assert_eq!(fields[3], meta.gid().to_string());
    assert!(fields[5].starts_with(&dir.display().to_string()));
    assert!(!old.contains(&entries[0].pass));
    for name in [JSON, PASSWD, PDB] {
        assert_eq!(root.join(name).metadata()?.mode() & 0o077, 0);
    }
    assert!(remove(&root, install_dir, &initial, "flyenvfixture").is_err());
    assert!(save(&root, install_dir, &revision, make(), false).is_err());
    let mut invalid = make();
    invalid.dir = root.join("missing").display().to_string();
    // Simulate a directory removed between the initial check and useradd.
    // The staged userdel succeeds first. The published files must stay intact.
    let old_db = fs::read(root.join(PDB))?;
    assert!(
        change(
            &root,
            install_dir,
            &revision,
            "flyenvfixture",
            Some((invalid, true))
        )
        .is_err()
    );
    assert_eq!(list(&root)?.1, revision);
    assert_eq!(fs::read(root.join(PDB))?, old_db);
    assert_eq!(inputs(&root)?, old);
    save(&root, install_dir, &revision, make(), true)?;
    assert_ne!(inputs(&root)?, old);
    remove(&root, install_dir, &list(&root)?.1, "flyenvfixture")?;
    assert!(inputs(&root)?.is_empty());
    assert!(list(&root)?.0.is_empty());
    assert!(dir.is_dir());
    Ok(())
}

#[test]
fn account_tool_follows_the_verified_install_directory() -> Result<()> {
    use crate::{InstallationProvider, PureFtpd, VersionCache};
    use std::sync::Arc;

    let home = tempfile::tempdir()?;
    let root = home.path().canonicalize()?;
    let module = PureFtpd::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let mut dirs = Vec::new();
    let mut expected = Vec::new();
    for (name, subdir) in [("custom ftp", ""), ("brew", "sbin"), ("port", "bin")] {
        let prefix = root.join(name);
        fs::create_dir_all(prefix.join(subdir))?;
        fs::create_dir_all(prefix.join("bin"))?;
        let daemon = prefix.join(subdir).join("pure-ftpd");
        fs::write(&daemon, b"#Software: Pure-FTPd 1.0.52\n")?;
        fs::set_permissions(&daemon, fs::Permissions::from_mode(0o755))?;
        dirs.push(prefix.clone());
        expected.push((daemon, prefix));
    }
    module.scan_report_in_batch(&dirs, &Default::default())?;
    for (daemon, prefix) in expected {
        let installed = module.verify(&daemon)?;
        assert_eq!(installed.install_dir, prefix);
        let tool = prefix.join("bin/pure-pw");
        assert!(command::tool(&installed.install_dir).is_err());
        // Test path selection only. The short header is never executed.
        let mut header = [0u8; 16];
        #[cfg(target_os = "macos")]
        header[..4].copy_from_slice(&[0xcf, 0xfa, 0xed, 0xfe]);
        #[cfg(target_os = "linux")]
        header[..4].copy_from_slice(b"\x7fELF");
        header[12] = 2;
        fs::write(&tool, header)?;
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755))?;
        assert_eq!(command::tool(&installed.install_dir)?, tool);
    }
    Ok(())
}
