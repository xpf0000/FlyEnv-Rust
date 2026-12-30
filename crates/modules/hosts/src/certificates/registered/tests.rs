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

#[cfg(target_os = "macos")]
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
    let old = leaf(&owner, &primary, &names, None, LeafProfile::Legacy).unwrap();
    assert!(!issuer_matches(&fs::read(&old.certificate).unwrap(), &pem));
    fs::copy(old.certificate, &draft.cert).unwrap();
    fs::copy(old.key, &draft.key).unwrap();
    // As in Sites::drop, a concurrent fork can briefly inherit this
    // fixture's open file description. Release our exclusive lease first.
    owner.lease.unlock().unwrap();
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
        // Only the default macOS filesystem folds case. Linux keeps
        // distinct directories. An exact duplicate is rejected on both.
        #[cfg(target_os = "macos")]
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
    let mut duplicate = rows.clone();
    duplicate[0]["id"] = json!(primary);
    fs::write(&file, serde_json::to_vec(&duplicate).unwrap()).unwrap();
    assert!(sites.registered_authority(&revision, &primary).is_err());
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
fn unchanged_automatic_site_does_not_arm_another_system_import() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let before = sites.list().unwrap();
    let draft = before
        .items
        .iter()
        .find(|site| site.id == primary)
        .unwrap()
        .draft
        .clone();
    let save = |revision: &str| {
        sites
            .save_with_entitlement(revision, Some(&primary), draft.clone(), || Ok(true), false)
            .unwrap()
    };
    let unchanged = save(&before.revision);
    assert_eq!(unchanged.automatic_leaf, None);
    fs::remove_file(&draft.key).unwrap();
    let repaired = save(&unchanged.revision);
    assert_eq!(repaired.automatic_leaf.as_ref(), Some(&primary));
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

#[test]
fn tomcat_trust_requires_its_own_committed_sni_pair_and_a_new_issuance() {
    let (_workspace, sites, web_id, _) = setup().unwrap();
    let original = sites.list().unwrap().revision;
    let draft = json!({"id":321,"type":"tomcat","name":"Sni.test","useSSL":true,
        "autoSSL":true,"ssl":{"cert":"","key":""},"alias":"legacy.other"});
    let attempt = sites.save_tomcat(
        &original,
        "add",
        draft.clone(),
        || Ok(true),
        |_| Ok(()),
        |_| Err(Error::new("fixture", "descriptor refused")),
    );
    assert!(attempt.is_err());
    assert_eq!(sites.list().unwrap().revision, original);
    let (revision, _, issued, _) = sites
        .save_tomcat(
            &original,
            "add",
            draft.clone(),
            || Ok(true),
            |_| Ok(()),
            |_| Ok(()),
        )
        .unwrap();
    assert!(issued);
    assert!(
        sites
            .registered_for(&revision, &web_id, LeafProfile::Tomcat)
            .is_err()
    );
    assert!(sites.registered_authority(&revision, "321").is_err());
    assert!(
        sites
            .registered_for(&original, "321", LeafProfile::Tomcat)
            .is_err()
    );
    let authority = sites
        .registered_for(&revision, "321", LeafProfile::Tomcat)
        .unwrap()
        .unwrap();
    assert_eq!(
        authority.fingerprint,
        sites.site_authority().unwrap().unwrap().fingerprint
    );
    let (same, _, issued, _) = sites
        .save_tomcat(
            &revision,
            "edit",
            draft.clone(),
            || Ok(true),
            |_| Ok(()),
            |_| Ok(()),
        )
        .unwrap();
    assert!(!issued);
    let key = sites.tomcat_rows().unwrap().1.rows[0]["ssl"]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    fs::remove_file(key).unwrap();
    assert!(
        sites
            .registered_for(&same, "321", LeafProfile::Tomcat)
            .is_err()
    );
    let (renewed, _, issued, _) = sites
        .save_tomcat(&same, "edit", draft, || Ok(true), |_| Ok(()), |_| Ok(()))
        .unwrap();
    assert!(issued);
    assert!(
        sites
            .registered_for(&renewed, "321", LeafProfile::Tomcat)
            .unwrap()
            .is_some()
    );
}

