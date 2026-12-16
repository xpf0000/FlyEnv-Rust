use super::*;
fn rule(id: &str) -> Rule {
    Rule {
        id: id.into(),
        subdomain: "web".into(),
        zone_id: "zone".into(),
        zone_name: "example.test".into(),
        local_service: "localhost:8080".into(),
        protocol: "http".into(),
    }
}
fn fixture() -> Result<(tempfile::TempDir, Tunnels)> {
    let root = tempfile::tempdir()?;
    let tunnels = Tunnels::new(
        root.path(),
        Arc::new(|_| Ok(Box::new(|| Ok(())))),
        Arc::new(|| Ok(false)),
    )?;
    tunnels.save(|items| {
        items.push(Entry {
            api_token: "private-example".into(),
            item: Tunnel {
                id: "one".into(),
                tunnel_name: "test".into(),
                tunnel_id: "remote".into(),
                account_id: "account".into(),
                revision: "v1".into(),
                dns: vec![rule("first")],
                cloudflared_bin: "/test".into(),
                pid: Some(1234),
                busy: true,
            },
        });
        Ok(())
    })?;
    Ok((root, tunnels))
}
#[test]
fn persistence_does_not_leak_tokens_or_restore_runtime() -> Result<()> {
    let (root, m) = fixture()?;
    let file = m.owner.path.join(STORE);
    assert_eq!(fs::metadata(file)?.permissions().mode() & 0o077, 0);
    drop(m);
    let m = Tunnels::new(
        root.path(),
        Arc::new(|_| Err(missing())),
        Arc::new(|| Ok(false)),
    )?;
    let state = m.state()?;
    assert_eq!(state.items[0].pid, None);
    assert!(!state.items[0].busy);
    assert!(
        !serde_json::to_string(&state)
            .unwrap()
            .contains("private-example")
    );
    assert_eq!(m.entry("one")?.api_token, "private-example");
    assert!(m.log_path("../one-error").is_err());
    assert!(m.log_path("one-out").is_ok());
    Ok(())
}
#[test]
fn revision_and_license_checked_before_mutation_or_network() -> Result<()> {
    let (_root, m) = fixture()?;
    assert!(
        m.add(Add {
            cloudflared_bin: "/test".into(),
            api_token: "synthetic".into(),
            account_id: "account".into(),
            rule: rule("")
        })
        .is_err()
    );
    let change = |rev: &str| Change {
        id: "one".into(),
        revision: rev.into(),
        rule: rule(""),
    };
    assert!(m.change(change("v1")).is_err());
    let delete = |rev: &str| Delete {
        id: "one".into(),
        revision: rev.into(),
        rule_id: "first".into(),
    };
    assert!(m.delete(delete("stale")).is_err());
    m.delete(delete("v1"))?;
    assert!(m.change(change("v1")).is_err());
    let current = m.entry("one")?.item;
    assert!(current.dns.is_empty());
    assert!(
        m.control(Control {
            id: "one".into(),
            action: Action::Start
        })
        .is_err()
    );
    m.change(change(&current.revision))?;
    let updated = m.entry("one")?.item;
    assert_eq!(updated.dns.len(), 1);
    assert!(!updated.dns[0].id.is_empty());
    let mut change = Change {
        id: "one".into(),
        revision: updated.revision,
        rule: updated.dns[0].clone(),
    };
    change.rule.protocol = "https".into();
    m.change(change)?;
    assert_eq!(m.entry("one")?.item.dns[0].protocol, "https");
    Ok(())
}
#[test]
fn conflict_rejected_and_failed_save_keeps_previous_entry() -> Result<()> {
    let (_root, m) = fixture()?;
    let instance = m.instance("one")?;
    let guard = lock(&instance)?;
    assert!(m.state()?.items[0].busy);
    let delete = || Delete {
        id: "one".into(),
        revision: "v1".into(),
        rule_id: String::new(),
    };
    assert!(m.delete(delete()).is_err());
    drop(guard);
    let duplicate = m.save(|items| {
        let mut other = items[0].clone();
        other.item.id = "other".into();
        other.item.dns[0].id = "second".into();
        other.item.dns[0].subdomain = "WEB".into();
        items.insert(0, other);
        Ok(())
    });
    assert!(duplicate.is_err());
    assert_eq!(m.state()?.items.len(), 1);
    let file = m.owner.path.join(STORE);
    fs::remove_file(&file)?;
    fs::create_dir(&file)?;
    assert!(m.delete(delete()).is_err());
    assert!(m.entry("one").is_ok());
    fs::remove_dir(file)?;
    m.delete(delete())?;
    assert!(m.state()?.items.is_empty());
    m.shutdown()?;
    assert!(m.instance("one").is_err());
    Ok(())
}
