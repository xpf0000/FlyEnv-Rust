//! Destructive only inside the disposable RAM-backed Linux test guest. This
//! fixture will not run against a development machine or a real profile.
use super::*;
use flyenv_platform::helper::maintenance;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

#[test]
#[ignore = "requires the isolated, offline systemd guest with its disposable /etc/hosts"]
fn installed_linux_helper_site_sync_editor_and_shutdown() {
    let root = Path::new("/home/fly/Data");
    let initial = "127.0.0.1 localhost\n";
    let current = || fs::read_to_string("/etc/hosts").unwrap();
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    assert_eq!(current(), initial);
    assert!(!root.join("hosts/host.json").exists());
    assert!(!root.join("site-network.json").exists());
    maintenance::check().unwrap();
    let sites = Sites::open(root).unwrap();
    let other_dir = tempfile::tempdir().unwrap();
    let other = Sites::open(other_dir.path()).unwrap();
    let writer = Writer::new();
    assert!(writer.status(&sites).unwrap().available);
    assert!(!writer.status(&other).unwrap().available);
    assert!(!other.dns.after_helper(&other).unwrap());
    assert_eq!(current(), initial);
    let register = |name: &str| {
        fs::write(
            root.join("hosts/host.json"),
            serde_json::json!([{"id":1,"name":name}]).to_string(),
        )
        .unwrap()
    };
    register("local.test");
    assert!(sites.dns.after_helper(&sites).unwrap());
    let first = current();
    assert!(first.starts_with(initial));
    assert!(first.contains("127.0.0.1     local.test\n::1     local.test"));
    assert!(sites.dns.after_helper(&sites).unwrap());
    assert_eq!(current(), first);
    let manual = |action, content| {
        let digest = format!("{:x}", Sha256::digest(current().as_bytes()));
        writer
            .prepare(
                &sites,
                Prepare {
                    action,
                    digest,
                    content,
                },
            )
            .unwrap()
            .id
    };
    let stale = manual(Action::Sync, None);
    register("changed.test");
    assert!(writer.commit(&sites, &stale).is_err());
    assert_eq!(current(), first);
    let id = manual(Action::Sync, None);
    assert!(writer.commit(&sites, &id).unwrap().changed);
    assert!(writer.commit(&sites, &id).is_err());
    let second = current();
    assert!(second.contains("changed.test"));
    let foreign = second.replace("changed.test", "manual.test");
    let id = manual(Action::Replace, Some(foreign.clone()));
    assert!(writer.commit(&sites, &id).unwrap().changed);
    assert!(sites.dns.after_helper(&sites).is_err());
    assert_eq!(current(), foreign);
    let clear = manual(Action::Clear, None);
    assert!(writer.commit(&sites, &clear).unwrap().changed);
    assert_eq!(current(), initial);
    let options = root.join("site-network.json");
    let write = |write: bool| {
        fs::write(
            &options,
            serde_json::json!({"enabled":false,"writeHosts":write,"ipv6":false}).to_string(),
        )
        .unwrap()
    };
    write(true);
    assert!(sites.dns.after_helper(&sites).unwrap());
    assert!(current().contains("127.0.0.1     changed.test"));
    assert!(!current().contains("::1"));
    write(false);
    assert!(sites.dns.after_helper(&sites).unwrap());
    assert_eq!(current(), initial);
    write(true);
    assert!(sites.dns.after_helper(&sites).unwrap());
    writer.shutdown().unwrap();
    sites.dns.shutdown(&sites).unwrap();
    assert_eq!(current(), initial);
    // Both files were absent before this guest-only exercise. Leave the
    // enrolled root available for the separate application service tests.
    fs::remove_file(root.join("hosts/host.json")).unwrap();
    fs::remove_file(options).unwrap();
}
