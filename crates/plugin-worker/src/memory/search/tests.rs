// Original tests/evaluation.test.ts, search-pagination.test.ts and memory-api.test.ts.
use super::*;
use crate::memory::validation::validate;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::collections::HashSet;

const NOW: i64 = 1_777_777_777_777;
#[cfg(test)]
fn row(id: &str, patch: Value) -> Value {
    let mut record = json!({
        "scope":"global","id":id,"revision":1,"type":"note","title":"Choice","topic":"storage",
        "summary":"中文 context","tags":[],"status":"active","pinned":false,
        "source":{"kind":"document","agent":"fixture","description":"Constructed sample"},
        "created_at":"2024-01-01T00:00:00.000Z","updated_at":"2024-01-01T00:00:00.000Z"
    });
    record
        .as_object_mut()
        .unwrap()
        .extend(patch.as_object().unwrap().clone());
    record
}
fn snapshot(records: Vec<Value>) -> Snapshot {
    Snapshot {
        key: "global".into(),
        generation: "1".into(),
        records,
        warnings: vec![],
    }
}
fn rows(n: usize) -> Snapshot {
    snapshot(
        (0..n)
            .rev()
            .map(|index| row(&format!("00000000-0000-4000-8000-{index:012}"), json!({})))
            .collect(),
    )
}
#[cfg(test)]
fn input(mut value: Value) -> Value {
    if value.get("scope").is_none() {
        value["scope"] = json!("global");
    }
    validate("search", value).unwrap()
}
#[cfg(test)]
fn ids(source: &Snapshot, filters: Value) -> Vec<String> {
    rank(std::slice::from_ref(source), &input(filters), NOW)
        .iter()
        .map(|h| h.value()["id"].as_str().unwrap().to_owned())
        .collect()
}
#[test]
fn query_weights_count_each_term_once_and_never_boost_unrelated_pins() {
    let source = snapshot(vec![
        row("s", json!({"summary":"PostgreSQL"})),
        row("p", json!({"pinned":true})),
        row("t", json!({"title":"PostgreSQL"})),
        row("a", json!({"topic":"PostgreSQL","tags":["tray"]})),
    ]);
    assert_eq!(
        ids(&source, json!({"queries":["PostgreSQL"]})),
        ["a", "t", "s"]
    );
    assert_eq!(
        ids(&source, json!({"queries":["Tray","PostgreSQL","tray"]})),
        ["a", "t", "s"]
    );
    assert!(ids(&source, json!({"queries":["unfindable"]})).is_empty());
    assert!(ids(&source, json!({"queries":["why should we"]})).is_empty());
    assert!(ids(&source, json!({"queries":["Constructed sample"]})).is_empty());
}
#[test]
fn browse_prefers_pins_then_recency_then_id() {
    let mut source = snapshot(vec![
        row("b", json!({})),
        row("a", json!({})),
        row("c", json!({"pinned":true})),
        row("d", json!({"updated_at":"2025-01-02T00:00:00.000Z"})),
    ]);
    assert_eq!(ids(&source, json!({})), ["c", "d", "a", "b"]);
    source.records.reverse();
    assert_eq!(ids(&source, json!({"queries":[]})), ["c", "d", "a", "b"]);
}
#[test]
fn filters_match_normalized_topics_and_all_tags_before_scoring() {
    let source = snapshot(vec![
        row("a", json!({"tags":["ＰＨＰ","Tray"]})),
        row("b", json!({"status":"archived"})),
        row("c", json!({"expires_at":"2000-01-01T00:00:00Z"})),
        row("d", json!({"scope":"project","projectId":"p"})),
    ]);
    assert_eq!(ids(&source, json!({})), ["a"]);
    assert_eq!(
        ids(&source, json!({"topic":"STORAGE","tags":["php","tray"]})),
        ["a"]
    );
    assert!(ids(&source, json!({"tags":["php","other"]})).is_empty());
    assert_eq!(ids(&source, json!({"include_expired":true})), ["a", "c"]);
    assert_eq!(ids(&source, json!({"status":"archived"})), ["b"]);
    assert_eq!(
        ids(&source, json!({"scope":"project","project_path":"/test"})),
        ["d"]
    );
    let expired = rank(
        std::slice::from_ref(&source),
        &input(json!({"include_expired":true})),
        NOW,
    )[1]
    .value();
    assert_eq!(expired["expired"], true);
    assert!(source.records[2].get("expired").is_none());
}
#[test]
fn han_bigrams_aliases_and_technical_identifiers_are_distinct() {
    let source = snapshot(vec![
        row("a", json!({"title":"托盘修复","tags":["Apple","tray"]})),
        row(
            "b",
            json!({"title":"Fix issue-913 with Node.js 22.1","topic":"helper/install"}),
        ),
    ]);
    for queries in [
        json!(["托盘"]),
        json!(["状态托盘"]),
        json!(["Apple tray"]),
        json!(["通知区域", "tray"]),
    ] {
        assert_eq!(ids(&source, json!({"queries":queries})), ["a"]);
    }
    for query in ["issue-913", "node.js", "22.1", "helper/install"] {
        assert_eq!(ids(&source, json!({"queries":[query]})), ["b"]);
    }
    for query in ["issue-91", "node", "helper"] {
        assert!(ids(&source, json!({"queries":[query]})).is_empty());
    }
}
#[test]
fn cursor_uses_original_js_fingerprint_and_binds_every_scope() {
    // Exact Base64URL from c39c72d searchPage with Date.now() pinned to NOW.
    const PIN: &str = "eyJ2IjoxLCJmaW5nZXJwcmludCI6IjNhOTZlZTk4ZWM3MzNkMDZkMDVmNmJhNjFkYjU1OGMyZGEyYTg3NTVlYmNlZjBmNjM3MGUyNjBiMDQ1NmJiYWYiLCJzY29wZXMiOltbImdsb2JhbCIsIjEiXSxbInByb2plY3Q6eCIsIjIiXV0sIm9mZnNldCI6MSwiYXNPZiI6MTc3Nzc3Nzc3Nzc3N30";
    let mut snapshots = [
        Snapshot {
            key: "project:x".into(),
            generation: "2".into(),
            ..rows(0)
        },
        snapshot(
            ["a", "b"]
                .map(|id| row(id, json!({"title":"SQL","topic":"Test","tags":["json"]})))
                .to_vec(),
        ),
    ];
    let mut filters = input(
        json!({"scope":"project","project_path":"/demo","queries":["SQL"],
        "type":"note","tags":["JSON"],"status":"active","topic":"Test","limit":1,
        "include_global":true,"include_expired":false}),
    );
    let run = |s: &[Snapshot], v: &Value| bounded(s, v, json!({}), 8192, NOW);
    assert_eq!(
        run(&snapshots, &filters).unwrap()["data"]["next_cursor"],
        PIN
    );
    filters["project_path"] = json!("/alias");
    filters["cursor"] = json!(PIN);
    snapshots.reverse();
    assert_eq!(
        run(&snapshots, &filters).unwrap()["data"]["results"][0]["id"],
        "b"
    );
    assert_eq!(run(&snapshots[..1], &filters), Err("cursor_invalid"));
    for (key, bad) in [
        ("asOf", json!(NOW + 1)),
        ("asOf", json!(-1)),
        ("offset", json!(3)),
        ("offset", json!(0.5)),
    ] {
        let mut malformed: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(PIN).unwrap()).unwrap();
        malformed[key] = bad;
        let mut changed = filters.clone();
        changed["cursor"] = json!(URL_SAFE_NO_PAD.encode(malformed.to_string()));
        assert_eq!(run(&snapshots, &changed), Err("cursor_invalid"));
    }
    let mut changed = filters.clone();
    changed["queries"] = json!(["other"]);
    assert_eq!(run(&snapshots, &changed), Err("cursor_invalid"));
    snapshots[0].generation = "3".into();
    assert_eq!(run(&snapshots, &filters), Err("cursor_invalid"));
}
#[test]
fn default_page_visits_each_hit_once_and_universe_preserves_all_hits() {
    let source = [rows(25)];
    let mut filters = input(json!({}));
    let mut seen = HashSet::new();
    loop {
        let reply = page(&source, &filters, json!({}));
        let results = reply["data"]["results"].as_array().unwrap();
        if seen.is_empty() {
            assert_eq!(results.len(), 8)
        }
        for hit in results {
            assert!(seen.insert(hit["id"].clone()));
        }
        let Some(cursor) = reply["data"].get("next_cursor") else {
            break;
        };
        filters["cursor"] = cursor.clone();
    }
    assert_eq!(seen.len(), 25);
    let graph = universe(&source, &input(json!({})), json!({}));
    assert_eq!(graph["data"]["truncated"], false);
    assert_eq!(graph["data"]["results"].as_array().unwrap().len(), 25);
}
#[test]
fn warnings_yield_to_valid_results_and_candidates_count_toward_budget() {
    let mut source = rows(3);
    source.warnings = vec![
        json!({"code":"record_schema_unsupported","id":"00000000-0000-4000-8000-000000000000"});
        120
    ];
    let filters = input(json!({}));
    let reply = page(&[source], &filters, json!({"unregistered":true}));
    assert_eq!(reply["outcome"], "partial");
    assert_eq!(reply["data"]["unregistered"], true);
    assert_eq!(reply["data"]["results"].as_array().unwrap().len(), 3);
    assert_eq!(
        reply["warnings"].as_array().unwrap().last().unwrap()["code"],
        "warnings_truncated"
    );
    assert!(wire_size(&reply).unwrap() <= 8192);
    let huge = json!({"unregistered":true,"project_candidates":["a".repeat(8200)]});
    assert_eq!(page(&[], &filters, huge)["error_code"], BUDGET);
}
#[test]
fn escaped_large_first_hit_omits_fields_without_modifying_the_cache_or_stalling() {
    let mut source = rows(3);
    for (index, ch) in ["😀", "\u{1}"].iter().enumerate() {
        let hit = &mut source.records[index];
        hit["pinned"] = json!(true);
        hit["summary"] = json!(ch.repeat(600));
        hit["topic"] = json!(ch.repeat(160));
        hit["tags"] = json!(vec![ch.repeat(64); 12]);
        hit["source"]["description"] = json!(ch.repeat(600));
        hit["source"]["uri"] = json!("x".repeat(2048));
    }
    let snapshots = [source];
    let mut filters = input(json!({"limit":20}));
    let mut seen = HashSet::new();
    loop {
        let reply = bounded(&snapshots, &filters, json!({}), 8192, NOW).unwrap();
        assert!(wire_size(&reply).unwrap() <= 8192);
        let hits = reply["data"]["results"].as_array().unwrap();
        assert!(!hits.is_empty());
        for hit in hits {
            assert!(seen.insert(hit["id"].clone()));
            if hit["pinned"] == true {
                assert_eq!(hit["metadata_omitted"][0], "source");
                assert!(hit.get("source").is_none());
            }
        }
        let Some(next) = reply["data"].get("next_cursor") else {
            break;
        };
        filters["cursor"] = next.clone();
    }
    assert_eq!(seen.len(), 3);
    assert!(snapshots[0].records[0].get("source").is_some());
    assert_eq!(
        bounded(&snapshots, &filters, json!({}), 40, NOW),
        Err(BUDGET)
    );
}