#[test]
fn tomcat_sibling_repairs_follow_the_deployment_transaction() {
    let (_workspace, sites, _, _) = setup().unwrap();
    let original = sites.list().unwrap().revision;
    let auto = json!({"id":80,"type":"tomcat","name":"sni.test","useSSL":true,"autoSSL":true,"ssl":{"cert":"","key":"","extension":{"preserved":true}}});
    let manual = json!({"id":81,"type":"tomcat","name":"manual.test","useSSL":true,"autoSSL":false,"ssl":{"cert":"unseen.crt","key":"unseen.key"}});
    let (saved, _, _, _) = sites
        .save_tomcat(&original, "add", auto, || Ok(true), |_| Ok(()), |_| Ok(()))
        .unwrap();
    let leaf = |rows: &[Value]| -> PathBuf {
        let active = rows.iter().find(|row| row["id"] == 80).unwrap();
        PathBuf::from(active["ssl"]["key"].as_str().unwrap())
    };
    let missing = leaf(&sites.tomcat_rows().unwrap().1.rows);
    fs::remove_file(&missing).unwrap();
    let mut attempted = PathBuf::new();
    let failure = sites.save_tomcat(
        &saved,
        "add",
        manual.clone(),
        || Ok(true),
        |_| Ok(()),
        |listing| {
            attempted = leaf(&listing.rows);
            assert_ne!(attempted, missing);
            assert!(attempted.is_file());
            Err(Error::new("fixture", "descriptor refused"))
        },
    );
    assert!(failure.is_err());
    assert!(!attempted.exists());
    assert_eq!(sites.tomcat_rows().unwrap().0, saved);
    let (revision, _, issued, repaired) = sites
        .save_tomcat(
            &saved,
            "add",
            manual.clone(),
            || Ok(true),
            |_| Ok(()),
            |_| Ok(()),
        )
        .unwrap();
    assert!(
        !issued,
        "a repaired sibling must not authorize trust for the edited manual row"
    );
    assert_eq!(repaired, Some(80));
    let kept = sites.tomcat_rows().unwrap().1.rows;
    assert_eq!(
        kept.iter().find(|row| row["id"] == 81).unwrap()["ssl"],
        manual["ssl"]
    );
    assert_eq!(
        kept.iter().find(|row| row["id"] == 80).unwrap()["ssl"]["extension"]["preserved"],
        true
    );
    let new = leaf(&kept);
    assert!(new.is_file());
    assert_ne!(new, missing);
    assert!(
        sites
            .registered_for(&revision, "80", LeafProfile::Tomcat)
            .unwrap()
            .is_some()
    );
}

#[test]
fn failed_deployment_drops_only_the_new_automatic_pair() {
    let (_workspace, sites, _, _) = setup().unwrap();
    let original = sites.list().unwrap().revision;
    let auto = json!({"id":80,"type":"tomcat","name":"recover.test","useSSL":true,"autoSSL":true,"ssl":{"cert":"","key":"","extension":{"preserved":true}}});
    let (revision, _, _, _) = sites
        .save_tomcat(&original, "add", auto, || Ok(true), |_| Ok(()), |_| Ok(()))
        .unwrap();
    let key = |rows: &[Value]| PathBuf::from(rows[0]["ssl"]["key"].as_str().unwrap());
    let old = key(&sites.tomcat_rows().unwrap().1.rows);
    fs::remove_file(&old).unwrap();
    let mut staged = PathBuf::new();
    assert!(
        sites
            .deploy_tomcat(|rows| {
                staged = key(&rows);
                assert!(staged.is_file());
                Err(Error::new("fixture", "XML rejected"))
            })
            .is_err()
    );
    assert!(!staged.exists());
    assert!(old.with_file_name("site.crt").is_file());
    assert_eq!(sites.tomcat_rows().unwrap().0, revision);
    let receipt = sites.deploy_tomcat(|_| Ok(())).unwrap();
    let repaired = sites.tomcat_rows().unwrap();
    assert_eq!(receipt, Some((repaired.0.clone(), 80)));
    assert_ne!(repaired.0, revision);
    assert_eq!(repaired.1.rows[0]["ssl"]["extension"]["preserved"], true);
    let live = key(&repaired.1.rows);
    assert!(live.is_file() && live != old);
    sites
        .deploy_tomcat(|rows| {
            assert_eq!(key(&rows), live);
            Ok(())
        })
        .unwrap();
    assert_eq!(sites.tomcat_rows().unwrap().0, repaired.0);
}

