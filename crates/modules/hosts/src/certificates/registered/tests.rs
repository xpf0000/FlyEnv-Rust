use super::*;
use crate::Sites;
use serde_json::{Value, json};
use std::os::unix::fs::symlink;

fn setup() -> std::result::Result<(TempDir, Sites, String, String), Box<dyn std::error::Error>> {
    let workspace = tempfile::tempdir()?;
    let root = workspace.path().canonicalize()?;
    let project = root.join("project");
    fs::create_dir_all(project.join("api"))?;
    let draft = serde_json::from_value(json!({
        "name": "primary.test", "alias": "alias.test second.test", "root": project,
        "httpPort": 18080, "httpsPort": 18443, "useSsl": true, "autoSsl": true,
        "cert": "", "key": "", "phpBin": null
    }))?;
    let sites = Sites::open(&root)?;
    let before = sites.list()?;
    let saved = sites.save_with_entitlement(&before.revision, None, draft, || Ok(false), true)?;
    assert_eq!(saved.items[0].draft.name, "api.primary.test");
    assert_eq!(saved.items[1].draft.name, "primary.test");
    assert_eq!(saved.automatic_leaf.as_ref(), Some(&saved.items[1].id));
    Ok((
        workspace,
        sites,
        saved.items[1].id.clone(),
        saved.items[0].id.clone(),
    ))
}

#[test]
fn managed_web_save_updates_a_legacy_leaf_once_without_changing_the_root() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let list = sites.list().unwrap();
    let draft = list.items[1].draft.clone();
    let names: Vec<_> = draft
        .names()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let root = sites.site_authority().unwrap().unwrap();
    let pem = fs::read(&root.certificate).unwrap();
    assert!(issuer_matches(&fs::read(&draft.cert).unwrap(), &pem));
    assert!(
        flyenv_platform::elevation::trust::check_unconfigured(
            &sites
                .registered_authority(&list.revision, &primary)
                .unwrap()
                .unwrap()
                .der
        )
        .is_ok()
    );
    // Build an old-format leaf with the real root. Only its lack of AKI
    // distinguishes it from a reusable Web leaf.
    let home = sites.application_root().to_owned();
    drop(sites);
    let owner = ManagedDirectory::open(&home, "hosts").unwrap();
    let old = leaf(&owner, &primary, &names, None, LeafProfile::Tomcat).unwrap();
    assert!(!issuer_matches(&fs::read(&old.certificate).unwrap(), &pem));
    fs::copy(old.certificate, &draft.cert).unwrap();
    fs::copy(old.key, &draft.key).unwrap();
    drop(owner);
    let sites = Sites::open(&home).unwrap();
    let label = serde_json::to_vec(&(&root.fingerprint, &names)).unwrap();
    assert!(unchanged_leaf(
        draft.cert.parent().unwrap(),
        &label,
        root.certificate.to_str().unwrap()
    ));
    let save = |rev: &str, draft| {
        sites
            .save_with_entitlement(rev, Some(&primary), draft, || Ok(true), false)
            .unwrap()
    };
    let upgraded = save(&list.revision, draft.clone());
    let changed = upgraded.items.iter().find(|s| s.id == primary).unwrap();
    assert_ne!(changed.draft.cert, draft.cert);
    assert!(issuer_matches(
        &fs::read(&changed.draft.cert).unwrap(),
        &pem
    ));
    let saved = save(&upgraded.revision, changed.draft.clone());
    assert_eq!(
        saved
            .items
            .iter()
            .find(|s| s.id == primary)
            .unwrap()
            .draft
            .cert,
        changed.draft.cert
    );
    assert_eq!(fs::read(root.certificate).unwrap(), pem);
    assert_eq!(saved.items[0].draft.cert, list.items[0].draft.cert);
}

#[test]
fn only_committed_automatic_sites_identify_a_local_authority() {
    let (_workspace, sites, primary, child) = setup().unwrap();
    let file = sites.application_root().join("hosts/host.json");
    let initial = fs::read(&file).unwrap();
    let root = sites.site_authority().unwrap().unwrap();
    let revision = sites.list().unwrap().revision;
    for id in [&primary, &child] {
        let verified = sites.registered_authority(&revision, id).unwrap().unwrap();
        assert_eq!(verified.fingerprint, root.fingerprint);
        assert_eq!(
            verified.fingerprint,
            format!("{:x}", Sha256::digest(&verified.der))
        );
    }
    assert!(sites.registered_authority("stale", &primary).is_err());
    assert!(
        sites
            .registered_authority(&revision, "../certificates")
            .is_err()
    );
    assert_eq!(fs::read(&file).unwrap(), initial);
    let rows: Vec<Value> = serde_json::from_slice(&initial).unwrap();
    for (field, value) in [
        ("autoSSL", json!(false)),
        ("useSSL", json!(false)),
        ("legacyReview", json!(true)),
        ("ssl", rows[0]["ssl"].clone()),
        (
            "ssl",
            json!({"cert":root.certificate,"key":"not-a-private-key"}),
        ),
    ] {
        let mut changed = rows.clone();
        changed[1][field] = value;
        fs::write(&file, serde_json::to_vec(&changed).unwrap()).unwrap();
        let revision = sites.list().unwrap().revision;
        assert!(
            sites
                .registered_authority(&revision, &primary)
                .unwrap()
                .is_none(),
            "{field}"
        );
    }
    for (index, field, value) in [
        (1, "type", json!("tomcat")),
        (0, "id", json!(primary.to_uppercase())),
    ] {
        let mut changed = rows.clone();
        changed[index][field] = value;
        fs::write(&file, serde_json::to_vec(&changed).unwrap()).unwrap();
        let revision = sites.list().unwrap().revision;
        assert!(
            sites.registered_authority(&revision, &primary).is_err(),
            "{field}"
        );
    }
    fs::remove_file(&file).unwrap();
    assert!(sites.registered_authority(&revision, &primary).is_err());
    assert!(!file.exists());
}