#[test]
fn subsequent_pages_keep_initial_expiration_cutoff() {
    let instant = chrono::DateTime::from_timestamp_millis(NOW + 1)
        .unwrap()
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let snapshots = [snapshot(vec![
        row("a", json!({})),
        row("b", json!({"expires_at":instant})),
    ])];
    let mut filters = input(json!({"limit":1}));
    let first = bounded(&snapshots, &filters, json!({}), 8192, NOW).unwrap();
    filters["cursor"] = first["data"]["next_cursor"].clone();
    let second = bounded(&snapshots, &filters, json!({}), 8192, NOW + 1000).unwrap();
    assert_eq!(second["data"]["results"][0]["id"], "b");
    assert_eq!(second["data"]["truncated"], false);
    let fresh = bounded(
        &snapshots,
        &input(json!({"limit":1})),
        json!({}),
        8192,
        NOW + 1000,
    )
    .unwrap();
    assert_eq!(fresh["data"]["truncated"], false);
}

#[test]
fn maximum_response_size_counts_the_whole_wire_document() {
    let mut source = rows(20);
    for hit in &mut source.records {
        hit["summary"] = json!("😀".repeat(600));
    }
    let snapshots = [source];
    let filters = input(json!({"limit":20}));
    let reply = bounded(&snapshots, &filters, json!({}), 100_000, NOW).unwrap();
    assert!(wire_size(&reply).unwrap() <= 32768);
    assert!(wire_size(&reply).unwrap() > 8192);
    assert_eq!(reply["data"]["truncated"], true);
    assert_eq!(
        bounded(&snapshots, &filters, json!({}), 0, NOW),
        Err(BUDGET)
    );
}
