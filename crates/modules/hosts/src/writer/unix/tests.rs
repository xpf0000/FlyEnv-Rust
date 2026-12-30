use super::*;
use crate::SiteDraft;
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::PathBuf,
    process::{Child, Command},
    sync::{Arc, Barrier},
    thread,
    time::Duration,
};
struct Peer {
    _directory: tempfile::TempDir,
    root: PathBuf,
    child: Child,
    writer: Arc<Writer>,
    sites: Arc<Sites>,
}
impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[cfg(test)]
impl Peer {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(
            root.join(".flyenv-private-hosts-fixture"),
            "temporary test peer",
        )
        .unwrap();
        fs::write(root.join("hosts-fixture"), "127.0.0.1 localhost\n").unwrap();
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/hosts-helper/peer.py");
        let child = Command::new("python3")
            .arg("-I")
            .arg(script)
            .arg(&root)
            .spawn()
            .unwrap();
        let sites = Arc::new(Sites::open(&root).unwrap());
        let writer = Arc::new(Writer {
            endpoint: Endpoint::private(&root),
            closing: Default::default(),
            state: Default::default(),
        });
        let peer = Self {
            root,
            child,
            writer,
            sites,
            _directory: directory,
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        while !peer.writer.status(&peer.sites).unwrap().available {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        peer
    }
    fn restart(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
        fs::remove_file(self.root.join("helper.sock")).unwrap();
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/hosts-helper/peer.py");
        self.child = Command::new("python3")
            .arg("-I")
            .arg(script)
            .arg(&self.root)
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(3);
        while self.writer.endpoint.open(&self.root).is_err() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(10));
        }
    }
    fn add(&self, name: &str, port: u16) {
        let draft = SiteDraft {
            name: name.into(),
            root: self.root.clone(),
            http_port: port,
            https_port: 0,
            apache_port: None,
            apache_https_port: None,
            caddy_port: None,
            caddy_https_port: None,
            frankenphp_port: None,
            frankenphp_https_port: None,
            reverse_proxy: None,
            alias: String::new(),
            use_ssl: false,
            auto_ssl: None,
            cert: Default::default(),
            key: Default::default(),
            php_bin: None,
            php_version: None,
            nginx_rewrite: None,
            details: None,
        };
        self.sites
            .save(&self.sites.list().unwrap().revision, None, draft)
            .unwrap();
    }
    fn content(&self) -> String {
        fs::read_to_string(self.root.join("hosts-fixture")).unwrap()
    }
    fn prepare(&self, action: Action, replacement: Option<&str>) -> Confirmation {
        self.writer
            .prepare(
                &self.sites,
                Prepare {
                    action,
                    digest: digest(&self.content()),
                    content: replacement.map(str::to_owned),
                },
            )
            .unwrap()
    }
    fn events(&self) -> Vec<String> {
        fs::read_to_string(self.root.join("events"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

#[test]
fn manual_save_distinguishes_changed_text_from_a_replaced_file_before_dispatch() {
    let peer = Peer::new();
    let path = peer.root.join("hosts-fixture");
    let changed = peer.prepare(Action::Replace, Some("proposed"));
    fs::write(&path, "external").unwrap();
    let error = peer.writer.commit(&peer.sites, &changed.id).err().unwrap();
    assert_eq!(error.code, "hostsChanged");
    assert_eq!(error.message, "hosts changed; reload before saving");
    let replaced = peer.prepare(Action::Replace, Some("proposed"));
    fs::rename(&path, peer.root.join("previous")).unwrap();
    fs::write(&path, "external").unwrap();
    let error = peer.writer.commit(&peer.sites, &replaced.id).err().unwrap();
    assert_eq!(error.code, "hostsChanged");
    assert_eq!(
        error.message,
        "hosts file was replaced; reload before saving"
    );
    assert_eq!(peer.content(), "external");
    assert!(peer.events().is_empty());
}

#[test]
fn private_peer_confirmation_cancel_expiry_conflict_and_concurrent_consumption() {
    let peer = Peer::new();
    peer.add("isolated.test", 18111);
    let initial = peer.content();
    let plan = peer.prepare(Action::Sync, None);
    assert!(plan.changed);
    assert_eq!(plan.path, peer.root.join("hosts-fixture").to_str().unwrap());
    assert_eq!(peer.content(), initial);
    assert!(!peer.writer.cancel("wrong-id").unwrap());
    assert!(peer.writer.cancel(&plan.id).unwrap());
    assert!(peer.writer.commit(&peer.sites, &plan.id).is_err());
    let old = peer.prepare(Action::Sync, None);
    peer.writer
        .state
        .lock()
        .unwrap()
        .pending
        .as_mut()
        .unwrap()
        .expires = Instant::now();
    assert_eq!(
        peer.writer.commit(&peer.sites, &old.id).err().unwrap().code,
        "hostsTicket"
    );
    let altered = peer.prepare(Action::Sync, None);
    peer.add("later.test", 18112);
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &altered.id)
            .err()
            .unwrap()
            .code,
        "hostsChanged"
    );
    assert!(peer.events().is_empty());
    let altered = peer.prepare(Action::Sync, None);
    fs::write(peer.root.join("external-edit"), "").unwrap();
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &altered.id)
            .err()
            .unwrap()
            .code,
        "hostsChanged"
    );
    assert_eq!(peer.content(), "external\n");
    fs::remove_file(peer.root.join("external-edit")).unwrap();
    let plan = peer.prepare(Action::Sync, None);
    let gate = Barrier::new(2);
    thread::scope(|scope| {
        let run = || {
            gate.wait();
            peer.writer.commit(&peer.sites, &plan.id).is_ok()
        };
        let first = scope.spawn(run);
        assert_ne!(run(), first.join().unwrap());
    });
    assert!(peer.content().contains("127.0.0.1     isolated.test"));
    let inode = fs::metadata(peer.root.join("hosts-fixture")).unwrap().ino();
    let same = peer.prepare(Action::Sync, None);
    assert!(!peer.writer.commit(&peer.sites, &same.id).unwrap().changed);
    assert_eq!(
        fs::metadata(peer.root.join("hosts-fixture")).unwrap().ino(),
        inode
    );
    let remained = peer.content().replace("external", "a separate editor");
    fs::write(peer.root.join("hosts-fixture"), &remained).unwrap();
    peer.writer.shutdown().unwrap();
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.content(), "a separate editor\n");
    assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
    assert_eq!(
        peer.writer.status(&peer.sites).err().unwrap().code,
        "closing"
    );
}
#[test]
fn private_peer_unknown_outcome_stays_consumed_and_manual_edits_do_not_enroll_cleanup() {
    let peer = Peer::new();
    peer.add("one.test", 18121);
    let edit = peer.prepare(Action::Replace, Some("manual\n"));
    fs::write(peer.root.join("dns-fails"), "").unwrap();
    let applied = peer.writer.commit(&peer.sites, &edit.id).unwrap();
    assert!(applied.changed);
    assert_eq!(applied.warning.is_some(), cfg!(target_os = "macos"));
    assert_eq!(
        peer.events().iter().filter(|op| *op == "replace").count(),
        1
    );
    let plan = peer.prepare(Action::Sync, None);
    fs::write(peer.root.join("drop-reply"), "").unwrap();
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &plan.id)
            .err()
            .unwrap()
            .code,
        "hostsUnknown"
    );
    assert!(peer.content().contains("one.test"));
    assert!(peer.writer.commit(&peer.sites, &plan.id).is_err());
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.events().iter().filter(|op| *op == "sync").count(), 1);
    assert!(!peer.events().contains(&"clear".into()));
}
#[test]
fn private_peers_keep_tickets_and_inflight_writes_local_to_each_target() {
    let first = Peer::new();
    let second = Peer::new();
    first.add("held.test", 18131);
    second.add("independent.test", 18132);
    let held = first.prepare(Action::Sync, None);
    let other = second.prepare(Action::Sync, None);
    assert_eq!(
        second
            .writer
            .commit(&second.sites, &held.id)
            .err()
            .unwrap()
            .code,
        "hostsTicket"
    );
    assert!(second.events().is_empty());
    fs::write(first.root.join("lag"), "").unwrap();
    thread::scope(|scope| {
        let pending = scope.spawn(|| first.writer.commit(&first.sites, &held.id));
        let deadline = Instant::now() + Duration::from_secs(3);
        while !first.root.join("received").exists() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            second
                .writer
                .commit(&second.sites, &other.id)
                .unwrap()
                .changed
        );
        assert!(second.content().contains("independent.test"));
        assert_eq!(first.content(), "127.0.0.1 localhost\n");
        assert!(!pending.is_finished());
        fs::remove_file(first.root.join("lag")).unwrap();
        assert!(pending.join().unwrap().unwrap().changed);
    });
    assert!(first.content().contains("held.test"));
    first.writer.shutdown().unwrap();
    assert!(second.content().contains("independent.test"));
    second.writer.shutdown().unwrap();
    for peer in [first, second] {
        assert_eq!(peer.content(), "127.0.0.1 localhost\n");
        assert_eq!(peer.events().iter().filter(|op| *op == "sync").count(), 1);
        assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
    }
}

