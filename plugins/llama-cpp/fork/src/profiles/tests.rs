use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::{Arc, Barrier},
};

fn file(name: &str, directory: &Path) -> LocalModel {
    LocalModel {
        repo_id: "org/test".into(),
        revision: "main".into(),
        resolved_revision: None,
        path: name.into(),
        size: 128,
        sha256: None,
        license: None,
        download_url: String::new(),
        local_path: directory.join(name),
        managed_root: directory.to_owned(),
        mtime_ms: Some(1200.0),
        downloaded_at: 0.0,
        description: None,
        standalone: !name.starts_with("mmproj"),
    }
}

#[test]
fn migration_preserves_legacy_selection_and_keeps_profiles_independent() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let a = file("z.gguf", temp.path());
    let b = file("b.gguf", temp.path());
    let third = file("a.gguf", temp.path());
    let projector = file("mmproj.gguf", temp.path());
    let legacy = json!({
        "profile": { "host": "127.0.0.1", "port": 9000, "contextSize": 4096,
            "threads": 6, "backend": "metal", "gpuLayers": 8, "gpuDevice": "0" },
        "selectedModel": b
    });
    let repo = Profiles::new(temp.path())?;
    let initial = repo.load_legacy(
        &[a.clone(), b.clone(), third.clone(), projector.clone()],
        &legacy,
    )?;
    assert_eq!(initial["schemaVersion"], 2);
    assert_eq!(initial["service"]["port"], 9000);
    assert_eq!(initial["initialBase"]["contextSize"], 4096);
    assert_eq!(initial["selectedModelKey"], b.key());
    assert_eq!(initial["modelProfiles"][a.key()]["base"]["threads"], 6);
    assert_eq!(
        initial["modelProfiles"][a.key()]["backendOverrides"]["metal"]["gpuDevice"],
        "0"
    );
    assert_eq!(
        initial["modelProfiles"][a.key()]["fingerprint"]["mtimeMs"],
        1200.0
    );
    assert!(initial["modelProfiles"].get(projector.key()).is_none());
    assert_eq!(
        repo.ensure_profile(&projector).unwrap_err().code,
        "invalidModel"
    );
    assert_eq!(legacy["profile"]["port"], 9000);

    let reopened = Profiles::new(temp.path())?;
    assert_eq!(reopened.load(&[])?, initial);
    assert_eq!(
        reopened.remove_profile(&b.key())?["selectedModelKey"],
        a.key()
    );
    assert_eq!(
        reopened.remove_profile(&a.key())?["selectedModelKey"],
        third.key()
    );
    assert!(
        reopened
            .remove_profile(&third.key())?
            .get("selectedModelKey")
            .is_none()
    );
    Ok(())
}

#[test]
fn concurrent_sibling_edits_survive_and_stale_drafts_cannot_resurrect_removed_profiles()
-> Result<()> {
    let temp = tempfile::tempdir()?;
    let a = file("a.gguf", temp.path());
    let b = file("b.gguf", temp.path());
    let repo = Arc::new(Profiles::new(temp.path())?);
    let start = repo.load(&[a.clone(), b.clone()])?;
    repo.select_model(&a.key())?;
    let mut a_draft = start["modelProfiles"][a.key()].clone();
    let mut b_draft = start["modelProfiles"][b.key()].clone();
    a_draft["base"]["contextSize"] = json!(0);
    a_draft["performance"]["contextShift"] = json!(false);
    b_draft["sampling"]["seed"] = json!(-1);
    let sync = Barrier::new(2);
    std::thread::scope(|scope| {
        let update = scope.spawn(|| {
            sync.wait();
            repo.commit_profile(a_draft.clone(), 0).unwrap();
        });
        sync.wait();
        repo.commit_profile(b_draft, 0).unwrap();
        update.join().unwrap();
    });
    let saved = repo.load(&[])?;
    assert_eq!(saved["modelProfiles"][a.key()]["base"]["contextSize"], 0);
    assert_eq!(
        saved["modelProfiles"][a.key()]["performance"]["contextShift"],
        false
    );
    assert_eq!(saved["modelProfiles"][b.key()]["sampling"]["seed"], -1);
    assert_eq!(
        repo.commit_profile(a_draft.clone(), 0).unwrap_err().code,
        "staleSettings"
    );
    let old = saved["modelProfiles"][a.key()].clone();
    repo.remove_profile(&a.key())?;
    assert!(repo.commit_profile(old.clone(), 1).is_err());
    repo.ensure_profile(&a)?;
    assert!(repo.commit_profile(old, 1).is_err());
    assert_eq!(repo.load(&[])?["selectedModelKey"], b.key());
    Ok(())
}