#[test]
fn committed_web_removal_releases_only_the_unreferenced_owned_leaf() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let list = sites.list().unwrap();
    let root = sites.site_authority().unwrap().unwrap();
    let main = &list.items[1].draft;
    let marker = main.cert.with_file_name("certificate.json");
    let keep = main.cert.with_file_name("user.txt");
    fs::write(&keep, "keep").unwrap();
    assert!(sites.remove("stale", &primary).is_err());
    assert!(marker.is_file() && main.key.is_file() && main.cert.is_file());
    let mut result = sites.remove(&list.revision, &primary).unwrap();
    assert!(main.cert.is_file() && main.key.is_file());
    sites.release_applied_leaf(&mut result);
    assert!(result.apply_error.is_none(), "{:?}", result.apply_error);
    assert!(!main.key.exists() && !main.cert.exists() && !marker.exists());
    assert!(root.certificate.is_file() && root.certificate.with_extension("key").is_file());
    assert_eq!(fs::read(keep).unwrap(), b"keep");
    assert!(list.items[0].draft.cert.is_file() && list.items[0].draft.key.is_file());
}

#[test]
fn web_removal_preserves_shared_modified_and_linked_credentials() {
    for mode in ["shared", "marker", "key", "hardlink", "alias"] {
        let (_workspace, sites, primary, _) = setup().unwrap();
        let list = sites.list().unwrap();
        let main = &list.items[1].draft;
        let marker = main.cert.with_file_name("certificate.json");
        let file = sites.application_root().join("hosts/host.json");
        let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        match mode {
            "shared" => rows[0]["ssl"]["cert"] = json!(main.cert),
            "marker" => fs::write(&marker, "user-owned").unwrap(),
            "key" => fs::copy(&list.items[0].draft.key, &main.key)
                .map(drop)
                .unwrap(),
            "hardlink" => fs::hard_link(&marker, marker.with_extension("backup")).unwrap(),
            _ => {
                let alias = marker.with_file_name("alternate.pem");
                symlink(&main.cert, &alias).unwrap();
                rows[0]["ssl"]["cert"] = json!(alias);
            }
        }
        fs::write(file, serde_json::to_vec(&rows).unwrap()).unwrap();
        let mut saved = sites
            .remove(&sites.list().unwrap().revision, &primary)
            .unwrap();
        sites.release_applied_leaf(&mut saved);
        assert!(
            marker.is_file() && main.key.is_file() && main.cert.is_file(),
            "{mode}"
        );
    }
}

#[test]
fn certificate_rebuild_retires_the_old_generation_only_after_a_successful_commit() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let list = sites.list().unwrap();
    let previous = &list.items[1].draft;
    let mut draft = previous.clone();
    draft.name = "renamed.test".to_string();
    let save = |rev: &str| {
        sites.save_with_entitlement(rev, Some(&primary), draft.clone(), || Ok(true), false)
    };
    assert!(save("stale").is_err());
    assert!(previous.cert.exists() && previous.key.exists());
    let mut saved = save(&list.revision).unwrap();
    assert!(previous.cert.is_file() && previous.key.is_file());
    sites.release_applied_leaf(&mut saved);
    let next = &saved.items.iter().find(|s| s.id == primary).unwrap().draft;
    assert_ne!(next.cert, previous.cert);
    assert!(!previous.cert.exists() && !previous.key.exists());
    assert!(next.cert.exists() && next.key.exists());
    assert!(
        sites
            .registered_authority(&saved.revision, &primary)
            .unwrap()
            .is_some()
    );
}

#[test]
fn failed_apply_preserves_the_last_running_web_credentials() {
    let (_workspace, sites, primary, _) = setup().unwrap();
    let list = sites.list().unwrap();
    let previous = &list.items[1].draft;
    let mut removed = sites.remove(&list.revision, &primary).unwrap();
    removed.apply_error = Some("old plan still serving".into());
    sites.release_applied_leaf(&mut removed);
    assert!(previous.cert.is_file() && previous.key.is_file());
}

#[test]
fn intervening_registration_invalidates_an_earlier_cleanup() {
    let (_workspace, sites, primary, child) = setup().unwrap();
    let list = sites.list().unwrap();
    let previous = &list.items[1].draft;
    let mut removed = sites.remove(&list.revision, &primary).unwrap();
    sites.remove(&removed.revision, &child).unwrap();
    sites.release_applied_leaf(&mut removed);
    assert!(previous.cert.is_file() && previous.key.is_file());
}
