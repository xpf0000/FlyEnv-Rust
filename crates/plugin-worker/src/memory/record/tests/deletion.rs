use super::*;

fn forget(f: &Fixture) -> Value {
    json!({"scope":"global","id":f.id,"expected_revision":2,"request_id":"7eaefb29-f4d0-487f-85f5-c3ade8c6fa61"})
}

fn body_count(f: &Fixture) -> usize {
    fs::read_dir(f.bodies()).unwrap().count()
}

#[test]
fn tombstone_has_no_content_and_replay_cannot_revive_history() {
    let f = Fixture::new();
    f.install_original();
    let mut input = forget(&f);
    input["expected_revision"] = json!(1);
    assert_eq!(
        f.perform("forget", &input)["error_code"],
        "revision_conflict"
    );
    assert_eq!(body_count(&f), 1);
    input["expected_revision"] = json!(2);
    let success = f.perform("forget", &input);
    assert_eq!(
        success,
        json!({"outcome":"success","data":{"id":f.id,"revision":3,"cleanup_state":"complete"}})
    );
    assert_eq!(body_count(&f), 0);
    let tomb = f.doc();
    assert_eq!(tomb.as_object().unwrap().len(), 8);
    assert_eq!(tomb["operation"], "forget");
    assert!(tomb.get("current").is_none() && tomb.get("history").is_none());
    assert_eq!(f.perform("forget", &input), success);
    input["expected_revision"] = json!(99);
    assert_eq!(
        f.perform("forget", &input)["error_code"],
        "request_conflict"
    );
    input["request_id"] = json!(Uuid::new_v4().to_string());
    assert_eq!(f.perform("forget", &input)["outcome"], "already_deleted");
    assert_eq!(
        f.perform("get", &json!({"scope":"global","id":f.id,"revision":1}))["outcome"],
        "deleted"
    );
    assert_eq!(f.create()["outcome"], "deleted");
    assert_eq!(f.perform("update", &f.next())["outcome"], "deleted");
    assert_eq!(f.doc(), tomb);
}

#[test]
fn cleanup_handles_only_its_own_body_and_temporary_files() {
    let f = Fixture::new();
    f.install_original();
    let request = forget(&f);
    let records = f.root.join("records");
    let other = records.join(format!(
        ".memory-{}.json-{}.tmp",
        Uuid::new_v4(),
        Uuid::new_v4()
    ));
    fs::write(&other, "neighbor").unwrap();
    let temp = records.join(format!(".memory-{}.json-{}.tmp", f.id, Uuid::new_v4()));
    fs::write(&temp, "transient").unwrap();
    fs::write(f.bodies().join(format!("{}.md", Uuid::new_v4())), "orphan").unwrap();
    fs::write(
        f.bodies().join(format!(
            ".memory-{}.md-{}.tmp",
            Uuid::new_v4(),
            Uuid::new_v4()
        )),
        "orphan",
    )
    .unwrap();
    let note = f.bodies().join("README");
    fs::write(&note, "owned by user").unwrap();
    let link = f.bodies().join(format!("{}.md", Uuid::new_v4()));
    symlink(&other, &link).unwrap();
    let partial = f.perform("forget", &request);
    assert_eq!(partial["outcome"], "partial");
    assert_eq!(partial["error_code"], "deletion_pending");
    assert_eq!(body_count(&f), 2);
    assert!(!temp.exists());
    assert_eq!(fs::read_to_string(&note).unwrap(), "owned by user");
    assert_eq!(fs::read_to_string(&other).unwrap(), "neighbor");
    assert!(link.is_symlink());
    assert_eq!(f.get()["outcome"], "deleted");
    fs::remove_file(&note).unwrap();
    fs::remove_file(&link).unwrap();
    let mut next = request.clone();
    next["request_id"] = json!(Uuid::new_v4().to_string());
    assert_eq!(f.perform("forget", &next), partial);
    assert_eq!(f.perform("forget", &request)["outcome"], "success");
    assert_eq!(f.doc()["request_id"], request["request_id"]);
}

#[test]
fn failed_and_uncertain_tombstones_never_remove_body_prematurely() {
    let f = Fixture::new();
    f.install_original();
    let request = forget(&f);
    disk::FAULT.set("records");
    assert_eq!(
        f.perform("forget", &request)["error_code"],
        "deletion_commit_failed"
    );
    assert_eq!(f.doc(), f.data["doc"]);
    assert_eq!(body_count(&f), 1);
    disk::FAULT.set("sync");
    assert_eq!(
        f.perform("forget", &request)["error_code"],
        "deletion_commit_unknown"
    );
    assert_eq!(body_count(&f), 1);
    let saved = f.doc();
    let mut changed = saved.clone();
    changed["request_digest"] = json!(sha("wrong"));
    fs::write(f.path(), changed.to_string()).unwrap();
    disk::FAULT.set("");
    assert_eq!(f.create()["error_code"], "scope_commit_unknown");
    assert_eq!(body_count(&f), 1);
    fs::write(f.path(), saved.to_string()).unwrap();
    assert_eq!(f.get()["outcome"], "deleted");
    assert_eq!(f.perform("forget", &request)["outcome"], "success");
    assert_eq!(body_count(&f), 0);
}

#[test]
fn failed_final_receipt_keeps_cleanup_and_first_access_recovers_siblings() {
    let f = Fixture::new();
    f.install_original();
    let request = forget(&f);
    disk::FAULT.set("complete");
    let result = f.perform("forget", &request);
    assert_eq!(result["outcome"], "partial");
    assert_eq!(result["error_code"], "deletion_receipt_pending");
    assert_eq!(result["warnings"][0]["code"], "content_cleanup_complete");
    assert_eq!(body_count(&f), 0);
    disk::FAULT.set("");
    let orphan = f.bodies().join(format!("{}.md", Uuid::new_v4()));
    fs::write(&orphan, "leftover").unwrap();
    let bad = Uuid::new_v4();
    fs::write(f.root.join("records").join(format!("{bad}.json")), "bad").unwrap();
    // A new scope inode (restored backup) invalidates first-access recovery.
    let backup = f._temp.path().join("before");
    fs::rename(&f.root, &backup).unwrap();
    fs::create_dir(&f.root).unwrap();
    for part in ["records", "bodies"] {
        fs::rename(backup.join(part), f.root.join(part)).unwrap();
    }
    let mut other = f.data["draft"].clone();
    other["request_id"] = json!(Uuid::new_v4().to_string());
    let published = f.perform("store", &other);
    assert_eq!(published["outcome"], "success");
    assert_eq!(
        published["warnings"],
        json!([{"code":"record_corrupt","id":bad.to_string()}])
    );
    assert_eq!(f.doc()["cleanup_state"], "complete");
    assert!(!orphan.exists());
    assert!(recover(&f.root).unwrap().is_empty());
    assert_eq!(f.perform("forget", &request)["outcome"], "success");
}