#[test]
fn private_peer_shutdown_drains_already_dispatched_write_then_clears() {
    let peer = Peer::new();
    peer.add("drain.test", 18123);
    let plan = peer.prepare(Action::Sync, None);
    fs::write(peer.root.join("lag"), "").unwrap();
    thread::scope(|scope| {
        let writing = scope.spawn(|| peer.writer.commit(&peer.sites, &plan.id));
        let deadline = Instant::now() + Duration::from_secs(3);
        while !peer.root.join("received").exists() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        let closing = scope.spawn(|| peer.writer.shutdown());
        fs::remove_file(peer.root.join("lag")).unwrap();
        assert!(writing.join().unwrap().unwrap().changed);
        closing.join().unwrap().unwrap();
    });
    assert_eq!(peer.content(), "127.0.0.1 localhost\n");
    assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
}

#[test]
fn private_peer_wire_samples() {
    use flyenv_module_api::module::SoftwareModule;
    use serde_json::{Value, json};
    let peer = Peer::new();
    let module = crate::HostModule::with_writer(
        peer.sites.clone(),
        Arc::new(|_| Ok((vec![], false))),
        Writer {
            endpoint: Endpoint::private(&peer.root),
            state: Default::default(),
            closing: Default::default(),
        },
    );
    #[cfg(target_os = "macos")]
    let module = {
        let read: crate::ReadLegacySiteBackup = Arc::new(|_| {
            Ok(crate::LegacySiteBackup {
                digest: "wire-fixture".into(),
                rows: vec![serde_json::json!({"name":null})],
            })
        });
        module.with_legacy_backup(read)
    };
    let methods = module.operations();
    let call = |name: &str, args: &Value| -> Result<Value> {
        let reply = methods
            .iter()
            .find(|op| op.name == name)
            .unwrap()
            .invoke(&args.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    };
    let status = call("systemHostsWriterStatus", &json!({})).unwrap();
    assert_eq!(status, json!({"available":true,"reason":null}));
    let args =
        json!({"action":"replace","digest":digest(&peer.content()),"content":"private snapshot\n"});
    let plan = call("prepareSystemHosts", &args).unwrap();
    let ticket = json!({"id":plan["id"]});
    assert_eq!(
        call(
            "commitSystemHosts",
            &json!({"id":ticket["id"],"target":"/not-enrolled"})
        )
        .err()
        .unwrap()
        .code,
        "argument"
    );
    assert_eq!(
        call(
            "prepareSystemHosts",
            &json!({"action":"replace","digest":"x","content":"x","path":"/not-enrolled"})
        )
        .err()
        .unwrap()
        .code,
        "argument"
    );
    assert_eq!(
        call(
            "prepareSystemHosts",
            &json!({"action":"arbitrary","digest":"x"})
        )
        .err()
        .unwrap()
        .code,
        "argument"
    );
    let applied = call("commitSystemHosts", &ticket).unwrap();
    assert_eq!(applied, json!({"changed":true,"warning":null}));
    assert_eq!(peer.content(), "private snapshot\n");
    if let Some(path) = std::env::var_os("FLYENV_HOSTS_WIRE_SAMPLES") {
        let mut samples = json!({
            "prepareSystemHosts":{"args":args,"result":plan},
            "commitSystemHosts":{"args":ticket,"result":applied}
        });
        #[cfg(target_os = "macos")]
        {
            let source = json!({"path":"/backup/hosts-custom.json"});
            let preview = call("previewLegacySites", &source).unwrap();
            let token = json!({"token":preview["token"]});
            let cancelled = call("cancelLegacySites", &token).unwrap();
            assert!(cancelled.as_bool().unwrap());
            let preview = call("previewLegacySites", &source).unwrap();
            let token = json!({"token":preview["token"]});
            let imported = call("applyLegacySites", &token).unwrap();
            samples["previewLegacySites"] = json!({"args":source,"result":preview});
            samples["cancelLegacySites"] = json!({"args":token.clone(),"result":cancelled});
            samples["applyLegacySites"] = json!({"args":token,"result":imported});
        }
        fs::write(path, serde_json::to_vec(&samples).unwrap()).unwrap();
    }
}
#[test]
fn private_peer_rejects_same_bytes_in_a_replaced_inode_and_changed_enrollment() {
    let peer = Peer::new();
    let plan = peer.prepare(Action::Replace, Some("updated"));
    let sibling = peer.root.join("replacement");
    fs::write(&sibling, peer.content()).unwrap();
    fs::rename(sibling, &peer.writer.endpoint.target).unwrap();
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &plan.id)
            .err()
            .unwrap()
            .code,
        "hostsChanged"
    );
    let other = tempfile::tempdir().unwrap();
    let other = Sites::open(&other.path().canonicalize().unwrap()).unwrap();
    assert!(!peer.writer.status(&other).unwrap().available);
    assert!(peer.events().is_empty());
    // This fixture's simpler sync renderer moves a block to EOF. The native preview preserves
    // its original position. The publisher must compare the final bytes before replacing anything.
    let ordered = "before\n#X-HOSTS-BEGIN#\n127.0.0.1 old.test\n#X-HOSTS-END#\nafter\n";
    fs::write(&peer.writer.endpoint.target, ordered).unwrap();
    peer.add("entry.test", 18128);
    let plan = peer.prepare(Action::Sync, None);
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &plan.id)
            .err()
            .unwrap()
            .code,
        "hostsChanged"
    );
    assert_eq!(peer.content(), ordered);
}

