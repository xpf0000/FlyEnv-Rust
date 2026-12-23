//! AM04/29/30. All projects, previous snapshots and records are synthetic.
use super::*;
use crate::memory::{Engine, coordinator::Coordinator};
use std::{os::unix::fs::symlink, sync::Arc};

thread_local! {
    pub(super) static UNCERTAIN:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};
}

struct Fixture {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    relink: Relink,
    paths: Vec<PathBuf>,
    ids: Vec<String>,
}
#[cfg(test)]
impl Fixture {
    fn new(n: usize) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let root = base.join("memory");
        fs::create_dir(&root).unwrap();
        let mut paths = Vec::new();
        let mut ids = Vec::new();
        for i in 0..n {
            let path = base.join(format!("project-{i}"));
            fs::create_dir(&path).unwrap();
            let scopes = resolve(
                &root,
                &json!({"scope":"project","project_path":path}),
                true,
                None,
            )
            .unwrap();
            ids.push(scopes[0].key[8..].to_owned());
            paths.push(path);
        }
        Self {
            _tmp: tmp,
            root,
            relink: Relink::default(),
            paths,
            ids,
        }
    }
    fn to(&self, source: usize, dest: usize) -> Value {
        json!({"projectId":self.ids[source],"expectedPath":self.paths[source],"newPath":self.paths[dest]})
    }
    fn confirm(&self, source: usize, dest: usize) -> Value {
        let mut input = self.to(source, dest);
        let result = self.apply(&input);
        assert_eq!(result["error_code"], "project_path_in_use");
        assert_eq!(result["project_conflict"]["projectId"], self.ids[dest]);
        input["mergeWith"] = json!(self.ids[dest]);
        input["mergeRevision"] = result["project_conflict"]["revision"].clone();
        input
    }
    fn apply(&self, input: &Value) -> Value {
        self.relink.apply(&self.root, input)
    }
    fn original(&self) -> Vec<u8> {
        fs::read(self.root.join(PRIMARY)).unwrap()
    }
    fn dir(&self, index: usize) -> PathBuf {
        self.root.join("projects").join(&self.ids[index])
    }
}

