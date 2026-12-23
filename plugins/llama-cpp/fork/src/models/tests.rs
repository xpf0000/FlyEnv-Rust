use super::*;
use serde_json::json;
use std::os::unix::fs::symlink;

#[cfg(test)]
fn canonical(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap()
}

#[cfg(test)]
fn put_model(path: &Path, projector: bool) {
    let mut data = b"GGUF".to_vec();
    fn put_string(data: &mut Vec<u8>, value: &str) {
        data.extend_from_slice(&(value.len() as u64).to_le_bytes());
        data.extend_from_slice(value.as_bytes());
    }
    let (arch, tensors): (&str, &[&str]) = if projector {
        ("clip", &["v.patch_embd.weight"])
    } else {
        ("llama", &["token_embd.weight", "blk.0.attn.weight"])
    };
    data.extend_from_slice(&3u32.to_le_bytes());
    data.extend_from_slice(&(tensors.len() as u64).to_le_bytes());
    data.extend_from_slice(&1u64.to_le_bytes());
    put_string(&mut data, "general.architecture");
    data.extend_from_slice(&8u32.to_le_bytes());
    put_string(&mut data, arch);
    for tensor in tensors {
        put_string(&mut data, tensor);
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&1u64.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
    }
    fs::write(path, data).unwrap();
}

#[cfg(test)]
fn metadata(path: &Path) -> PathBuf {
    path.with_file_name(format!(
        "{}.flyenv.json",
        path.file_name().unwrap().to_string_lossy()
    ))
}

#[test]
fn linked_root_download_and_discovery_use_the_same_canonical_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let actual = tmp.path().join("Actual Models 中文");
    let alias = tmp.path().join("Models Link O'Brien & Spaces");
    fs::create_dir(&actual).unwrap();
    symlink(&actual, &alias).unwrap();
    let root = resolve_root(tmp.path(), Some(&alias), false).unwrap();
    assert_eq!(root, canonical(&actual));
    let rel = "Nested/My model's $(literal) & 中文.gguf";
    let model = download_path(&alias, "test/model", "main", rel).unwrap();
    assert!(model.starts_with(&root));
    assert_ne!(
        model,
        download_path(&root, "test/model", "main", &rel.replace("Nested", "Other")).unwrap()
    );
    assert!(download_path(&root, "../model", "main", rel).is_err());
    assert!(download_path(&root, "test/model", "main", "x/../escape.gguf").is_err());
    put_model(&model, false);
    let size = fs::metadata(&model).unwrap().len();
    fs::write(
        metadata(&model),
        json!({
            "repoId":"test/model","revision":"main","path":rel,"localPath":model,
            "size":size,"sha256":"a".repeat(64), "downloadedAt":20
        })
        .to_string(),
    )
    .unwrap();
    let mut result = scan(&alias).unwrap();
    assert!(result.skipped.is_empty());
    let record = result.models.remove(0);
    assert_eq!(record.managed_root, root);
    assert_eq!(record.local_path, model);
    assert_eq!(record.key(), model_key("test/model", "main", rel));
    assert!(record.standalone);
    assert_eq!(
        inspect_managed(&record).unwrap().sha256,
        Some("a".repeat(64))
    );
    delete(&record).unwrap();
    assert!(!record.local_path.exists() && !metadata(&record.local_path).exists());
}

#[test]
fn scan_recovers_local_identity_and_reports_invalid_files_independently() {
    let tmp = tempfile::tempdir().unwrap();
    let root = canonical(tmp.path());
    let good = root.join("any-name.gguf");
    let shard = root.join("model-00001-of-00002.gguf");
    let bad = root.join("broken.gguf");
    put_model(&good, true);
    put_model(&shard, false);
    fs::write(&bad, "corrupt").unwrap();
    fs::write(metadata(&good), "{corrupt").unwrap();
    fs::write(
        metadata(&shard),
        json!({
            "repoId":"test/model","revision":"main","path":"other.gguf","localPath":bad
        })
        .to_string(),
    )
    .unwrap();
    let result = scan(&root).unwrap();
    assert_eq!(result.models.len(), 2);
    assert_eq!(result.skipped.len(), 3);
    assert_eq!(
        result.models[0].description.as_ref().unwrap().role,
        Role::Projector
    );
    assert!(
        result
            .models
            .iter()
            .all(|m| !m.standalone && m.revision == "local")
    );
    assert!(result.models.iter().all(|m| inspect_managed(m).is_ok()));
    assert_eq!(fs::read_to_string(metadata(&good)).unwrap(), "{corrupt");
}

#[test]
fn symlinked_children_cannot_escape_the_selected_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = canonical(tmp.path()).join("models");
    let outside = canonical(tmp.path()).join("outside");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&outside).unwrap();
    let path = outside.join("outside.gguf");
    put_model(&path, false);
    symlink(&outside, root.join("hub-files")).unwrap();
    symlink(&path, root.join("outside.gguf")).unwrap();
    let result = scan(&root).unwrap();
    assert!(result.models.is_empty());
    assert_eq!(result.skipped.len(), 2);
    assert!(download_path(&root, "a/b", "main", "file.gguf").is_err());
    let mut record = scan(&outside).unwrap().models.remove(0);
    record.local_path = root.join("hub-files/outside.gguf");
    record.managed_root = root.clone();
    assert!(delete(&record).is_err());
    assert!(path.exists());
    record.local_path = path.clone();
    assert!(delete(&record).is_err());
    assert!(path.exists());
}

