use super::super::validation::validate;
use super::*;
use std::{
    fs,
    os::unix::fs::{MetadataExt, symlink},
    path::PathBuf,
};
use tempfile::TempDir;

// Generated in a temporary global scope by c39c72d RecordStore with a
// normalized synthetic store and a metadata-only update. No user data.
#[cfg(test)]
fn sample() -> Value {
    serde_json::from_str(include_str!("original.json")).unwrap()
}

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
    id: String,
    data: Value,
}

#[cfg(test)]
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("global");
        let data = sample();
        let id = data["update"]["id"].as_str().unwrap().to_owned();
        Self {
            _temp: temp,
            root,
            id,
            data,
        }
    }
    fn path(&self) -> PathBuf {
        self.root.join("records").join(format!("{}.json", self.id))
    }
    fn bodies(&self) -> PathBuf {
        self.root.join("bodies").join(&self.id)
    }
    fn doc(&self) -> Value {
        serde_json::from_slice(&fs::read(self.path()).unwrap()).unwrap()
    }
    fn perform(&self, method: &str, input: &Value) -> Value {
        call(
            "global",
            &self.root,
            method,
            validate(method, input.clone()).unwrap(),
        )
    }
    fn create(&self) -> Value {
        self.perform("store", &self.data["draft"])
    }
    fn get(&self) -> Value {
        self.perform("get", &json!({"scope":"global","id":self.id}))
    }
    fn next(&self) -> Value {
        json!({"id":self.id,"scope":"global","request_id":"3d5d2144-b6f9-4975-a272-fb469c56841f",
            "expected_revision":2,"reason":"Body correction","changes":{"content":"new body"}})
    }
    fn install_original(&self) {
        fs::create_dir_all(self.path().parent().unwrap()).unwrap();
        fs::create_dir_all(self.bodies()).unwrap();
        let doc = &self.data["doc"];
        fs::write(self.path(), doc.to_string()).unwrap();
        fs::write(
            self.root
                .join("bodies")
                .join(doc["current"]["body_ref"].as_str().unwrap()),
            self.data["draft"]["content"].as_str().unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn original_receipts_replay_before_revisions_and_preserve_utf8_history() {
    let f = Fixture::new();
    f.install_original();
    let third = f.next();
    assert_eq!(f.perform("update", &third), success(&f.id, &json!(3)));
    assert_eq!(f.get()["data"]["content"], "new body");
    assert_eq!(f.create(), success(&f.id, &json!(1)));
    assert_eq!(
        f.perform("update", &f.data["update"]),
        success(&f.id, &json!(2))
    );
    assert_eq!(f.perform("update", &third), success(&f.id, &json!(3)));
    assert_eq!(fs::read_dir(f.bodies()).unwrap().count(), 2);
    let mut conflict = third;
    conflict["reason"] = json!("different");
    assert_eq!(
        f.perform("update", &conflict)["error_code"],
        "request_conflict"
    );
    conflict["request_id"] = json!(Uuid::new_v4().to_string());
    assert_eq!(
        f.perform("update", &conflict)["error_code"],
        "revision_conflict"
    );
    for revision in [1, 2] {
        let prior = f.perform(
            "get",
            &json!({"scope":"global","id":f.id,"revision":revision}),
        );
        assert_eq!(prior["data"]["content"], f.data["draft"]["content"]);
        assert_eq!(prior["data"]["revision"], revision);
        for name in ["receipt", "body_sha256", "body_ref", "body_bytes"] {
            assert!(prior["data"].get(name).is_none());
        }
    }
    assert_eq!(
        f.perform("get", &json!({"scope":"global","id":f.id,"revision":4}))["error_code"],
        "revision_not_found"
    );
}

#[test]
fn rust_writes_match_original_digests_and_do_not_duplicate_bodies() {
    let f = Fixture::new();
    assert_eq!(f.get()["error_code"], "record_not_found");
    assert!(!f.root.exists());
    let mut input = f.data["draft"].clone();
    input["tags"] = json!(["Memory", "Ｍｅｍｏｒｙ"]);
    assert_eq!(f.perform("store", &input), success(&f.id, &json!(1)));
    assert_eq!(
        f.perform("update", &f.data["update"]),
        success(&f.id, &json!(2))
    );
    let doc = f.doc();
    for (actual, expected) in document::snapshots(&doc).zip(document::snapshots(&f.data["doc"])) {
        for key in expected
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| !matches!(k.as_str(), "body_ref" | "created_at" | "updated_at"))
        {
            assert_eq!(actual[key], expected[key], "{key}");
        }
    }
    assert_eq!(doc["current"]["body_ref"], doc["history"][0]["body_ref"]);
    assert_eq!(fs::read_dir(f.bodies()).unwrap().count(), 1);
    assert_eq!(fs::metadata(f.path()).unwrap().mode() & 0o777, 0o600);
    assert_eq!(fs::metadata(f.bodies()).unwrap().mode() & 0o777, 0o700);
    let size = fs::metadata(f.path()).unwrap().len() as usize;
    assert_eq!(
        read_document(&f.root, &f.id, Some(size + 1)).unwrap_err(),
        "record_changed"
    );
    assert_eq!(
        read_document(&f.root, &f.id, Some(size))
            .unwrap()
            .unwrap()
            .1,
        size
    );
}

#[test]
fn project_keys_isolate_ids_and_paths_do_not_enter_digests() {
    let f = Fixture::new();
    let key = "project:7ca7c020-35a8-428d-8d79-59246cf0165c";
    let dir = f._temp.path().join("project");
    let mut draft = f.data["draft"].clone();
    draft["scope"] = json!("project");
    draft["project_path"] = json!("/fixture/one");
    draft["create_project"] = json!(true);
    let first = call(key, &dir, "store", draft.clone());
    assert_eq!(first["outcome"], "success");
    assert_ne!(first["data"]["id"], f.id);
    draft["project_path"] = json!("/fixture/two");
    assert_eq!(call(key, &dir, "store", draft.clone()), first);
    draft["create_project"] = json!(false);
    assert_eq!(
        call(key, &dir, "store", draft.clone())["error_code"],
        "request_conflict"
    );
    assert_eq!(
        call("global", &dir, "store", draft)["error_code"],
        "scope_mismatch"
    );
}

#[test]
fn metadata_only_updates_check_integrity_and_bodies_are_strict_utf8() {
    let f = Fixture::new();
    f.create();
    let mut doc = f.doc();
    let body = f
        .root
        .join("bodies")
        .join(doc["current"]["body_ref"].as_str().unwrap());
    fs::write(&body, "broken").unwrap();
    assert_eq!(f.get()["error_code"], "body_corrupt");
    assert_eq!(
        f.perform("update", &f.data["update"])["error_code"],
        "body_corrupt"
    );
    fs::write(&body, [0xff]).unwrap();
    doc["current"]["body_bytes"] = json!(1);
    doc["current"]["body_sha256"] = json!(sha([0xff]));
    fs::write(f.path(), doc.to_string()).unwrap();
    assert_eq!(f.get()["error_code"], "body_corrupt");
    fs::remove_file(body).unwrap();
    assert_eq!(f.get()["error_code"], "body_missing");
}

#[test]
fn malformed_snapshots_and_tombstones_are_rejected_before_body_access() {
    let f = Fixture::new();
    f.install_original();
    for (pointer, value) in [
        ("/current/body_ref", json!("../../escape.md")),
        ("/history/0/receipt/request_digest", json!("BAD")),
        ("/history/0/revision", json!(2)),
        ("/history/0/change_reason", json!("update")),
        ("/current/receipt/result_revision", json!(3)),
        ("/current/created_at", json!("2026-01-01T00:00:00.000Z")),
    ] {
        let mut doc = f.data["doc"].clone();
        *doc.pointer_mut(pointer).unwrap() = value;
        assert_eq!(document::validate(&doc, &f.id), Err("record_corrupt"));
    }
    let mut tomb = json!({"schema_version":1,"operation":"forget","deleted_revision":3,"id":f.id,
        "request_id":f.data["update"]["request_id"],"request_digest":sha("test"),"cleanup_state":"pending","outcome":"partial"});
    fs::write(f.path(), tomb.to_string()).unwrap();
    for result in [f.create(), f.get(), f.perform("update", &f.next())] {
        assert_eq!(
            result,
            json!({"outcome":"deleted","id":f.id,"revision":3,"error_code":"deleted"})
        );
    }
    tomb["content"] = json!("must be absent");
    assert_eq!(document::validate(&tomb, &f.id), Err("record_corrupt"));
    tomb["schema_version"] = json!(99);
    assert_eq!(
        document::validate(&tomb, &f.id),
        Err("record_schema_unsupported")
    );
}

#[test]
fn symbolic_links_never_receive_body_or_record_writes() {
    let f = Fixture::new();
    fs::create_dir(&f.root).unwrap();
    let outside = f._temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    symlink(&outside, f.root.join("bodies")).unwrap();
    assert_eq!(f.create()["error_code"], "managed_path_invalid");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    assert!(f.root.join("records").is_dir());
    symlink(outside.join("missing"), f.path()).unwrap();
    assert_eq!(f.create()["error_code"], "managed_path_invalid");
}

#[test]
fn failed_publish_keeps_json_and_unknown_commit_reconciles_before_next_write() {
    let f = Fixture::new();
    f.install_original();
    let original = f.doc();
    let update = f.next();
    for fault in ["bodies", "records"] {
        disk::FAULT.set(fault);
        let failed = f.perform("update", &update);
        assert_eq!(failed["outcome"], "failed");
        assert_eq!(failed["warnings"][0]["code"], "unreferenced_body_pending");
        assert_eq!(f.doc(), original);
    }
    assert_eq!(fs::read_dir(f.bodies()).unwrap().count(), 2);
    disk::FAULT.set("sync");
    assert_eq!(
        f.perform("update", &update)["error_code"],
        "record_commit_unknown"
    );
    disk::FAULT.set("");
    let mut bad = f.doc();
    let saved = bad.clone();
    bad["current"]["receipt"]["request_digest"] = json!(sha("different"));
    fs::write(f.path(), bad.to_string()).unwrap();
    let mut another = f.data["draft"].clone();
    another["request_id"] = json!(Uuid::new_v4().to_string());
    assert_eq!(
        f.perform("store", &another)["error_code"],
        "scope_commit_unknown"
    );
    fs::write(f.path(), saved.to_string()).unwrap();
    assert_eq!(f.perform("update", &update), success(&f.id, &json!(3)));
    assert_eq!(fs::read_dir(f.root.join("records")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(f.bodies()).unwrap().count(), 3);
}

mod deletion;

#[test]
fn over_budget_revision_preserves_all_receipts_and_creates_no_new_body() {
    let f = Fixture::new();
    f.install_original();
    let mut doc = f.doc();
    let mut mark = doc["current"].clone();
    mark["source"]["uri"] = json!("\u{1}".repeat(2048));
    loop {
        let mut next = doc.clone();
        next["history"]
            .as_array_mut()
            .unwrap()
            .push(doc["current"].clone());
        let revision = next["history"].as_array().unwrap().len() + 1;
        mark["revision"] = json!(revision);
        mark["receipt"]["result_revision"] = json!(revision);
        mark["receipt"]["request_id"] = json!(Uuid::new_v4().to_string());
        next["current"] = mark.clone();
        if next.to_string().len() > RECORD_LIMIT {
            break;
        }
        doc = next;
    }
    let bytes = doc.to_string();
    fs::write(f.path(), &bytes).unwrap();
    let mut update = f.next();
    update["expected_revision"] = doc["current"]["revision"].clone();
    update["reason"] = json!("\u{1}".repeat(599));
    assert_eq!(
        f.perform("update", &update)["error_code"],
        "record_too_large"
    );
    assert_eq!(fs::read_to_string(f.path()).unwrap(), bytes);
    assert_eq!(f.create(), success(&f.id, &json!(1)));
    assert_eq!(fs::read_dir(f.bodies()).unwrap().count(), 1);
}