#[test]
fn verify_the_actual_chain_names_and_keys_even_with_a_matching_marker() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let list = sites.list().unwrap();
    let main = &list.items[1].draft;
    let other = &list.items[0].draft;
    let root = sites.site_authority().unwrap().unwrap();
    let root_key = root.certificate.with_extension("key");
    let marker = main.cert.with_file_name("certificate.json");
    let check = || sites.registered_authority(&list.revision, &primary);
    let old_cert = fs::read(&main.cert).unwrap();
    let old_key = fs::read(&main.key).unwrap();
    fs::copy(&other.cert, &main.cert).unwrap();
    assert!(check().is_err(), "leaf and saved private key differ");
    fs::copy(&other.key, &main.key).unwrap();
    assert!(
        check().is_err(),
        "sibling leaf and key do not cover the main site"
    );
    fs::write(&main.cert, old_cert).unwrap();
    fs::write(&main.key, old_key).unwrap();
    for path in [&root_key, &root.certificate, &marker, &main.cert, &main.key] {
        let hold = path.with_extension("held");
        fs::rename(path, &hold).unwrap();
        assert!(check().is_err());
        symlink(&hold, path).unwrap();
        assert!(check().is_err(), "symlink: {path:?}");
        fs::remove_file(path).unwrap();
        fs::hard_link(&hold, path).unwrap();
        assert!(check().is_err(), "hard link: {path:?}");
        fs::remove_file(path).unwrap();
        fs::rename(hold, path).unwrap();
    }
    assert!(check().unwrap().is_some());
    let old_root_key = fs::read(&root_key).unwrap();
    fs::copy(&main.key, &root_key).unwrap();
    assert!(check().is_err(), "mismatching CA key");
    fs::write(&root_key, old_root_key).unwrap();
    let (_other, foreign, _, _) = setup().unwrap();
    let replacement = foreign.site_authority().unwrap().unwrap();
    fs::copy(&replacement.certificate, &root.certificate).unwrap();
    fs::copy(replacement.certificate.with_extension("key"), &root_key).unwrap();
    let mut label: Value = serde_json::from_slice(&fs::read(&marker).unwrap()).unwrap();
    label[0] = json!(replacement.fingerprint);
    fs::write(marker, serde_json::to_vec(&label).unwrap()).unwrap();
    assert!(
        check().is_err(),
        "another same-name CA did not sign this leaf"
    );
}

#[test]
fn an_external_parent_does_not_nominate_a_root_but_a_new_managed_child_can() {
    let (_workspace, sites, primary, existing) = setup().unwrap();
    let registry = sites.application_root().join("hosts/host.json");
    let before = sites.list().unwrap();
    let old = &before.items[1].draft;
    let external = sites.application_root().join("external.crt");
    let key = external.with_extension("key");
    fs::copy(&old.cert, &external).unwrap();
    fs::copy(&old.key, &key).unwrap();
    let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&registry).unwrap()).unwrap();
    rows[1]["ssl"] = json!({"cert": external, "key": key});
    fs::write(&registry, serde_json::to_vec(&rows).unwrap()).unwrap();
    let park = || {
        let current = sites.list().unwrap();
        let parent = current.items.iter().find(|v| v.id == primary).unwrap();
        sites
            .save_with_entitlement(
                &current.revision,
                Some(&primary),
                parent.draft.clone(),
                || Ok(true),
                true,
            )
            .unwrap()
    };
    let retained = park();
    assert_eq!(
        retained.automatic_leaf, None,
        "unrelated child must not select a CA"
    );
    assert!(
        sites
            .registered_authority(&retained.revision, &primary)
            .unwrap()
            .is_none()
    );
    fs::create_dir(old.root.join("next")).unwrap();
    let parked = park();
    let id = parked.automatic_leaf.as_ref().unwrap();
    assert_ne!(id, &existing);
    assert_eq!(parked.items[0].id, *id);
    assert_eq!(parked.items[0].draft.name, "next.primary.test");
    assert_eq!(parked.items[2].draft.cert, external);
    assert!(
        sites
            .registered_authority(&parked.revision, id)
            .unwrap()
            .is_some()
    );
    assert_eq!(park().automatic_leaf, None);
}