#[test]
fn recovery_inspects_both_snapshots_and_reports_orphans_without_writing() {
    let f = Fixture::new(2);
    for i in 0..2 {
        fs::create_dir_all(f.dir(i)).unwrap()
    }
    let ids = inspect(&f.root);
    assert_eq!(ids["data"]["primary"]["revision"], 2);
    assert_eq!(ids["data"]["previous"]["revision"], 1);
    assert_eq!(ids["data"]["unmappedProjectIds"], json!([]));
    assert_eq!(
        ids["data"]["unmappedAfterPreviousRestore"],
        json!([f.ids[1]])
    );
    fs::write(f.root.join(PRIMARY), "{").unwrap();
    let broken = inspect(&f.root);
    assert_eq!(broken["data"]["primary"]["error_code"], CORRUPT);
    assert_eq!(
        broken["data"]["unmappedProjectIds"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(f.original(), b"{");
    fs::remove_file(f.root.join(PRIMARY)).unwrap();
    fs::remove_file(f.root.join(PREVIOUS)).unwrap();
    assert_eq!(load(&f.root), Err(MISSING));
    assert_eq!(inspect(&f.root)["data"]["previous"]["status"], "missing");
    assert!(!f.root.join(PRIMARY).exists());
}

#[test]
fn rejects_stale_paths_and_invalid_choices_without_writing() {
    let f = Fixture::new(2);
    let before = f.original();
    let input = f.to(0, 1);
    for (key, value, code) in [
        ("mergeWith", json!(f.ids[1]), INVALID),
        ("mergeRevision", json!(1), INVALID),
        ("extra", Value::Null, INVALID),
        ("newPath", json!("relative"), INVALID),
        (
            "newPath",
            json!(f.root.join(PRIMARY)),
            "invalid_project_path",
        ),
        ("expectedPath", json!("stale"), "project_path_changed"),
    ] {
        let mut attempt = input.clone();
        attempt[key] = value;
        assert_eq!(f.apply(&attempt)["error_code"], code);
    }
    let alias = f.root.join("alias");
    symlink(&f.paths[1], &alias).unwrap();
    let mut request = input;
    request["newPath"] = json!(alias);
    assert_eq!(f.apply(&request)["project_conflict"]["projectId"], f.ids[1]);
    assert_eq!(before, f.original());
}
const INVALID: &str = "invalid_input";

#[test]
fn uncertain_write_keeps_selection_proof_after_rotation_and_exact_retry() {
    let f = Fixture::new(1);
    let alias = f.root.join("alias");
    symlink(&f.paths[0], &alias).unwrap();
    let mut input = f.to(0, 0);
    input["newPath"] = json!(f.root);
    input["selectedPath"] = json!(format!("{}/", alias.display()));
    UNCERTAIN.set(PRIMARY);
    assert_eq!(f.apply(&input)["outcome"], "unknown");
    fs::remove_file(alias).unwrap();
    resolve(
        &f.root,
        &json!({"scope":"project","project_path":f.paths[0]}),
        true,
        None,
    )
    .unwrap();
    let before = f.original();
    let confirmed = f.apply(&input);
    assert_eq!(confirmed["data"]["changed"], false);
    assert_eq!(confirmed["data"]["previousPath"], json!(f.paths[0]));
    assert_eq!(confirmed["data"]["selectedPath"], input["selectedPath"]);
    assert_eq!(before, f.original());
    f.relink.reset();
    assert!(f.apply(&input)["data"].get("selectedPath").is_none());
}

#[test]
fn previous_failure_prevents_relink_and_restored_foreign_path_can_rebind() {
    let f = Fixture::new(1);
    let mut mapping = load(&f.root).unwrap();
    let foreign = r"C:\Users\test\Old Project";
    mapping["projects"][0]["canonical_path"] = json!(foreign);
    fs::write(f.root.join(PRIMARY), mapping.to_string()).unwrap();
    let mut input = f.to(0, 0);
    input["expectedPath"] = json!(foreign);
    input["selectedPath"] = json!(foreign);
    let before = f.original();
    UNCERTAIN.set(PREVIOUS);
    assert_eq!(
        f.apply(&input)["error_code"],
        "project_previous_save_failed"
    );
    assert_eq!(before, f.original());
    let moved = f.apply(&input);
    assert_eq!(moved["data"]["changed"], true);
    assert!(moved["data"].get("selectedPath").is_none());
    assert_eq!(moved["data"]["projectId"], f.ids[0]);
    assert_eq!(
        Relink::default().apply(&f.root, &input)["data"]["previousPath"],
        foreign
    );
}

#[test]
fn stale_merge_needs_new_confirmation_and_committed_retry_is_read_only() {
    let f = Fixture::new(3);
    let stale = f.confirm(0, 1);
    let mut relocate = f.to(2, 2);
    relocate["newPath"] = json!(f.root);
    assert_eq!(f.apply(&relocate)["data"]["changed"], true);
    let before = f.original();
    assert_eq!(f.apply(&stale)["project_conflict"]["revision"], 4);
    assert_eq!(before, f.original());
    let mut fresh = f.confirm(0, 1);
    fresh["selectedPath"] = json!(f.paths[1]);
    UNCERTAIN.set(PRIMARY);
    assert_eq!(f.apply(&fresh)["outcome"], "unknown");
    let after = f.original();
    let result = f.apply(&fresh);
    assert_eq!(result["data"]["changed"], false);
    assert_eq!(result["data"]["merged"], true);
    assert_eq!(result["data"]["selectedPath"], fresh["selectedPath"]);
    assert_eq!(result["data"]["mergedProjectIds"], json!([f.ids[1]]));
    assert_eq!(f.original(), after);
    assert_eq!(f.apply(&f.to(1, 2))["error_code"], "project_already_merged");
}

#[test]
fn ambiguous_ids_and_symlinked_records_abort_merge_before_commit() {
    let f = Fixture::new(2);
    let request = f.confirm(0, 1);
    let before = f.original();
    let id = uuid::Uuid::new_v4().to_string();
    for (index, name) in [(0, id.clone()), (1, id.to_ascii_uppercase())] {
        let records = f.dir(index).join("records");
        fs::create_dir_all(&records).unwrap();
        fs::write(records.join(format!("{name}.json")), b"opaque").unwrap();
    }
    assert_eq!(
        f.apply(&request)["error_code"],
        "project_merge_duplicate_ids"
    );
    fs::rename(f.dir(1).join("records"), f.dir(1).join("saved")).unwrap();
    symlink(f.dir(1).join("saved"), f.dir(1).join("records")).unwrap();
    assert_eq!(f.apply(&request)["error_code"], "project_merge_scan_failed");
    assert_eq!(f.original(), before);
    assert_eq!(
        scan::validate_merge(&f.root, &[&Value::Null; 65]),
        Err("project_merge_capacity")
    );
}

#[test]
fn later_merge_flattens_members_and_never_moves_original_records() {
    let f = Fixture::new(3);
    for i in 0..3 {
        fs::create_dir_all(f.dir(i).join("records")).unwrap();
        fs::write(
            f.dir(i).join("records").join(format!("{}.json", f.ids[i])),
            format!("record-{i}"),
        )
        .unwrap();
    }
    assert_eq!(f.apply(&f.confirm(1, 2))["data"]["merged"], true);
    let mut input = f.to(0, 2);
    let conflict = f.apply(&input);
    input["mergeWith"] = json!(f.ids[1]);
    input["mergeRevision"] = conflict["project_conflict"]["revision"].clone();
    let result = f.apply(&input);
    assert_eq!(
        result["data"]["mergedProjectIds"],
        json!([f.ids[1], f.ids[2]])
    );
    let project_list = list(&f.root).unwrap();
    assert_eq!(project_list["data"].as_array().unwrap().len(), 1);
    for i in 0..3 {
        let scopes = resolve(&f.root, &json!({}), false, Some(&f.ids[i])).unwrap();
        assert_eq!(scopes.len(), 3);
        assert_eq!(
            fs::read_to_string(f.dir(i).join("records").join(format!("{}.json", f.ids[i])))
                .unwrap(),
            format!("record-{i}")
        );
    }
}

#[test]
fn merged_members_keep_history_receipts_and_reject_ambiguous_request_replay() {
    let f = Fixture::new(2);
    let fixture: Value = serde_json::from_str(include_str!("../record/original.json")).unwrap();
    let mut draft = fixture["draft"].clone();
    draft["scope"] = json!("project");
    let engine = Engine::open(f.root.clone()).unwrap();
    let queue = Arc::new(Coordinator::default());
    let call = |method: &str, input: &Value| {
        let mut ticket = queue.reserve();
        ticket.enter();
        engine.call(&mut ticket, method, std::slice::from_ref(input))
    };
    draft["project_path"] = json!(f.paths[0]);
    let first = call("store", &draft);
    draft["project_path"] = json!(f.paths[1]);
    let second = call("store", &draft);
    assert_ne!(first["data"]["id"], second["data"]["id"]);
    let mut edit = fixture["update"].clone();
    edit["scope"] = json!("project");
    edit["project_path"] = json!(f.paths[1]);
    edit["id"] = second["data"]["id"].clone();
    assert_eq!(call("update", &edit)["data"]["revision"], 2);
    assert_eq!(f.apply(&f.confirm(0, 1))["outcome"], "success");
    assert_eq!(
        call("store", &draft)["error_code"],
        "merged_request_conflict"
    );
    let query = json!({"scope":"project","project_path":f.paths[1]});
    assert_eq!(
        call("search", &query)["data"]["results"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let mut get = query.clone();
    get["id"] = edit["id"].clone();
    get["revision"] = json!(1);
    assert_eq!(call("get", &get)["data"]["content"], draft["content"]);
    assert_eq!(call("update", &edit)["data"]["revision"], 2);
    let mut forget = query;
    forget["id"] = edit["id"].clone();
    forget["expected_revision"] = json!(2);
    forget["request_id"] = json!(uuid::Uuid::new_v4().to_string());
    assert_eq!(call("forget", &forget)["outcome"], "success");
    assert_eq!(call("get", &get)["outcome"], "deleted");
}

#[test]
fn invalid_groups_leave_project_map_untouched_and_global_available() {
    let f = Fixture::new(2);
    let mut mapping = load(&f.root).unwrap();
    mapping["schema_version"] = json!(2);
    let (mut cycle, mut missing, mut legacy, mut duplicate) =
        (mapping.clone(), mapping.clone(), mapping.clone(), mapping);
    cycle["projects"][0]["merged_into"] = json!(f.ids[1]);
    cycle["projects"][1]["merged_into"] = json!(f.ids[0]);
    missing["projects"][0]["merged_into"] = json!(uuid::Uuid::new_v4().to_string());
    legacy["schema_version"] = json!(1);
    legacy["projects"][1]["merged_into"] = json!(f.ids[0]);
    duplicate["projects"][0]["canonical_path"] = json!(f.paths[1]);
    for invalid in [cycle, missing, legacy, duplicate] {
        fs::write(f.root.join(PRIMARY), invalid.to_string()).unwrap();
        assert_eq!(inspect(&f.root)["data"]["primary"]["status"], "invalid");
        assert_eq!(list(&f.root), Err(CORRUPT));
        assert_eq!(f.apply(&f.to(0, 1))["error_code"], CORRUPT);
        assert_eq!(
            resolve(&f.root, &json!({"scope":"global"}), false, None).unwrap()[0].key,
            "global"
        );
        assert_eq!(f.original(), invalid.to_string().as_bytes());
    }
}

#[test]
fn stale_target_is_not_replaced_when_its_mapping_has_moved() {
    let f = Fixture::new(2);
    let request = f.confirm(0, 1);
    let mut move_target = f.to(1, 1);
    move_target["newPath"] = json!(f.root);
    assert_eq!(f.apply(&move_target)["data"]["changed"], true);
    let before = f.original();
    assert_eq!(
        f.apply(&request)["error_code"],
        "project_merge_choice_stale"
    );
    assert_eq!(f.original(), before);
}

#[test]
fn simultaneous_relocations_to_one_destination_keep_the_second_identity() {
    let f = Fixture::new(2);
    let queue = Arc::new(Coordinator::default());
    let engine = Engine::open(f.root.clone()).unwrap();
    let calls: Vec<_> = (0..2)
        .map(|i| {
            let mut input = f.to(i, i);
            input["newPath"] = json!(f.root);
            (queue.reserve(), input)
        })
        .collect();
    let results = std::thread::scope(|s| {
        let work = calls
            .into_iter()
            .map(|(mut turn, input)| {
                let engine = &engine;
                s.spawn(move || {
                    turn.enter();
                    engine.call(&mut turn, "relinkProject", &[input])
                })
            })
            .collect::<Vec<_>>();
        work.into_iter()
            .map(|task| task.join().unwrap())
            .collect::<Vec<_>>()
    });
    queue.drain();
    assert_eq!(results[0]["outcome"], "success");
    assert_eq!(results[1]["error_code"], "project_path_in_use");
    assert_eq!(results[1]["project_conflict"]["projectId"], f.ids[0]);
    assert_eq!(
        list(&f.root).unwrap()["data"][1]["project_path"],
        json!(f.paths[1])
    );
}

#[test]
fn noncanonical_mapping_is_missing_and_not_its_own_ancestor() {
    let fixture = Fixture::new(1);
    let root = &fixture.root;
    let path = &fixture.paths[0];
    for suffix in ["/", "/./"] {
        let old = load(root).unwrap();
        let mut map = old.clone();
        map["revision"] = json!(old["revision"].as_u64().unwrap() + 1);
        map["projects"][0]["canonical_path"] = json!(format!("{}{suffix}", path.display()));
        persist(root, &old, &map).unwrap();
        assert_eq!(list(root).unwrap()["data"][0]["path_status"], "missing");
        let error = resolve(
            root,
            &json!({"scope":"project","project_path":path}),
            false,
            None,
        )
        .unwrap_err();
        assert_eq!(error["error_code"], "project_unregistered");
        assert!(error.get("project_candidates").is_none());
    }
}
