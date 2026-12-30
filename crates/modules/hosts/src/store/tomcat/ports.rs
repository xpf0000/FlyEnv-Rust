//! Host/index.ts #700 also runs on a Tomcat form. It only compares Web
//! columns. A normal Tomcat form has none, but legacy registrations can
//! carry them. Keep JavaScript's missing-vs-null and nullish fallback.
use super::*;

fn same(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (Some(Value::Number(a)), Some(Value::Number(b))) => a.as_f64() == b.as_f64(),
        (Some(Value::Object(_) | Value::Array(_)), _) => false,
        _ => left == right,
    }
}
fn protocol<'a>(left: &'a Value, right: &'a Value, columns: [&str; 4]) -> bool {
    let [nginx, apache, caddy, franken] = columns;
    let fallback = |port: &'a Value| {
        port.get(franken)
            .filter(|v| !v.is_null())
            .or_else(|| port.get(caddy))
    };
    [nginx, apache, caddy]
        .into_iter()
        .any(|name| same(left.get(name), right.get(name)))
        || same(fallback(left), fallback(right))
}

pub(super) fn conflict(web: &Value, host: &Value) -> bool {
    if !is_web_site(web)
        || web["legacyReview"] == true
        || host["name"].as_str().is_none_or(str::is_empty)
        || web["name"] != host["name"]
        || web["id"] == host["id"]
    {
        return false;
    }
    let (a, b) = (&web["port"], &host["port"]);
    protocol(a, b, ["nginx", "apache", "caddy", "frankenphp"])
        || web["useSSL"] == true
            && host["useSSL"] == true
            && protocol(
                a,
                b,
                ["nginx_ssl", "apache_ssl", "caddy_ssl", "frankenphp_ssl"],
            )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn original_predicate_covers_the_two_host_kinds_and_missing_columns() {
        type Case = (String, Value, Value, bool, bool, bool);
        let cases: Vec<Case> = serde_json::from_str(include_str!("ports.json")).unwrap();
        for (label, ports, other, tls, other_tls, expected) in cases {
            let host = json!({"id":2,"type":"tomcat","name":"same.test","port":ports,"useSSL":tls});
            let mut web =
                json!({"id":1,"type":"php","name":"same.test","port":other,"useSSL":other_tls});
            assert_eq!(conflict(&web, &host), expected, "{label}");
            web.as_object_mut().unwrap().remove("type");
            assert_eq!(conflict(&web, &host), expected, "{label}");
            web["id"] = json!(2);
            assert!(!conflict(&web, &host));
            web["id"] = json!(1);
            web["name"] = json!("different.test");
            assert!(!conflict(&web, &host));
            web["name"] = json!("same.test");
            web["type"] = json!("tomcat");
            assert!(!conflict(&web, &host));
        }
    }
    #[test]
    fn legacy_add_edit_precede_validation_issuance_and_publication_but_not_delete() {
        let temp = tempfile::tempdir().unwrap();
        let sites = Sites::open(temp.path()).unwrap();
        let root = &sites.directory.path;
        let file = root.join("host.json");
        let web = json!({"id":1,"type":"php","name":"same.test","port":{"nginx":80,"apache":80,"caddy":80}});
        let mut tc = json!({"id":2,"type":"tomcat","name":"same.test","port":{"tomcat":80,"tomcat_ssl":443}});
        fs::write(&file, json!([web]).to_string()).unwrap();
        let before = sites.list().unwrap().revision;
        let (saved, _, _, _) = sites
            .save_tomcat(
                &before,
                "add",
                tc.clone(),
                || Ok(true),
                |_| Ok(()),
                |_| Ok(()),
            )
            .unwrap();
        tc["port"]["tomcat"] = json!(8080);
        sites
            .save_tomcat(
                &saved,
                "edit",
                tc.clone(),
                || Ok(true),
                |_| Ok(()),
                |_| Ok(()),
            )
            .unwrap();
        for op in ["edit", "add"] {
            let mut legacy = tc.clone();
            legacy["port"]["apache"] = json!(80);
            let mut missing = web.clone();
            missing["port"].as_object_mut().unwrap().remove("apache");
            let rows = if op == "edit" {
                json!([web, legacy])
            } else {
                json!([missing])
            };
            fs::write(&file, rows.to_string()).unwrap();
            let revision = sites.list().unwrap().revision;
            let mut auto = tc.clone();
            auto["useSSL"] = json!(true);
            auto["autoSSL"] = json!(true);
            let err = sites
                .save_tomcat(
                    &revision,
                    op,
                    auto,
                    || Ok(true),
                    |_| panic!("early validation"),
                    |_| panic!("published"),
                )
                .unwrap_err();
            assert_eq!(err.code, "samePort");
            assert_eq!(fs::read_to_string(&file).unwrap(), rows.to_string());
            assert!(!root.join("certificates").exists());
            if op == "edit" {
                sites
                    .save_tomcat(
                        &revision,
                        "del",
                        tc.clone(),
                        || Ok(true),
                        |_| panic!("delete validation"),
                        |listing| {
                            assert!(listing.rows.is_empty());
                            Ok(())
                        },
                    )
                    .unwrap();
            }
        }
    }
}
