use super::*;

const SECRET: &str = "PRIVATE_MEMORY_正文_QUERY_report";
const ID: &str = "123e4567-e89b-42d3-a456-426614174001";
const REQUEST: &str = "123e4567-e89b-42d3-a456-426614174002";

fn memory() -> Audit {
    let mut audit = Audit::default();
    audit.register(
        "ai-memory",
        &["search", "get", "store", "update", "forget"].map(|n| format!("flyenv_memory_{n}")),
    );
    audit
}

#[test]
fn search_retains_queries_filters_and_summaries_but_never_content_or_cursors() {
    let mut audit = memory();
    let args = json!({"scope":"project","project_path":"/example","queries":["没有命中","MCP"],
        "topic":"audit","tags":["mcp"],"limit":8,"cursor":SECRET,"content":SECRET,"extra":SECRET});
    let result = json!({"outcome":"success","data":{"results":[{"id":ID,"summary":"摘要","content":SECRET}],
        "truncated":true,"next_cursor":SECRET},"warnings":[{"code":"sample","content":SECRET}],"isError":false});
    audit.log(SEARCH, &args, &result, Duration::from_micros(7500), None);
    let mut rows = audit.list("ai-memory");
    let row = &rows[0];
    assert_eq!(row["duration_ms"], 8);
    assert_eq!(row["hit_count"], 1);
    assert_eq!(row["truncated"], true);
    assert_eq!(row["request"]["queries"], args["queries"]);
    assert_eq!(row["request"]["topic"], "audit");
    assert_eq!(row["request"]["cursor_provided"], true);
    assert_eq!(row["response"]["data"]["results"][0]["summary"], "摘要");
    assert_eq!(row["response"]["data"]["has_next_cursor"], true);
    assert!(row["response"]["data"].get("next_cursor").is_none());
    assert_eq!(row["response"]["warnings"], json!([{"code":"sample"}]));
    assert!(!row.to_string().contains(SECRET));
    rows[0]["response"] = Value::Null;
    assert_eq!(audit.list("ai-memory")[0]["response"]["isError"], false);
}

#[test]
fn all_detailed_methods_project_only_declared_fields() {
    let mut audit = memory();
    let args = json!({"scope":"global","id":ID,"revision":2,"request_id":REQUEST,"expected_revision":1,
        "title":"title","source":{"description":"test","content":SECRET},"content":SECRET,
        "reason":"补充记录","changes":{"summary":"更新摘要","content":SECRET,"nested":[{"content":SECRET}]}});
    let result = json!({"outcome":"success","data":{"id":ID,"revision":2,"content":SECRET}});
    for name in ["get", "store", "update", "forget"] {
        audit.log(
            &format!("flyenv_memory_{name}"),
            &args,
            &result,
            Duration::ZERO,
            None,
        );
    }
    let rows = audit.list("ai-memory");
    assert!(!rows.to_string().contains(SECRET));
    assert!(!rows.to_string().contains("\"content\""));
    assert_eq!(
        rows[0]["request"],
        json!({"scope":"global","id":ID,"revision":2})
    );
    assert_eq!(rows[1]["request"]["source"], json!({"description":"test"}));
    assert_eq!(rows[2]["request"]["changes"]["summary"], "更新摘要");
    assert_eq!(rows[2]["response"]["data"]["revision"], 2);
    assert_eq!(
        rows[3]["request"],
        json!({"scope":"global","id":ID,"request_id":REQUEST,"expected_revision":1})
    );
}

