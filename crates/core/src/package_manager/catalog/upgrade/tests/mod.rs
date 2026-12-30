use super::*;
use serde_json::json;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

mod dependencies;

fn info() -> Value {
    json!({
        "name":"php","tap":"homebrew/core","full_name":"php",
        "versions":{"stable":"8.5.12"},"revision":1,"outdated":true,
        "installed":[{"version":"8.5.7"},{"version":"8.4.1"}],"dependencies":[]
    })
}

fn fixture() -> (tempfile::TempDir, Identity) {
    let root = tempfile::tempdir().unwrap();
    let prefix = root.path().canonicalize().unwrap();
    let identity = Identity {
        cellar: prefix.join("Cellar"),
        bin: prefix.join("bin/brew"),
        prefix,
        arch: if cfg!(target_arch = "x86_64") {
            "x86_64"
        } else {
            "arm64"
        }
        .into(),
    };
    for version in ["8.4.1", "8.5.7"] {
        let keg = identity.cellar.join("php").join(version);
        fs::create_dir_all(&keg).unwrap();
        fs::write(
            keg.join("INSTALL_RECEIPT.json"),
            json!({"source":{"tap":"homebrew/core"},"arch":identity.arch}).to_string(),
        )
        .unwrap();
    }
    (root, identity)
}

fn row(identity: &Identity, item: &Value) -> Snapshot {
    inspect::formula(
        identity,
        "homebrew/core/php",
        item,
        &[json!({"name":"php"})],
    )
    .unwrap()
}

#[test]
fn validates_formula_parts_before_constructing_paths_or_arguments() {
    for bad in [
        "",
        "../../lib",
        ".",
        "foo/.",
        "-v",
        "--help",
        "foo/bar/baz/extra",
        "a//b",
        "php@@8",
        "php@",
        "php@8.5\n",
        "php; true",
    ] {
        assert!(formula_name(bad).is_err(), "{bad}");
    }
    for valid in ["foo/tap/php@8.4", "foo/php", "libxml2", "gcc@13", "c++"] {
        assert!(formula_name(valid).is_ok(), "{valid}");
    }
    assert!(snapshot(Path::new("brew"), "php").is_err());
}

#[test]
fn revision_and_reason_precedence_follow_both_metadata_sources() {
    let (_root, id) = fixture();
    let mut item = info();
    let current = row(&id, &item);
    assert_eq!(current.available_version, "8.5.12_1");
    assert_eq!(current.installed_versions, ["8.4.1", "8.5.7"]);
    assert_eq!(current.kegs.len(), 2);
    assert!(current.eligible);
    assert_eq!(
        inspect::formula(&id, &current.formula, &item, &[])
            .unwrap()
            .reason
            .as_deref(),
        Some("latest")
    );
    assert!(inspect::formula(&id, "acme/versions/php", &item, &[]).is_err());
    item["revision"] = json!(0);
    item["outdated"] = json!(false);
    assert_eq!(row(&id, &item).available_version, "8.5.12");
    assert_eq!(row(&id, &item).reason.as_deref(), Some("latest"));
    item["disabled"] = json!(true);
    assert_eq!(row(&id, &item).reason.as_deref(), Some("disabled"));
    item["pinned"] = json!(true);
    assert_eq!(row(&id, &item).reason.as_deref(), Some("pinned"));
    item["versions"]["stable"] = json!("");
    assert_eq!(row(&id, &item).reason.as_deref(), Some("identity"));
    item["name"] = json!("../php");
    assert!(inspect::formula(&id, &current.formula, &item, &[]).is_err());
}

#[test]
fn every_real_keg_and_receipt_contributes_to_identity() {
    let (_root, id) = fixture();
    let item = info();
    let before = row(&id, &item);
    let old = &before.kegs[0];
    let receipt = old.join("INSTALL_RECEIPT.json");
    let check = || row(&id, &item);
    for value in [
        json!({"source":{"tap":"homebrew/core"},"arch":"different"}),
        json!({"source":{"tap":"foreign/tap"}}),
        json!({}),
    ] {
        fs::write(&receipt, value.to_string()).unwrap();
        assert_eq!(check().reason.as_deref(), Some("identity"));
    }
    fs::write(
        &receipt,
        json!({"source":{"tap":"homebrew/core"},"arch":id.arch,"time":2}).to_string(),
    )
    .unwrap();
    assert!(check().eligible);
    assert_ne!(check().fingerprint, before.fingerprint);
    let outside = id.prefix.join("outside");
    fs::rename(old, &outside).unwrap();
    assert!(!check().eligible);
    symlink(outside, old).unwrap();
    assert!(!check().eligible);
    fs::remove_file(old).unwrap();
    symlink(&before.kegs[1], old).unwrap();
    assert!(!check().eligible);
}

