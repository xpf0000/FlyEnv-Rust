//! WindowsPrivilegeReason.ts: a multiset diff describes only changes. Do
//! not rewrite, remove empty segments or case-fold the actual PATH payload.
use serde_json::{Value, json};

pub(crate) fn path_change(paths: &[String], expected: &str) -> Value {
    path_and_home(paths, expected, None)
}

pub(crate) fn path_and_home(paths: &[String], expected: &str, home: Option<(&str, &str)>) -> Value {
    let before: Vec<_> = expected.split(';').collect();
    let after: Vec<_> = paths.iter().map(String::as_str).collect();
    let mut items = vec![];
    let mut omitted = 0;
    for (kind, from, against) in [
        ("pathAdd", &after, &before),
        ("pathRemove", &before, &after),
    ] {
        let mut counts = std::collections::HashMap::new();
        for &entry in against {
            *counts.entry(entry).or_insert(0usize) += 1;
        }
        for &entry in from {
            if let Some(count) = counts.get_mut(entry)
                && *count != 0
            {
                *count -= 1;
                continue;
            }
            if entry.is_empty() {
                continue;
            }
            if items.len() >= 32 {
                omitted += 1;
                continue;
            }
            items.push(json!({"kind":kind,"target":label(entry)}));
        }
    }
    let next = after.join(";");
    if items.is_empty() && next != expected {
        items.push(json!({"kind":"pathOrder", "target":label(&next)}));
    }
    if let Some((key, value)) = home {
        if items.len() == 32 {
            omitted += 1;
        } else {
            items.push(json!({"kind":"setSystemEnv","target":label(&format!("{key} = {value}"))}));
        }
    }
    if items.is_empty() {
        items.push(json!({"kind":"setSystemPath","target":label(&next)}));
    }
    let mut result = json!({"items":items});
    if omitted > 0 {
        result["omitted"] = omitted.into();
    }
    result
}

fn label(text: &str) -> String {
    let mut result = String::new();
    let mut units = 0;
    for c in text.chars() {
        units += c.len_utf16();
        if units > 4096 {
            result.push('…');
            break;
        }
        result.push(if c < ' ' || c == '\u{7f}' { ' ' } else { c });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_junction_changed_home_never_displays_unrelated_path_entries() {
        let paths = ["java".to_string(), "other".to_string()];
        let home = Some(("JAVA_HOME", "C:\\app\\java"));
        assert_eq!(
            path_and_home(&paths, "java;other", home),
            json!({"items":[{"kind":"setSystemEnv","target":"JAVA_HOME = C:\\app\\java"}]})
        );
        let ordered = path_and_home(&paths, "other;java", home);
        assert_eq!(ordered["items"][0]["kind"], "pathOrder");
        assert_eq!(ordered["items"][1]["kind"], "setSystemEnv");
        let many = path_and_home(&vec!["new".into(); 32], "", home);
        assert_eq!(many["omitted"], 1);
        assert_eq!(
            path_change(&paths, "java;other")["items"][0]["kind"],
            "setSystemPath"
        );
    }

    #[test]
    fn reason_preserves_duplicate_entries_order_and_display_limits() {
        let sample = |text: &str| text.split(';').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(
            path_change(&sample("a;b;b;"), "b;a;a;"),
            json!({"items":[
            {"kind":"pathAdd","target":"b"},{"kind":"pathRemove","target":"a"}]})
        );
        assert_eq!(
            path_change(&sample("b;a;"), "a;b;")["items"][0]["kind"],
            "pathOrder"
        );
        assert_eq!(
            path_change(&sample(";a;"), "a;")["items"][0]["kind"],
            "pathOrder"
        );
        let paths = vec![String::from("a\rb"); 36];
        let reason = path_change(&paths, "");
        assert_eq!(reason["items"].as_array().unwrap().len(), 32);
        assert_eq!(reason["omitted"], 4);
        assert_eq!(reason["items"][0]["target"], "a b");
        assert_eq!(paths[0], "a\rb");
    }
}