#[test]
fn private_peer_cannot_commit_after_waiting_past_deadline_or_after_replacement() {
    let mut peer = Peer::new();
    let initial = peer.content();
    let plan = peer.prepare(Action::Replace, Some("first"));
    peer.writer
        .state
        .lock()
        .unwrap()
        .pending
        .as_mut()
        .unwrap()
        .expires = Instant::now() + Duration::from_millis(250);
    fs::write(peer.root.join("lag"), "").unwrap();
    thread::scope(|scope| {
        let writing = scope.spawn(|| peer.writer.commit(&peer.sites, &plan.id));
        let limit = Instant::now() + Duration::from_secs(2);
        while !peer.root.join("received").exists() {
            assert!(Instant::now() < limit);
            thread::sleep(Duration::from_millis(5));
        }
        thread::sleep(Duration::from_millis(275));
        fs::remove_file(peer.root.join("lag")).unwrap();
        assert_eq!(writing.join().unwrap().err().unwrap().code, "hostsTicket");
    });
    assert_eq!(peer.content(), initial);
    let plan = peer.prepare(Action::Replace, Some("second"));
    peer.restart();
    assert_eq!(
        peer.writer
            .commit(&peer.sites, &plan.id)
            .err()
            .unwrap()
            .code,
        "hostsUnknown"
    );
    assert_eq!(peer.content(), initial);
    assert_eq!(peer.events().iter().filter(|e| *e == "replace").count(), 1);
}