fn fake(id: &Identity) {
    let path = id.prefix.join("repo-brew");
    fs::write(&path,r#"#!/bin/sh
set -eu
root=${0%/bin/brew}
[ "$root" != "$0" ] || exit 8
[ "$HOMEBREW_NO_AUTO_UPDATE:$HOMEBREW_NO_ASK:$HOMEBREW_NO_INSTALL_CLEANUP:$HOMEBREW_NO_ANALYTICS" = 1:1:1:1 ] || exit 8
printf '%s\n' "$*" >> "$root/calls"
if [ -f "$root/check-network" ]; then
    [ "$https_proxy" = "http://proxy.invalid:2345" ] && [ "$HOMEBREW_API_DOMAIN" = "https://mirror.invalid/api" ] || exit 11
fi
case "$*" in
 --prefix) echo "$root";;
 --cellar) echo "$root/Cellar";;
 'info --json=v2 --installed --formula') /bin/cat "$root/installed";;
 'info --json=v2 --formula homebrew/core/php') /bin/cat "$root/info";;
 'outdated --json=v2 --formula homebrew/core/php') echo '{"formulae":[{"name":"php"}]}'; exit 1;;
 'info --json=v2 --formula homebrew/core/wrong') /bin/cat "$root/info";;
 'info --json=v2 --formula homebrew/core/empty') echo '{"formulae":[]}';;
 'info --json=v2 --formula homebrew/core/broken') echo '{bad';;
 'info --json=v2 --formula homebrew/core/error') /bin/cat "$root/info"; exit 1;;
 'info --json=v2 --formula pkg-config') /bin/cat "$root/extra";;
 'outdated --json=v2 --formula homebrew/core/deadline') echo '{"formulae":[]}'; /bin/sleep 5; exit 1;;
 'outdated --json=v2 --formula homebrew/core/badstatus') echo '{"formulae":[]}'; exit 2;;
 'outdated --json=v2 --formula homebrew/core/invalid') echo '{"formulae":'; exit 1;;
 'outdated --json=v2 --formula homebrew/core/'*) echo '{"formulae":[]}';;
 *) exit 9;;
esac
"#).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    fs::create_dir_all(id.prefix.join("bin")).unwrap();
    symlink(path, &id.bin).unwrap();
    data(id, "info", info());
    data(id, "installed", info());
}

fn data(id: &Identity, key: &str, metadata: Value) {
    fs::write(
        id.prefix.join(key),
        json!({"formulae":[metadata]}).to_string(),
    )
    .unwrap();
}

#[test]
fn package_profile_reaches_both_parallel_installation_and_upgrade_queries() {
    let (_root, id) = fixture();
    fake(&id);
    fs::write(id.prefix.join("check-network"), "").unwrap();
    let profile = crate::download::NetworkProfile::default();
    profile.set_proxy(vec![(
        "https_proxy".into(),
        "http://proxy.invalid:2345".into(),
    )]);
    profile.set_brew_source(
        &[(
            "HOMEBREW_API_DOMAIN".into(),
            "https://mirror.invalid/api".into(),
        )]
        .into(),
    );
    profile.run(|| {
        let install = installation::identify(&id.bin);
        let entry = read_one(&id, "homebrew/core/php", None);
        assert!(
            install.is_ok() && entry.is_ok(),
            "prefix {:?}, info {:?}",
            install.err(),
            entry.err()
        );
    });
    assert!(!crate::download::package_environment(PackageSource::Port).contains_key("https_proxy"));
    let calls = fs::read_to_string(id.prefix.join("calls")).unwrap();
    for arg in ["--prefix", "--cellar", "info --json", "outdated --json"] {
        assert!(calls.contains(arg), "{arg}");
    }
}

