use super::*;

fn sample(user: &str, root: &Path) -> User {
    User {
        user: user.into(),
        pass: password(),
        dir: root.display().to_string(),
    }
}
#[test]
fn private_accounts_keep_order_and_reject_stale_updates() -> Result<()> {
    let home = tempfile::tempdir()?;
    let service = FtpSrv::new(home.path())?;
    let initial = service.state()?;
    assert_eq!(initial.port, 21);
    assert!(!initial.running);
    let dir = home.path().join("client files");
    fs::create_dir(&dir)?;
    let account = |user: &str, editing| -> Result<Save> {
        Ok(Save {
            item: sample(user, &dir),
            revision: service.state()?.revision,
            editing,
        })
    };
    service.store.save(account("first", false)?)?;
    let first = service.state()?;
    assert_eq!(first.users[0].pass.len(), 16);
    assert!(
        first.users[0]
            .pass
            .chars()
            .all(|v| v.is_ascii_alphanumeric())
    );
    let file = home.path().join("ftp-srv/ftp-srv.json");
    assert_eq!(file.metadata()?.permissions().mode() & 0o077, 0);
    assert!(service.store.save(account(" first ", false)?).is_err());
    assert!(service.store.save(account("second", true)?).is_err());
    service.store.save(account("second", false)?)?;
    service.store.save(account("first", true)?)?;
    let state = service.state()?;
    assert_eq!(state.users[0].user, "second");
    assert_eq!(state.users[1].user, "first");
    assert_ne!(state.users[1].pass, first.users[0].pass);
    assert!(
        service
            .remove(Target {
                user: "first".into(),
                revision: first.revision
            })
            .is_err()
    );
    let req = Target {
        user: "first".into(),
        revision: state.revision,
    };
    assert_eq!(service.store.directory(&req)?, dir.canonicalize()?);
    service.remove(req)?;
    assert!(dir.is_dir());
    drop(service);
    let reopened = FtpSrv::new(home.path())?;
    assert_eq!(reopened.state()?.users.len(), 1);
    assert_eq!(reopened.state()?.users[0].user, "second");
    Ok(())
}
#[test]
fn preserve_legacy_fields_and_never_replace_bad_or_linked_data() -> Result<()> {
    let home = tempfile::tempdir()?;
    let service = FtpSrv::new(home.path())?;
    let file = home.path().join("ftp-srv/ftp-srv.json");
    fs::write(&file,serde_json::json!([{"user":"sample","pass":"synthetic","dir":home.path(),"mark":"preserved","disabled":false}]).to_string())?;
    service.store.save(Save {
        item: sample("sample", home.path()),
        revision: service.state()?.revision,
        editing: true,
    })?;
    let rows: serde_json::Value = serde_json::from_slice(&fs::read(&file)?).unwrap();
    assert_eq!(rows[0]["mark"], "preserved");
    let revision = service.state()?.revision;
    fs::write(&file, b"[broken")?;
    assert!(service.state().is_err());
    assert!(
        service
            .remove(Target {
                user: "sample".into(),
                revision
            })
            .is_err()
    );
    assert_eq!(fs::read(&file)?, b"[broken");
    fs::remove_file(&file)?;
    let foreign = home.path().join("unowned.json");
    fs::write(&foreign, b"[]")?;
    std::os::unix::fs::symlink(&foreign, &file)?;
    assert!(service.store.list().is_err());
    assert_eq!(fs::read(foreign)?, b"[]");
    Ok(())
}

#[test]
fn integrated_owner_restarts_and_releases_listener_at_shutdown() -> Result<()> {
    let home = tempfile::tempdir()?;
    let mut service = FtpSrv::new(home.path())?;
    service.address = (Ipv4Addr::LOCALHOST, 0).into();
    assert!(!service.running()?);
    for action in [Action::Start, Action::Start, Action::Restart] {
        assert!(service.control(Control { action })?);
        assert!(service.running()?);
    }
    service.shutdown()?;
    assert!(!service.running()?);
    service.shutdown()?;
    Ok(())
}