#[test]
fn corrupt_v2_and_failed_writes_keep_previous_values() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join(FILE);
    fs::write(&path, r#"{"schemaVersion":2,"revision":0}"#)?;
    let repo = Profiles::new(temp.path())?;
    assert!(
        repo.load_legacy(&[], &json!({ "profile": { "port": 8111 } }))
            .is_err()
    );
    assert_eq!(
        fs::read_to_string(&path)?,
        r#"{"schemaVersion":2,"revision":0}"#
    );
    fs::remove_file(&path)?;
    let before = repo.load(&[])?;
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;
    let changed = json!({"host":"127.0.0.1", "port":9111});
    assert_eq!(
        repo.commit_service(changed.clone(), 0).unwrap_err().code,
        "settingsWrite"
    );
    assert_eq!(repo.load(&[])?, before);
    fs::remove_dir(&path)?;
    let saved = repo.commit_service(changed, 0)?;
    assert_eq!(saved["service"]["port"], 9111);
    assert_eq!(saved["revision"], 1);
    assert!(repo.commit_service(saved["service"].clone(), 0).is_err());
    let reopened = Profiles::new(temp.path())?;
    assert_eq!(reopened.load(&[])?, saved);
    Ok(())
}

#[test]
fn endpoint_checks_and_private_key_creation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let repo = Profiles::new(temp.path())?;
    let initial = repo.load(&[])?;
    assert!(validate_endpoint(&initial["service"]).is_ok());
    let data_path = temp.path().join("my models");
    fs::create_dir(&data_path)?;
    let draft = json!({ "host": "0.0.0.0", "port": 8080, "modelsDirectory": data_path });
    let saved = repo.commit_service(draft, 0)?;
    assert_eq!(
        validate_endpoint(&saved["service"]).unwrap_err().code,
        "apiKeyRequired"
    );
    assert_eq!(
        Profiles::new(temp.path())?.load(&[])?["service"],
        saved["service"]
    );
    assert!(repo.create_api_key_file("short").is_err());
    assert!(
        repo.create_api_key_file("private\ncharacters fail")
            .is_err()
    );

    let text = "isolated-fixture-key-2026";
    let key = repo.create_api_key_file(text)?;
    let other = repo.create_api_key_file(text)?;
    assert_ne!(key, other);
    assert_eq!(
        key.parent().unwrap().metadata()?.permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(key.metadata()?.permissions().mode() & 0o777, 0o600);
    assert_eq!(read_key(&key)?, text);
    let endpoint = json!({ "host": "::", "port": 8080, "apiKeyFile": key });
    assert!(validate_endpoint(&endpoint).is_ok());
    assert!(!fs::read_to_string(temp.path().join(FILE))?.contains(text));
    fs::set_permissions(&key, fs::Permissions::from_mode(0o644))?;
    assert!(validate_endpoint(&endpoint).is_err());
    let link = temp.path().join("linked.key");
    symlink(&other, &link)?;
    assert!(read_key(&link).is_err());
    Ok(())
}

#[test]
fn external_draft_and_extra_projector_references_survive_selection_change() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let repo = Profiles::new(temp.path())?;
    let a = file("a.gguf", temp.path());
    let b = file("b.gguf", temp.path());
    let extra = file("mmproj with space.gguf", temp.path());
    fs::write(&extra.local_path, b"fixture")?;
    let start = repo.load(&[a.clone(), b.clone()])?;
    let mut a_profile = start["modelProfiles"][a.key()].clone();
    a_profile["multimodal"] =
        json!({"mode":"projector","projector":{"kind":"managed","fileKey":extra.key()}});
    let mut b_profile = start["modelProfiles"][b.key()].clone();
    b_profile["extraArgsText"] = json!(format!("-md='{}'", extra.local_path.display()));
    repo.commit_profile(a_profile.clone(), 0)?;
    repo.commit_profile(b_profile, 0)?;
    repo.select_model(&b.key())?;
    assert_eq!(repo.references(&extra)?, [a.key(), b.key()]);
    a_profile["multimodal"]["mode"] = json!("text");
    repo.commit_profile(a_profile.clone(), 1)?;
    assert_eq!(repo.references(&extra)?, [b.key()]);
    let link = temp.path().join("external.gguf");
    symlink(&extra.local_path, &link)?;
    a_profile["speculation"] = json!({"mode":"draft","file":{"kind":"external","path":link}});
    repo.commit_profile(a_profile, 2)?;
    assert_eq!(repo.references(&extra)?, [a.key(), b.key()]);
    Ok(())
}
