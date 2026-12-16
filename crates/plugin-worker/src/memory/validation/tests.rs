// Ported from plugins/ai-memory/tests/{validation,memory-api,record-store}.test.ts.
use super::*;

const ID: &str = "03fc77bf-773a-40f4-9461-9e69d2db1d9f";

fn draft() -> Value {
    json!({
        "scope":"global", "type":"decision", "topic":"storage", "title":"Choice",
        "summary":"Use files", "tags":[" JSON ", "json"], "content":"Evidence",
        "source":{"kind":"user_statement","agent":"test","description":"Explicit fixture choice"},
        "request_id":ID
    })
}

fn reject(method: &str, input: Value) {
    assert_eq!(validate(method, input), Err("invalid_input"));
}

#[test]
fn store_preserves_utf8_body_and_counts_metadata_in_codepoints() {
    let mut input = draft();
    input["title"] = json!("😀".repeat(120));
    input["content"] = json!("😀".repeat(4096));
    let parsed = validate("store", input.clone()).unwrap();
    assert_eq!(parsed["content"], input["content"]);
    assert_eq!(parsed["tags"], json!(["json"]));
    assert_eq!(parsed["status"], "active");
    assert_eq!(parsed["pinned"], false);
    for key in ["content", "title"] {
        let mut over = input.clone();
        over[key] = json!(format!("{}中", input[key].as_str().unwrap()));
        reject("store", over);
    }
    input["content"] = json!("\u{feff}原始文字\n🙂 ");
    input["title"] = json!("\u{feff} Title\u{85} ");
    input["source"]["agent"] = json!(" test ");
    input["tags"] = json!([" ＪＳＯＮ ", "json", "É", "e\u{301}", "別"]);
    let parsed = validate("store", input.clone()).unwrap();
    assert_eq!(parsed["content"], input["content"]);
    assert_eq!(parsed["title"], "Title\u{85}");
    assert_eq!(parsed["source"]["agent"], "test");
    assert_eq!(parsed["tags"], json!(["json", "é", "別"]));
    assert!(serde_json::from_str::<Value>(r#"{"content":"broken\ud800"}"#).is_err());
}

#[test]
fn draft_fields_and_evidence_are_required_and_bounded() {
    for key in [
        "summary",
        "tags",
        "source",
        "type",
        "title",
        "topic",
        "content",
        "request_id",
    ] {
        let mut input = draft();
        input.as_object_mut().unwrap().remove(key);
        reject("store", input);
    }
    for (key, bad) in [
        ("summary", json!("中".repeat(601))),
        ("tags", json!(vec!["tag"; 13])),
        ("source", json!({"kind":"document","agent":"test"})),
        (
            "source",
            json!({"kind":"invented","agent":"test","description":"x"}),
        ),
        (
            "source",
            json!({"kind":"document","agent":"test","description":"x","extra":false}),
        ),
        ("type", json!("unknown")),
        ("title", json!("  ")),
        ("request_id", json!("secret text")),
        ("body_ref", json!("../../secret")),
        ("content", json!("a\0b")),
        ("pinned", Value::Null),
        ("status", Value::Null),
        ("create_project", json!(false)),
    ] {
        let mut input = draft();
        input[key] = bad;
        reject("store", input);
    }
}

#[test]
fn scopes_never_fall_back_or_accept_body_cursors() {
    for input in [
        json!({"scope":"global","project_path":"/tmp/project","id":ID}),
        json!({"scope":"project","project_path":"./project","id":ID}),
        json!({"scope":"project","project_path":"/tmp/\0bad","id":ID}),
        json!({"id":ID}),
        json!({"scope":"global","id":ID,"cursor":"body-next"}),
        json!({"scope":"global","id":ID,"revision":0}),
    ] {
        reject("get", input);
    }
    reject("search", json!({"scope":"global","include_global":false}));
    let get = json!({"scope":"project","project_path":"/tmp/项目 a ","id":ID.to_uppercase()});
    let parsed = validate("get", get).unwrap();
    assert_eq!(parsed["id"], ID);
    assert_eq!(parsed["project_path"], "/tmp/项目 a ");
    let mut store = draft();
    store["scope"] = json!("project");
    store["project_path"] = json!("/tmp/项目");
    store["create_project"] = json!(true);
    assert_eq!(validate("store", store).unwrap()["create_project"], true);
}

#[test]
fn update_and_forget_protect_identity_and_revision() {
    let forget = json!({"scope":"global","id":ID,"expected_revision":2,"request_id":ID});
    assert_eq!(validate("forget", forget.clone()).unwrap(), forget);
    let mut update = forget.clone();
    update["reason"] = json!(" Confirmed ");
    update["changes"] = json!({"status":"archived","expires_at":null});
    let parsed = validate("update", update.clone()).unwrap();
    assert_eq!(parsed["reason"], "Confirmed");
    assert_eq!(parsed["changes"], update["changes"]);
    reject("forget", update.clone());
    for (key, value) in [
        ("reason", json!("")),
        ("expected_revision", json!(0)),
        ("changes", json!({})),
        ("changes", json!({"id":ID})),
        ("changes", json!({"content":"😀".repeat(4097)})),
    ] {
        let mut bad = update.clone();
        bad[key] = value;
        reject("update", bad);
    }
    for n in [
        json!(1.1),
        json!(0),
        json!("2"),
        json!(MAX_INTEGER + 1),
        Value::Null,
    ] {
        let mut bad = forget.clone();
        bad["expected_revision"] = n;
        reject("forget", bad);
    }
    let get = json!({"scope":"global","id":ID,"revision":2.0});
    assert_eq!(validate("get", get).unwrap()["revision"], 2);
    for bad in [
        ID.replace("40f4", "00f4"),
        ID.replace("9461", "7461"),
        ID.replace('-', ""),
        format!(" {ID}"),
    ] {
        assert!(!is_uuid(&bad));
    }
}

#[test]
fn search_applies_budgets_before_trimming_and_preserves_query_order() {
    let search = json!({"scope":"global"});
    assert_eq!(validate("search", search.clone()).unwrap()["limit"], 8);
    for (key, value) in [
        ("limit", json!(21)),
        ("limit", json!(f64::NAN)),
        ("queries", json!(["x".repeat(241)])),
        ("queries", json!(vec!["x"; 9])),
        ("queries", json!([" "])),
        ("cursor", json!({})),
        ("cursor", json!(" ".repeat(4097))),
        ("include_expired", json!("yes")),
    ] {
        let mut bad = search.clone();
        bad[key] = value;
        reject("search", bad);
    }
    let project = json!({"scope":"project","project_path":"/tmp/project","include_global":true,
        "limit":20,"queries":[" Test ","Test","项目"],"tags":["ＰＨＰ","php"],"cursor":" token "});
    let parsed = validate("search", project).unwrap();
    assert_eq!(parsed["queries"], json!(["Test", "Test", "项目"]));
    assert_eq!(parsed["tags"], json!(["php"]));
    assert_eq!(parsed["cursor"], "token");
}

#[test]
fn timestamps_are_utc_with_valid_calendar_dates_and_canonical_milliseconds() {
    let mut input = draft();
    input["occurred_at"] = Value::Null;
    for (suffix, expected) in [("", "000"), (".1", "100"), (".02", "020"), (".123", "123")] {
        input["expires_at"] = json!(format!(" 2024-02-29T12:13:14{suffix}Z "));
        let parsed = validate("store", input.clone()).unwrap();
        assert_eq!(
            parsed["expires_at"],
            format!("2024-02-29T12:13:14.{expected}Z")
        );
        assert_eq!(parsed.get("occurred_at"), Some(&Value::Null));
    }
    for bad in [
        "tomorrow",
        "2023-02-29T00:00:00Z",
        "2024-01-01T24:00:00Z",
        "2024-01-01T00:00:60Z",
        "2024-01-01T00:00:00.1234Z",
        "2024-01-01T00:00:00+00:00",
    ] {
        input["expires_at"] = json!(bad);
        reject("store", input.clone());
    }
}

#[test]
fn persisted_metadata_rejects_raw_content_and_noncanonical_creation_time() {
    let mut snapshot = validate("store", draft()).unwrap();
    for key in ["scope", "content", "request_id"] {
        snapshot.as_object_mut().unwrap().remove(key);
    }
    snapshot["change_reason"] = json!("initial");
    snapshot["created_at"] = json!("2024-01-01T00:00:00.000Z");
    snapshot["updated_at"] = snapshot["created_at"].clone();
    assert_eq!(check_metadata(&snapshot), Ok(()));
    for (field, bad) in [
        ("content", json!("private")),
        ("extra", json!(true)),
        ("created_at", json!("2024-01-01T00:00:00Z")),
        ("tags", json!([true])),
        ("pinned", Value::Null),
    ] {
        let mut copy = snapshot.clone();
        copy[field] = bad;
        assert_eq!(check_metadata(&copy), Err("record_corrupt"));
    }
}
