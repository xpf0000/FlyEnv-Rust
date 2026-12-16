use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::{MetadataExt, symlink},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};
struct Worker(Child, ChildStdin, BufReader<ChildStdout>);
impl Worker {
    fn new() -> Self {
        let mut c = Command::new(env!("CARGO_BIN_EXE_flyenv-plugin-worker"))
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = c.stdin.take().unwrap();
        let output = c.stdout.take().unwrap();
        Self(c, input, BufReader::new(output))
    }
    fn call(&mut self, method: &str, args: Value) -> Value {
        writeln!(self.1, "{}", json!({"id":7,"method":method,"args":args})).unwrap();
        let mut line = String::new();
        self.2.read_line(&mut line).unwrap();
        let result: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(result["id"], 7);
        result
    }
    fn open(&mut self, root: &Path) -> Value {
        self.call(
            "initialize",
            json!({"pluginId":"ai-memory","moduleId":"ai-memory","dataRoot":root,
            "installGeneration":"original","workerGeneration":uuid::Uuid::new_v4().to_string()}),
        )
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test]
fn competing_process_and_crash_recovery() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let lock = root.join(".flyenv-owner.lock");
    let mut first = Worker::new();
    assert_eq!(
        first.call("runtimeInfo", json!([]))["error"],
        "plugin_not_ready"
    );
    assert_eq!(first.open(&root)["result"], true);
    let inode = lock.metadata().unwrap().ino();
    assert_eq!(Worker::new().open(&root)["error"], "owner_busy");
    assert_eq!(first.open(&root)["error"], "plugin_invalid_method");
    assert_eq!(
        first.call("constructor", json!([]))["error"],
        "plugin_invalid_method"
    );
    assert_eq!(
        first.call("runtimeInfo", json!([]))["result"]["data"]["dataRoot"],
        root.to_str().unwrap()
    );
    drop(first);
    let mut next = Worker::new();
    assert_eq!(next.open(&root)["result"], true);
    assert_eq!(next.call("close", Value::Null)["result"], true);
    assert!(next.0.wait().unwrap().success());
    assert_eq!(lock.metadata().unwrap().ino(), inode);
}
#[test]
fn swapped_lock_and_unfinished_restore_fail_closed() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("test");
    fs::create_dir(&root).unwrap();
    let lock = root.join(".flyenv-owner.lock");
    let mut worker = Worker::new();
    assert_eq!(worker.open(&root)["result"], true);
    let old = root.join("old");
    fs::rename(&lock, &old).unwrap();
    symlink(&old, &lock).unwrap();
    assert_eq!(
        worker.call("runtimeInfo", json!([]))["error"],
        "data_root_unavailable"
    );
    assert_eq!(Worker::new().open(&root)["error"], "data_root_unavailable");
    drop(worker);
    fs::remove_file(&lock).unwrap();
    fs::rename(old, &lock).unwrap();
    fs::write(root.with_file_name(".test.memory-restore.json"), "{}").unwrap();
    assert_eq!(
        Worker::new().open(&root)["error"],
        "restore_recovery_required"
    );
}