#[test]
fn shutdown_rechecks_the_owned_block_after_a_transient_snapshot_failure() {
    let peer = Peer::new();
    peer.add("retry.test", 18133);
    let plan = peer.prepare(Action::Sync, None);
    peer.writer.commit(&peer.sites, &plan.id).unwrap();
    let path = &peer.writer.endpoint.target;
    let offline = peer.root.join("offline");
    fs::rename(path, &offline).unwrap();
    assert!(peer.writer.shutdown().is_err());
    assert!(peer.events().iter().all(|op| op != "clear"));
    fs::rename(&offline, path).unwrap();
    let edited = peer.content().replace("retry.test", "external.test");
    fs::write(path, &edited).unwrap();
    assert_eq!(peer.writer.shutdown().unwrap_err().code, "hostsChanged");
    assert_eq!(peer.content(), edited);
    fs::write(
        path,
        edited.replace("external.test", "retry.test") + "outside\n",
    )
    .unwrap();
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.content(), "127.0.0.1 localhost\noutside\n");
    assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
}

#[test]
fn shutdown_verifies_an_unexpected_unchanged_receipt_before_retry() {
    let peer = Peer::new();
    peer.add("receipt.test", 18134);
    let plan = peer.prepare(Action::Sync, None);
    peer.writer.commit(&peer.sites, &plan.id).unwrap();
    let wrong = peer.root.join("clear-unchanged");
    fs::write(&wrong, "").unwrap();
    assert_eq!(peer.writer.shutdown().unwrap_err().code, "hostsUnknown");
    assert!(peer.content().contains("receipt.test"));
    fs::remove_file(wrong).unwrap();
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.content(), "127.0.0.1 localhost\n");
}