#[test]
fn volatile_scope_error_and_file_metadata_use_separate_allowlists() {
    let mut audit = memory();
    let args = json!({"request_id":REQUEST,"queries":[SECRET],"content":SECRET});
    let result = json!({"outcome":"failed","error_code":"project_unregistered","data":{"id":ID,"revision":3,"summary":SECRET}});
    let client = json!({"name":"Codex","version":"0.167.0","token":SECRET});
    let elapsed = Duration::from_micros(7400);
    audit.log(SEARCH, &args, &result, elapsed, Some(&client));
    let rows = audit.list("ai-memory");
    assert_eq!(rows[0]["error_code"], "project_unregistered");
    assert_eq!(rows[0]["response"]["error_code"], "project_unregistered");
    let mut disk = metadata(SEARCH, &args, &result, elapsed, Some(&client));
    assert!(
        disk.as_object_mut()
            .unwrap()
            .remove("time")
            .unwrap()
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
    assert_eq!(
        disk,
        json!({"args":{},"success":false,"outcome":"failed","error":"operation_failed",
        "duration_ms":7,"id":ID,"request_id":REQUEST,"revision":3,
        "client":{"name":"codex","version":"0.167.0","source":"self-reported"}})
    );
    for outcome in [
        "success",
        "already_deleted",
        "partial",
        "cancelled",
        "disabled",
        "unknown",
        "busy",
        "failed",
        "deleted",
        "conflict",
    ] {
        let row = metadata(SEARCH, &args, &json!({"outcome":outcome}), elapsed, None);
        assert_eq!(row["outcome"], outcome);
        assert_eq!(
            row["success"],
            matches!(outcome, "success" | "already_deleted")
        );
        assert!(!row.to_string().contains(SECRET));
    }
}

#[test]
fn unknown_and_other_plugins_do_not_retain_arbitrary_inputs() {
    let mut audit = Audit::default();
    audit.register("fixture", &["fixture_write".into()]);
    let args = json!({"id":SECRET,"request_id":SECRET,"nested":{"content":SECRET}});
    let result = json!({"outcome":SECRET,"error_code":SECRET,"revision":9007199254740992_u64,
        "id":"123e4567-e89b-02d3-a456-426614174001","data":{"id":ID,"hits":[SECRET,SECRET],"summary":SECRET}});
    let client = json!({"name":SECRET,"version":"0.1.00001"});
    for name in ["fixture_write", SECRET] {
        audit.log(name, &args, &result, Duration::ZERO, Some(&client));
        let disk = metadata(name, &args, &result, Duration::ZERO, Some(&client));
        assert!(!disk.to_string().contains(SECRET));
    }
    assert_eq!(audit.owner(SECRET), None);
    assert_eq!(audit.rows[1]["tool"], "unknown_tool");
    for row in &audit.rows {
        assert_eq!(row["request"], json!({}));
        assert_eq!(
            row["response"],
            json!({"outcome":"failed","error_code":"operation_failed"})
        );
        assert_eq!(row["hit_count"], 2);
        assert_eq!(
            row["client"],
            json!({"name":"other","source":"self-reported"})
        );
        assert!(row.get("id").is_none() && row.get("revision").is_none());
        assert!(!row.to_string().contains(SECRET));
    }
}

#[test]
fn sequence_is_global_and_eviction_and_restart_are_volatile() {
    let mut audit = memory();
    let args = json!({"id":ID});
    for i in 0..201 {
        audit.log(
            SEARCH,
            &args,
            &json!({"outcome":"success"}),
            Duration::from_millis(i),
            None,
        );
    }
    let rows = audit.list("ai-memory");
    assert_eq!(rows.as_array().unwrap().len(), 200);
    assert_eq!(rows[0]["duration_ms"], 1);
    assert_eq!(rows[0]["id"], ID);
    assert_eq!(rows[0]["call_id"], 2);
    assert_eq!(rows[199]["call_id"], 201);
    audit.register("other", &[SEARCH.into()]);
    audit.log(
        SEARCH,
        &args,
        &json!({"outcome":"disabled","error_code":"tool_disabled"}),
        Duration::ZERO,
        None,
    );
    assert_eq!(audit.list("ai-memory").as_array().unwrap().len(), 199);
    assert_eq!(audit.list("other")[0]["call_id"], 202);
    assert_eq!(audit.list("other")[0]["error_code"], "tool_disabled");
    assert_eq!(memory().list("ai-memory"), json!([]));
}
