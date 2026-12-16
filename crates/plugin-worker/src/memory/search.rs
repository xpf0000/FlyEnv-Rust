//! AM10–11. Snapshots contain current SearchHit projections, never Markdown,
//! receipts, or paths. Cursor validation occurs before ranking the records.
mod cursor;
mod rank;

use chrono::Utc;
use cursor::Cursor;
use rank::rank;
use serde_json::{Value, json};

#[derive(Clone)]
pub(super) struct Snapshot {
    pub key: String,
    pub generation: String,
    pub records: Vec<Value>,
    pub warnings: Vec<Value>,
}

const BUDGET: &str = "response_budget_exceeded";
const WARNINGS: usize = 100;

fn warnings(snapshots: &[Snapshot]) -> impl Iterator<Item = &Value> {
    snapshots.iter().flat_map(|snapshot| &snapshot.warnings)
}

fn result(data: Value, warnings: Vec<Value>) -> Value {
    let partial = !warnings.is_empty();
    let mut result = json!({"outcome":if partial {"partial"} else {"success"}});
    result["data"] = data;
    if partial {
        result["warnings"] = Value::Array(warnings);
    }
    result
}

/// The native browser needs every matching point for the current graph.
pub(super) fn universe(snapshots: &[Snapshot], input: &Value, mut extra: Value) -> Value {
    let hits = rank(snapshots, input, Utc::now().timestamp_millis());
    extra["results"] = Value::Array(hits.iter().map(|hit| hit.value()).collect());
    extra["truncated"] = Value::Bool(false);
    result(extra, warnings(snapshots).take(WARNINGS).cloned().collect())
}

pub(super) fn page(snapshots: &[Snapshot], input: &Value, extra: Value) -> Value {
    bounded(snapshots, input, extra, 8192, Utc::now().timestamp_millis())
        .unwrap_or_else(super::failure)
}

fn wire_size(value: &Value) -> Result<usize, &'static str> {
    serde_json::to_vec(value)
        .map(|v| v.len())
        .map_err(|_| BUDGET)
}

fn bounded(
    snapshots: &[Snapshot],
    input: &Value,
    mut extra: Value,
    budget: usize,
    now: i64,
) -> Result<Value, &'static str> {
    let budget = budget.min(32768);
    if budget == 0 {
        return Err(BUDGET);
    }
    let limit = input["limit"]
        .as_u64()
        .filter(|n| (1..=20).contains(n))
        .ok_or("invalid_input")? as usize;
    let cursor = Cursor::read(snapshots, input, now).ok_or("cursor_invalid")?;
    let hits = rank(snapshots, input, cursor.as_of);
    let remaining = hits.get(cursor.offset..).ok_or("cursor_invalid")?;
    let selected = remaining
        .iter()
        .take(limit)
        .map(|hit| hit.value())
        .collect();
    extra["results"] = Value::Array(selected);
    let warnings: Vec<_> = warnings(snapshots).take(WARNINGS + 1).cloned().collect();
    let mut reply = result(extra, warnings);
    let mut next = cursor.offset + limit.min(remaining.len());
    update_cursor(&mut reply, &cursor, next, hits.len())?;
    shrink_warnings(&mut reply, budget)?;
    while next > cursor.offset + 1 && wire_size(&reply)? > budget {
        reply["data"]["results"].as_array_mut().ok_or(BUDGET)?.pop();
        next -= 1;
        update_cursor(&mut reply, &cursor, next, hits.len())?;
    }
    // 9082a1d4: always let a valid oversized first result advance the
    // cursor. Omit metadata only on the wire, without changing the cache.
    for field in ["source", "summary", "tags", "topic"] {
        if remaining.is_empty() || wire_size(&reply)? <= budget {
            break;
        }
        let first = reply["data"]["results"][0].as_object_mut().ok_or(BUDGET)?;
        first
            .entry("metadata_omitted")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(BUDGET)?
            .push(Value::from(field));
        match field {
            "source" => {
                first.remove(field);
            }
            "tags" => {
                first.insert(field.into(), json!([]));
            }
            _ => {
                first.insert(field.into(), json!(""));
            }
        }
    }
    if wire_size(&reply)? > budget {
        return Err(BUDGET);
    }
    Ok(reply)
}

fn update_cursor(
    reply: &mut Value,
    cursor: &Cursor,
    next: usize,
    total: usize,
) -> Result<(), &'static str> {
    reply["data"]["truncated"] = Value::Bool(next < total);
    if next < total {
        reply["data"]["next_cursor"] = Value::from(cursor.encode(next)?);
    }
    Ok(())
}

// Deduct each removed warning plus its comma from the measured envelope,
// avoiding up to 100 repeated serializations of the same large hit list.
fn shrink_warnings(reply: &mut Value, budget: usize) -> Result<(), &'static str> {
    let Some(count) = reply["warnings"].as_array().map(Vec::len) else {
        return Ok(());
    };
    if count <= WARNINGS && wire_size(reply)? <= budget {
        return Ok(());
    }
    {
        let items = reply["warnings"].as_array_mut().ok_or(BUDGET)?;
        items.pop();
        items.push(json!({"code":"warnings_truncated"}));
    }
    let mut size = wire_size(reply)?;
    let items = reply["warnings"].as_array_mut().ok_or(BUDGET)?;
    while size > budget && items.len() > 1 {
        let removed = items.remove(items.len() - 2);
        size -= wire_size(&removed)? + 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