#[test]
fn shutdown_recovers_a_lost_receipt_and_retries_only_dns() {
    let peer = Peer::new();
    peer.add("receipt.test", 18135);
    let plan = peer.prepare(Action::Sync, None);
    peer.writer.commit(&peer.sites, &plan.id).unwrap();
    fs::write(peer.root.join("drop-reply"), "").unwrap();
    assert_eq!(peer.writer.shutdown().unwrap_err().code, "hostsUnknown");
    assert_eq!(peer.content(), "127.0.0.1 localhost\n");
    fs::remove_file(peer.root.join("drop-reply")).unwrap();
    if cfg!(target_os = "macos") {
        let unavailable = peer.root.join("dns-fails");
        fs::write(&unavailable, "").unwrap();
        let error = peer.writer.shutdown().unwrap_err();
        assert_eq!(error.code, "dnsRefresh");
        assert_eq!(
            peer.writer.shutdown().unwrap_err().to_string(),
            error.to_string()
        );
        fs::remove_file(unavailable).unwrap();
    }
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
}

#[test]
fn shutdown_waits_out_unconfirmed_dispatch_and_keeps_the_enrolled_peer_identity() {
    for replace_peer in [false, true] {
        let mut peer = Peer::new();
        peer.add("scope.test", 18136);
        let plan = peer.prepare(Action::Sync, None);
        peer.writer.commit(&peer.sites, &plan.id).unwrap();
        let lost = peer.root.join("drop-before-clear");
        fs::write(&lost, "").unwrap();
        let error = peer.writer.shutdown().unwrap_err();
        assert_eq!(error.code, "hostsUnknown");
        fs::remove_file(lost).unwrap();
        assert_eq!(
            peer.writer.shutdown().unwrap_err().to_string(),
            error.to_string()
        );
        assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
        if replace_peer {
            peer.restart();
        }
        // The fixture closed without writing. Advance the local retry gate without sleeping.
        let mut state = peer.writer.state.lock().unwrap();
        let CleanupPhase::Unconfirmed { retry_after, .. } =
            &mut state.cleanup.as_mut().unwrap().phase
        else {
            panic!("expected deadline after lost reply")
        };
        *retry_after = Instant::now();
        drop(state);
        if replace_peer {
            assert_eq!(
                peer.writer.shutdown().unwrap_err().to_string(),
                error.to_string()
            );
            assert!(peer.content().contains("scope.test"));
            assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
        } else {
            peer.writer.shutdown().unwrap();
            assert_eq!(peer.content(), "127.0.0.1 localhost\n");
            assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 2);
        }
    }
}

