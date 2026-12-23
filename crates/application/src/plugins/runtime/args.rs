//! Pre-approval check for the five pinned AI Memory schemas (c39c72d).
//! Mirror PluginMCPRegistry's Ajv check only. The worker separately enforces
//! canonical paths, UUID version/variant, UTF-8 body bytes and mutation rules.
use chrono::NaiveDate;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

// ajv-formats 3.0.1 accepts an optional case-insensitive URN prefix.
fn uuid(text: &str) -> bool {
    let text = match text.split_at_checked(9) {
        Some((prefix, rest)) if prefix.eq_ignore_ascii_case("urn:uuid:") => rest,
        _ => text,
    };
    text.len() == 36 && uuid::Uuid::try_parse_ascii(text.as_bytes()).is_ok()
}

// Match ajv-formats' full date-time, including compact offsets and leap seconds.
fn timestamp(text: &str) -> bool {
    static PATTERN: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(concat!(
            r"^([0-9]{4}-[0-9]{2}-[0-9]{2})[tT\s\u{FEFF}&&[^\u{0085}]]",
            r"([0-9]{2}):([0-9]{2}):([0-9]{2}(?:\.[0-9]+)?)",
            r"(?:[Zz]|([+-])([0-9]{2})(?::?([0-9]{2}))?)$"
        ))
        .ok()
    });
    let Some(parts) = PATTERN.as_ref().and_then(|pattern| pattern.captures(text)) else {
        return false;
    };
    if NaiveDate::parse_from_str(&parts[1], "%Y-%m-%d").is_err() {
        return false;
    }
    let digits = |i| {
        parts
            .get(i)
            .and_then(|v| v.as_str().parse::<i32>().ok())
            .unwrap_or(0)
    };
    let (hour, minute) = (digits(2), digits(3));
    let (offset_h, offset_m) = (digits(6), digits(7));
    let Ok(second) = parts[4].parse::<f64>() else {
        return false;
    };
    if offset_h > 23 || offset_m > 59 {
        return false;
    }
    if hour <= 23 && minute <= 59 && second < 60.0 {
        return true;
    }
    let sign = if parts.get(5).is_some_and(|v| v.as_str() == "-") {
        -1
    } else {
        1
    };
    let utc_minute = minute - offset_m * sign;
    let utc_hour = hour - offset_h * sign - i32::from(utc_minute < 0);
    matches!(utc_hour, 23 | -1) && matches!(utc_minute, 59 | -1) && second < 61.0
}

fn object(schema: &Value, value: &Value) -> bool {
    let (Some(fields), Some(properties)) = (value.as_object(), schema["properties"].as_object())
    else {
        return false;
    };
    if schema["additionalProperties"] != false
        || fields.len() < schema["minProperties"].as_u64().unwrap_or(0) as usize
    {
        return false;
    }
    if let Some(required) = schema["required"].as_array()
        && !required
            .iter()
            .all(|key| key.as_str().is_some_and(|k| fields.contains_key(k)))
    {
        return false;
    }
    fields
        .iter()
        .all(|(key, v)| properties.get(key).is_some_and(|rule| field(rule, v)))
}

fn field(rule: &Value, value: &Value) -> bool {
    if let Some(options) = rule["anyOf"].as_array() {
        return options.iter().any(|option| field(option, value));
    }
    match rule["type"].as_str() {
        Some("object") => object(rule, value),
        Some("null") => value.is_null(),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.as_f64().is_some_and(|n| {
            n.fract() == 0.0
                && rule["minimum"].as_f64().is_none_or(|min| n >= min)
                && rule["maximum"].as_f64().is_none_or(|max| n <= max)
        }),
        Some("array") => value.as_array().is_some_and(|items| {
            rule["maxItems"]
                .as_u64()
                .is_none_or(|max| items.len() as u64 <= max)
                && items.iter().all(|item| field(&rule["items"], item))
        }),
        Some("string") => value.as_str().is_some_and(|text| {
            // Ajv counts Unicode code points, including astral symbols as one.
            let count = text.chars().count() as u64;
            rule["minLength"].as_u64().is_none_or(|min| count >= min)
                && rule["maxLength"].as_u64().is_none_or(|max| count <= max)
                && rule["enum"]
                    .as_array()
                    .is_none_or(|values| values.contains(value))
                && match rule["format"].as_str() {
                    None => true,
                    Some("uuid") => uuid(text),
                    Some("date-time") => timestamp(text),
                    _ => false,
                }
        }),
        _ => false,
    }
}

pub(super) fn valid(schema: &Value, args: &Value) -> bool {
    // The shared allOf in core/schema.ts uses key presence, even for false.
    let scoped = match args["scope"].as_str() {
        Some("global") => ["project_path", "include_global", "create_project"]
            .iter()
            .all(|key| args.get(*key).is_none()),
        Some("project") => args.get("project_path").is_some(),
        _ => false,
    };
    scoped && schema["type"] == "object" && object(schema, args)
}