#[test]
fn durable_scopes_registered_only_on_write_and_reopened_by_id() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let project = root.join("project");
    let child = project.join("child");
    fs::create_dir_all(&child).unwrap();
    let alias = root.join("alias");
    symlink(&project, &alias).unwrap();
    let data: Value =
        serde_json::from_str(include_str!("../src/memory/record/original.json")).unwrap();
    let mut first = Worker::new();
    assert_eq!(first.open(&root)["result"], true);
    let global = first.call("store", json!([data["draft"]]));
    assert_eq!(global["result"]["data"]["id"], data["update"]["id"]);
    assert!(!root.join("projects.json").exists());
    let mut draft = data["draft"].clone();
    draft["scope"] = json!("project");
    draft["project_path"] = json!(project);
    let created = first.call("store", json!([draft]));
    assert_eq!(created["result"]["outcome"], "success", "{created}");
    assert_ne!(
        created["result"]["data"]["id"],
        global["result"]["data"]["id"]
    );
    draft["project_path"] = json!(alias);
    assert_eq!(first.call("store", json!([draft])), created);
    draft["project_path"] = json!(child);
    let blocked = first.call("store", json!([draft]));
    assert_eq!(
        blocked["result"]["error_code"],
        "project_selection_required"
    );
    assert_eq!(
        blocked["result"]["project_candidates"][0]["project_path"],
        json!(project)
    );
    draft["create_project"] = json!(true);
    assert_eq!(
        first.call("store", json!([draft]))["result"]["outcome"],
        "success"
    );
    let rows = first.call("listProjects", json!([]));
    assert_eq!(rows["result"]["data"].as_array().unwrap().len(), 2);
    let project_id = &rows["result"]["data"][0]["projectId"];
    drop(first);
    fs::rename(&project, root.join("moved")).unwrap();
    let mut next = Worker::new();
    assert_eq!(next.open(&root)["result"], true);
    assert_eq!(
        next.call("listProjects", json!([]))["result"]["data"][0]["path_status"],
        "missing"
    );
    let read = next.call(
        "callForProject",
        json!([project_id,"get",{"id":created["result"]["data"]["id"]}]),
    );
    assert_eq!(read["result"]["data"]["content"], data["draft"]["content"]);
    fs::remove_file(root.join("projects.json")).unwrap();
    assert_eq!(
        next.call("listProjects", json!([]))["result"]["error_code"],
        "project_registry_missing"
    );
    assert_eq!(
        next.call(
            "get",
            json!([{"scope":"global","id":global["result"]["data"]["id"]}])
        )["result"]["data"]["content"],
        data["draft"]["content"]
    );
}
#[test]
fn metadata_search_invalidation_and_forget_replay() {
    let root = tempfile::tempdir().unwrap();
    let data: Value =
        serde_json::from_str(include_str!("../src/memory/record/original.json")).unwrap();
    let mut worker = Worker::new();
    assert_eq!(
        worker.open(&root.path().canonicalize().unwrap())["result"],
        true
    );
    let mut draft = data["draft"].clone();
    let first = worker.call("store", json!([draft]));
    let id = &first["result"]["data"]["id"];
    draft["request_id"] = json!(uuid::Uuid::new_v4().to_string());
    draft["title"] = json!("开发环境");
    assert_eq!(
        worker.call("store", json!([draft]))["result"]["isError"],
        false
    );
    let q = json!({"scope":"global","limit":1});
    let page = worker.call("search", json!([q]));
    let cursor = &page["result"]["data"]["next_cursor"];
    assert!(cursor.is_string(), "{page}");
    let next = json!({"scope":"global","limit":1,"cursor":cursor});
    let second = worker.call("search", json!([next]));
    assert_ne!(
        page["result"]["data"]["results"][0]["id"],
        second["result"]["data"]["results"][0]["id"]
    );
    assert_eq!(
        worker.call("update", json!([data["update"]]))["result"]["data"]["revision"],
        2
    );
    assert_eq!(
        worker.call("search", json!([next]))["result"]["error_code"],
        "cursor_invalid"
    );
    let hits = worker.call("universe", json!([{"scope":"global","queries":["环境"]}]));
    assert_eq!(
        hits["result"]["data"]["results"][0]["title"], "开发环境",
        "{hits}"
    );
    assert!(!hits.to_string().contains("body_ref") && !hits.to_string().contains("原始文字"));
    let forget = json!({"scope":"global","id":id,"expected_revision":2,"request_id":uuid::Uuid::new_v4().to_string()});
    let result = worker.call("forget", json!([forget]));
    assert_eq!(result["result"]["isError"], false, "{result}");
    assert_eq!(
        worker.call("forget", json!([forget]))["result"]["isError"],
        false
    );
    assert_eq!(
        worker.call("get", json!([{"scope":"global","id":id,"revision":1}]))["result"]["outcome"],
        "deleted"
    );
    let all = worker.call("search", json!([{"scope":"global"}]));
    assert_eq!(
        all["result"]["data"]["results"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn cached_hit_cannot_cross_a_replaced_scope() {
    let root = tempfile::tempdir().unwrap();
    let data: Value =
        serde_json::from_str(include_str!("../src/memory/record/original.json")).unwrap();
    let mut worker = Worker::new();
    assert_eq!(
        worker.open(&root.path().canonicalize().unwrap())["result"],
        true
    );
    let query = json!([{"scope":"global"}]);
    assert_eq!(
        worker.call("search", query.clone())["result"]["data"]["results"],
        json!([])
    );
    assert_eq!(
        worker.call("store", json!([data["draft"]]))["result"]["isError"],
        false
    );
    assert_eq!(
        worker.call("search", query.clone())["result"]["data"]["results"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    fs::rename(root.path().join("global"), root.path().join("previous")).unwrap();
    fs::create_dir(root.path().join("global")).unwrap();
    assert_eq!(
        worker.call("search", query)["result"]["data"]["results"],
        json!([])
    );
}