#[test]
fn shutdown_does_not_clear_a_replacement_inode_after_an_unknown_receipt() {
    let peer = Peer::new();
    peer.add("identity.test", 18137);
    let plan = peer.prepare(Action::Sync, None);
    peer.writer.commit(&peer.sites, &plan.id).unwrap();
    fs::write(peer.root.join("drop-before-clear"), "").unwrap();
    assert_eq!(peer.writer.shutdown().unwrap_err().code, "hostsUnknown");
    let current = peer.content();
    let replacement = peer.root.join("replacement");
    fs::write(&replacement, &current).unwrap();
    fs::rename(replacement, &peer.writer.endpoint.target).unwrap();
    assert_eq!(peer.writer.shutdown().unwrap_err().code, "hostsChanged");
    assert_eq!(peer.content(), current);
    assert_eq!(peer.events().iter().filter(|op| *op == "clear").count(), 1);
}

#[cfg(target_os = "macos")]
#[test]
fn after_install_publishes_only_owned_hosts_without_consuming_an_editor_or_resolver_action() {
    let peer = Peer::new();
    peer.add("ready.test", 18193);
    let before = peer.content();
    let config = peer.root.join("site-network.json");
    let data = r#"{"enabled":true,"writeHosts":true,"ipv6":false}"#;
    fs::write(&config, data).unwrap();
    let ticket = peer.prepare(Action::Replace, Some("unrelated"));
    peer.writer.after_install(&peer.sites, true, None).unwrap();
    assert_eq!(peer.events(), ["sync", "dnsRefresh"]);
    assert!(peer.content().contains("127.0.0.1     ready.test"));
    assert!(!peer.content().contains("::1     ready.test"));
    assert!(peer.writer.cancel(&ticket.id).unwrap());
    assert_eq!(fs::read_to_string(config).unwrap(), data);
    peer.writer.after_install(&peer.sites, true, None).unwrap();
    assert_eq!(peer.events(), ["sync", "dnsRefresh", "sync"]);
    let expected = peer.content();
    let foreign = expected.replace("ready.test", "manual.test");
    fs::write(peer.root.join("hosts-fixture"), &foreign).unwrap();
    assert!(peer.writer.after_install(&peer.sites, false, None).is_err());
    assert_eq!(peer.content(), foreign);
    fs::write(peer.root.join("hosts-fixture"), &expected).unwrap();
    peer.writer.after_install(&peer.sites, false, None).unwrap();
    assert_eq!(peer.content(), before);
    assert_eq!(
        peer.events(),
        ["sync", "dnsRefresh", "sync", "clear", "dnsRefresh"]
    );
    peer.writer.shutdown().unwrap();
    assert_eq!(peer.content(), before);
}