#[cfg(test)]
mod tests {
    use super::{super::MANIFEST, valid};
    use serde_json::{Value, json};
    const ID: &str = "123e4567-e89b-42d3-a456-426614174000";
    fn check(method: &str, args: &Value) -> bool {
        let tool = MANIFEST.as_ref().unwrap()["mcp"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["method"] == method)
            .unwrap();
        valid(&tool["inputSchema"], args)
    }
    fn draft() -> Value {
        json!({"scope":"global","type":"fact","topic":"topic","title":"title","summary":"summary",
            "tags":[],"content":"body","source":{"kind":"document","agent":"test","description":"local"},
            "request_id":ID})
    }
    fn update(changes: Value) -> Value {
        json!({"scope":"global","id":ID,"expected_revision":1,"request_id":ID,"reason":"change","changes":changes})
    }
    #[test]
    fn five_schemas_reject_extra_keys_and_enforce_scope_before_approval() {
        assert_eq!(
            MANIFEST.as_ref().unwrap()["mcp"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            5
        );
        for (method, mut args) in [
            ("search", json!({"scope":"global"})),
            ("get", json!({"scope":"global","id":ID})),
            ("store", draft()),
            ("update", update(json!({"title":"new"}))),
            (
                "forget",
                json!({"scope":"global","id":ID,"expected_revision":1,"request_id":ID}),
            ),
        ] {
            assert!(check(method, &args), "{method}");
            for (key, value) in [
                ("body_ref", json!("/arbitrary")),
                ("include_global", json!(false)),
                ("create_project", json!(false)),
                ("project_path", json!("/demo")),
            ] {
                let mut extra = args.clone();
                extra[key] = value;
                assert!(!check(method, &extra), "{method} {key}");
            }
            args["scope"] = json!("project");
            assert!(!check(method, &args));
            args["project_path"] = json!("/demo");
            assert!(check(method, &args));
            args.as_object_mut().unwrap().remove("scope");
            assert!(!check(method, &args));
        }
    }

    #[test]
    fn bounds_and_types_follow_ajv_without_coercion_or_default_insertion() {
        for invalid in [
            json!(null),
            json!(true),
            json!([]),
            json!({"scope":"private"}),
        ] {
            assert!(!check("search", &invalid));
        }
        let mut search =
            json!({"scope":"project","project_path":"/demo","include_global":false,"queries":[]});
        assert!(check("search", &search));
        assert!(search.get("limit").is_none());
        for limit in [json!(0), json!(21), json!(1.5), json!("8"), json!(true)] {
            search["limit"] = limit;
            assert!(!check("search", &search));
        }
        search["limit"] = json!(20.0);
        search["queries"] = json!(vec!["🌐".repeat(240); 8]);
        assert!(check("search", &search));
        for invalid in [
            json!(vec!["x"; 9]),
            json!(["🌐".repeat(241)]),
            json!([""]),
            json!([null]),
        ] {
            search["queries"] = invalid;
            assert!(!check("search", &search));
        }
    }

    #[test]
    fn mutations_require_complete_sources_and_declared_nonempty_changes() {
        let mut args = draft();
        args["scope"] = json!("project");
        args["project_path"] = json!("/demo");
        args["create_project"] = json!(true);
        assert!(check("store", &args));
        for invalid in [
            json!({}),
            json!({"unknown":1}),
            json!({"pinned":1}),
            json!({"status":"deleted"}),
            json!({"tags":vec!["x";13]}),
            json!({"source":{"kind":"document","agent":"me"}}),
        ] {
            assert!(!check("update", &update(invalid)));
        }
        args["source"]["content"] = json!("hidden");
        assert!(!check("store", &args));
        assert!(check(
            "update",
            &update(json!({"expires_at":null,"pinned":false}))
        ));
    }

    #[test]
    fn format_validation_does_not_apply_worker_specific_restrictions() {
        for id in [
            ID,
            "URN:UUID:123e4567-e89b-42d3-a456-426614174000",
            "00000000-0000-0000-0000-000000000000",
        ] {
            assert!(check("get", &json!({"scope":"global","id":id})));
        }
        for id in [ID.replace('-', ""), format!("{{{ID}}}"), "bad".to_owned()] {
            assert!(!check("get", &json!({"scope":"global","id":id})));
        }
        for date in [
            "2024-02-29T12:00:00Z",
            "2024-01-01t12:00:00.25+0800",
            "2024-01-01 12:00:00-07",
            "2016-12-31T23:59:60Z",
        ] {
            assert!(
                check("update", &update(json!({"occurred_at":date}))),
                "{date}"
            );
        }
        for date in [
            "2023-02-29T12:00:00Z",
            "2024-01-01T12:00:00",
            "2024-01-01T12:00:00+24:00",
            "2016-12-31T12:59:60Z",
        ] {
            assert!(
                !check("update", &update(json!({"expires_at":date}))),
                "{date}"
            );
        }
    }
}