#[test]
fn individual_failures_keep_the_good_row_and_installed_only_skips_unrelated_queries() {
    let (_root, id) = fixture();
    fake(&id);
    let names = ["wrong", "php", "empty", "broken", "error", "php"].map(String::from);
    let rows = catalog(&id.bin, &names, Scope::Requested).unwrap();
    assert_eq!(rows.rows, [row(&id, &info())]);
    assert_eq!(rows.failures.len(), 4);
    assert_eq!(rows.failures[0].formula, "homebrew/core/wrong");
    assert!(rows.failures[3].error.contains("managerFailed"));
    let partial = catalog(&id.bin, &names[..1], Scope::Requested).unwrap();
    assert_eq!(partial.failures.len(), 1);
    assert!(partial.rows.is_empty());
    let calls = id.prefix.join("calls");
    fs::write(&calls, "").unwrap();
    let only = catalog(&id.bin, &names, Scope::InstalledOnly).unwrap();
    assert_eq!(only.rows, rows.rows);
    assert!(only.failures.is_empty());
    assert!(!fs::read_to_string(calls).unwrap().contains("wrong"));
}

#[test]
fn manual_cleanup_uses_base_evidence_while_preview_requires_installed_impact() {
    let (_root, id) = fixture();
    fake(&id);
    let mut selected = info();
    selected["pinned"] = json!(true);
    data(&id, "info", selected.clone());
    assert_eq!(snapshot(&id.bin, "php").unwrap(), row(&id, &selected));
    assert!(
        !fs::read_to_string(id.prefix.join("calls"))
            .unwrap()
            .contains("--installed")
    );
    assert!(inspect_upgrade(&id.bin, "php").is_err());
    selected["pinned"] = json!(false);
    selected["build_dependencies"] = json!(["pkg-config"]);
    data(&id, "info", selected.clone());
    data(&id, "installed", selected);
    assert!(inspect_upgrade(&id.bin, "php").is_err());
    data(
        &id,
        "extra",
        json!({"name":"pkgconf","full_name":"pkgconf","aliases":["pkg-config"],"installed":[],"dependencies":[]}),
    );
    let preview = inspect_upgrade(&id.bin, "php").unwrap();
    assert_eq!(
        preview.affected_racks,
        [id.cellar.join("php"), id.cellar.join("pkgconf")]
    );
    assert_ne!(
        snapshot(&id.bin, "php").unwrap().fingerprint,
        preview.fingerprint
    );
    fs::remove_file(id.cellar.join("php/8.5.7/INSTALL_RECEIPT.json")).unwrap();
    assert!(snapshot(&id.bin, "php").is_err());
}

#[test]
fn partial_timeout_json_and_non_outdated_statuses_do_not_count_as_success() {
    let (_root, id) = fixture();
    fake(&id);
    let reader = Reader {
        bin: &id.bin,
        deadline: Instant::now() + Duration::from_millis(150),
        notices: Default::default(),
    };
    assert_eq!(
        reader
            .read(&[
                "outdated",
                "--json=v2",
                "--formula",
                "homebrew/core/deadline"
            ])
            .unwrap_err()
            .code,
        "managerTimeout"
    );
    for name in ["homebrew/core/badstatus", "homebrew/core/invalid"] {
        assert!(query(&id.bin, &["outdated", "--json=v2", "--formula", name]).is_err());
    }
}

#[test]
fn third_party_tap_must_match_each_receipt_even_when_the_short_name_is_outdated() {
    let (_root, id) = fixture();
    let mut item = info();
    item["full_name"] = json!("vendor/versions/php");
    item["tap"] = json!("vendor/versions");
    let inspect =
        || inspect::formula(&id, "vendor/versions/php", &item, &[json!({"name":"php"})]).unwrap();
    assert!(!inspect().eligible);
    for keg in inspect().kegs {
        fs::write(
            keg.join("INSTALL_RECEIPT.json"),
            r#"{"source":{"tap":"vendor/versions"}}"#,
        )
        .unwrap();
    }
    assert!(inspect().eligible);
    let current = inspect::formula(
        &id,
        "vendor/versions/php",
        &item,
        &[json!({"name":"homebrew/core/php"})],
    )
    .unwrap();
    assert_eq!(current.reason.as_deref(), Some("latest"));
}

#[test]
fn exact_keg_overrides_outdated_but_revision_is_an_update() {
    let (_root, id) = fixture();
    let mut item = info();
    item["versions"]["stable"] = json!("8.5.7");
    assert!(row(&id, &item).eligible);
    item["revision"] = json!(0);
    let current = row(&id, &item);
    assert!(!current.eligible && !current.outdated);
    assert_eq!(current.reason.as_deref(), Some("latest"));
    require_multiple(current).unwrap();
}