#[test]
fn missing_file_is_hidden_until_restored_even_after_reopen() {
    let tmp = tempfile::tempdir().unwrap();
    let owner = canonical(tmp.path());
    let path = resolve_root(&owner, None, true).unwrap().join("main.gguf");
    put_model(&path, false);
    let catalogue = Catalogue::open(&owner).unwrap();
    let initial = catalogue.refresh(None).unwrap();
    assert_eq!(initial.models.len(), 1);
    let key = initial.models[0].key();
    let spare = path.with_extension("spare");
    fs::rename(&path, &spare).unwrap();
    drop(catalogue);
    let catalogue = Catalogue::open(&owner).unwrap();
    let missing = catalogue.refresh(None).unwrap();
    assert!(missing.models.is_empty());
    assert_eq!(missing.files[0].key(), key);
    assert_eq!(
        inspect_files(&[path.clone(), path.clone(), "relative".into()]),
        &[FileState::Missing, FileState::Unverified]
    );
    fs::rename(&spare, &path).unwrap();
    assert_eq!(catalogue.refresh(None).unwrap().models[0].key(), key);
}

#[test]
fn stale_scan_never_overwrites_a_completed_download_or_restores_a_deleted_record() {
    let tmp = tempfile::tempdir().unwrap();
    let owner = canonical(tmp.path());
    let root = resolve_root(&owner, None, true).unwrap();
    let path = root.join("main.gguf");
    put_model(&path, false);
    let catalogue = Catalogue::open(&owner).unwrap();
    let current = catalogue.refresh(None).unwrap().models.remove(0);
    let snapshot = catalogue
        .refresh_with(|| {
            let stale = scan(&root)?;
            let mut new = current.clone();
            new.downloaded_at = 987.0;
            catalogue.record_download(new)?;
            Ok(stale)
        })
        .unwrap();
    assert_eq!(snapshot.models[0].downloaded_at, 987.0);
    let snapshot = catalogue
        .refresh_with(|| {
            let stale = scan(&root)?;
            catalogue.delete(&current)?;
            Ok(stale)
        })
        .unwrap();
    assert!(snapshot.models.is_empty() && snapshot.files.is_empty());
    assert!(
        Catalogue::open(&owner)
            .unwrap()
            .records()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn changed_sidecar_or_same_size_model_requires_reselection() {
    let tmp = tempfile::tempdir().unwrap();
    let root = canonical(tmp.path());
    let path = root.join("main.gguf");
    put_model(&path, false);
    let time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(500);
    fs::File::open(&path).unwrap().set_modified(time).unwrap();
    let size = fs::metadata(&path).unwrap().len();
    fs::write(
        metadata(&path),
        json!({
            "repoId":"test/model","revision":"main","path":"main.gguf","localPath":path,
            "size":size,"sha256":"a".repeat(64)
        })
        .to_string(),
    )
    .unwrap();
    let model = scan(&root).unwrap().models.remove(0);
    fs::write(
        metadata(&path),
        json!({
            "repoId":"test/model","revision":"main","path":"main.gguf","localPath":path,
            "size":size,"sha256":"b".repeat(64)
        })
        .to_string(),
    )
    .unwrap();
    assert!(inspect_managed(&model).is_err());
    let replaced = scan(&root).unwrap().models.remove(0);
    fs::File::open(&path)
        .unwrap()
        .set_modified(time + std::time::Duration::from_secs(100))
        .unwrap();
    assert!(
        inspect_managed(&replaced)
            .unwrap_err()
            .message
            .contains("changed")
    );
}

#[test]
fn failed_catalogue_registration_keeps_the_verified_file_for_retry() {
    let tmp = tempfile::tempdir().unwrap();
    let owner = canonical(tmp.path());
    let path = resolve_root(&owner, None, true).unwrap().join("main.gguf");
    put_model(&path, false);
    let catalogue = Catalogue::open(&owner).unwrap();
    let model = scan(path.parent().unwrap()).unwrap().models.remove(0);
    let destination = owner.join(CATALOGUE);
    fs::create_dir(&destination).unwrap();
    assert_eq!(
        catalogue.record_download(model.clone()).unwrap_err().code,
        "modelCatalogue"
    );
    assert!(path.is_file());
    assert!(catalogue.records().unwrap().is_empty());
    fs::remove_dir(&destination).unwrap();
    catalogue.record_download(model).unwrap();
    assert_eq!(Catalogue::open(&owner).unwrap().records().unwrap().len(), 1);
}

#[test]
fn replacing_a_model_after_confirmation_does_not_delete_the_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let owner = canonical(tmp.path());
    let path = resolve_root(&owner, None, true).unwrap().join("main.gguf");
    put_model(&path, false);
    let catalogue = Catalogue::open(&owner).unwrap();
    let first = catalogue.refresh(None).unwrap().models.remove(0);
    fs::File::open(&path)
        .unwrap()
        .set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();
    catalogue.refresh(None).unwrap();
    assert!(catalogue.delete(&first).is_err());
    assert!(path.is_file());
}

#[test]
fn a_replaced_target_directory_cannot_receive_a_staged_payload() {
    let tmp = tempfile::tempdir().unwrap();
    let root = canonical(tmp.path());
    let directory = root.join("target");
    let removed = root.join("original-target");
    fs::create_dir(&directory).unwrap();
    let destination = directory.join("test.gguf");
    let stage = ModelStage::new(&root, &destination).unwrap();
    fs::rename(&directory, &removed).unwrap();
    fs::create_dir(&directory).unwrap();
    assert!(
        stage
            .publish(b"{}")
            .unwrap_err()
            .message
            .contains("directory changed")
    );
    assert_eq!(fs::read_dir(&removed).unwrap().count(), 0);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
}
