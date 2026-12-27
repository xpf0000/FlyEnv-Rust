use super::*;
use std::sync::Arc;

#[test]
fn create_defaults_match_original_without_accepting_owner_controls() {
    let draft=fields::draft(None,&json!({"name":"old.test","root":"/","id":"mine","type":"node","phpBin":"/tmp/bin","startCommand":"x"})).unwrap();
    assert_eq!(draft["details"]["url"], "http://old.test");
    assert_eq!(draft["details"]["startCommand"], "");
    assert!(draft["phpBin"].is_null());
    assert!(draft.get("id").is_none());
    let site = fields::serialize(&draft, true, false);
    assert_eq!(site["useSSL"], true);
    assert_eq!(site["autoSSL"], true);
    assert_eq!(site["type"], "php");
    assert_eq!(site["port"].as_object().unwrap().len(), 10);
    assert!(fields::draft(None, &json!({"name":"old.test"})).is_err());
}

#[test]
fn site_provider_preserves_identity_partial_ports_mask_and_failure_feedback() {
    let root = tempfile::tempdir().unwrap();
    let registry = registry_for(root.path());
    let call = |method: &str, args: Value, mask| {
        dispatch(
            &registry,
            root.path(),
            method,
            &args,
            mask,
            None,
            |name, _| {
                assert_eq!(name, "service_status");
                Ok(json!({"installed":0}))
            },
        )
    };
    let created = call(
        "create_site",
        json!({"name":"old.test","root":root.path(),"alias":"alias.test",
            "useSSL":false,"autoSSL":false,"ssl":{"key":"private.key","cert":"public.crt"},
            "port":{"nginx":18080,"caddy":18081,"tomcat":9090},"phpVersion":83
        }),
        true,
    )
    .unwrap();
    assert_eq!(created["created"], "old.test");
    assert_eq!(created["data"]["staged"], true);
    assert_eq!(
        created["data"]["warnings"],
        json!(["Web server configuration could not be fully applied"])
    );
    assert!(!created.to_string().contains("private.key"));
    assert!(call("delete_site", json!({"siteName":"alias.test"}), true).is_err());
    let updated = call(
        "update_site",
        json!({
            "siteName":"old.test","name":"https://New.test:8443","mark":"renamed by mcp",
            "port":{"frankenphp":8080,"frankenphp_ssl":8443,"tomcat_ssl":9443},
            "reverseProxy":[{"path":"/","url":"http://127.0.0.1:3000"}],
            "phpVersionFull":"8.3.1","projectName":"demo","projectPort":5000,
            "startCommand":"preview","envFile":".env","id":"bad","phpBin":"bad"
        }),
        true,
    )
    .unwrap();
    assert_eq!(updated["updated"], "old.test");
    let saved = &updated["data"]["host"][0];
    assert_eq!(saved["id"], created["data"]["host"][0]["id"]);
    assert_eq!(saved["name"], "new.test");
    assert_eq!(saved["mark"], "renamed by mcp");
    assert_eq!(saved["reverseProxy"][0]["url"], "http://127.0.0.1:3000");
    assert_eq!(saved["port"]["tomcat"], 9090);
    assert_eq!(saved["port"]["tomcat_ssl"], 9443);
    assert_eq!(saved["port"]["frankenphp_ssl"], 8443);
    assert_eq!(saved["port"]["caddy"], 18081);
    assert_eq!(saved["phpVersionFull"], "8.3.1");
    assert_eq!(saved["ssl"]["key"], "******");
    let listed = call("list_sites", json!({}), false).unwrap();
    assert_eq!(listed[0]["projectPort"], 5000);
    assert_eq!(listed[0]["ssl"]["key"], "private.key");
    assert_eq!(listed[0]["startCommand"], "preview");
    assert!(listed[0].get("mark").is_none());
    assert!(
        call(
            "update_site",
            json!({"siteName":"new.test","port":{"apache":80}}),
            true
        )
        .is_err()
    );
    let removed = call("delete_site", json!({"siteName":"new.test"}), true).unwrap();
    assert_eq!(removed["data"]["host"], json!([]));
}

#[test]
fn first_site_chooses_first_installed_server_and_matching_php_even_after_start_failure() {
    let mut calls = Vec::new();
    let mut warnings = Vec::new();
    reload(
        std::iter::empty(),
        Some(&json!({"phpVersion":83})),
        |name, args| {
            calls.push(json!([name, args]));
            match (name, args["flag"].as_str().unwrap()) {
                ("service_status", "caddy") => Ok(json!({"installed":0})),
                ("service_status", "nginx") => Ok(json!({"installed":1})),
                ("start_service", "nginx") => Err(Error::new("service", "unavailable")),
                ("service_status", "php") => Ok(
                    json!({"versions":[{"num":82,"version":"8.2.2"},{"num":83,"version":"8.3.1"}]}),
                ),
                ("start_service", "php") => Ok(Value::Null),
                _ => panic!("unexpected service request"),
            }
        },
        &mut warnings,
    );
    assert_eq!(warnings, vec!["Could not start nginx"]);
    assert_eq!(calls.len(), 5);
    assert_eq!(
        calls[4],
        json!(["start_service",{"flag":"php","version":"8.3.1"}])
    );
}

#[test]
fn running_engines_are_applied_by_hosts_only_tomcat_needs_a_restart() {
    let mut calls = Vec::new();
    reload(
        [("nginx", Some("1.2")), ("tomcat", Some("9.1"))].into_iter(),
        Some(&json!({})),
        |name, args| {
            calls.push(json!([name, args]));
            Ok(Value::Null)
        },
        &mut vec![],
    );
    assert_eq!(
        calls,
        vec![json!(["restart_service",{"flag":"tomcat","version":"9.1"}])]
    );
    reload(
        [("caddy", None)].into_iter(),
        Some(&json!({})),
        |_, _| panic!(),
        &mut vec![],
    );
    reload(std::iter::empty(), None, |_, _| panic!(), &mut vec![]);
}

#[cfg(test)]
fn registry_for(root: &Path) -> ModuleRegistry {
    let sites = Arc::new(flyenv_hosts::Sites::open(root).unwrap());
    let mut registry = ModuleRegistry::default();
    registry
        .register(flyenv_hosts::MANIFEST, move || {
            Ok(Arc::new(flyenv_hosts::HostModule::new(
                sites.clone(),
                Arc::new(|_| Ok((vec!["private.key".into()], true))),
            )))
        })
        .unwrap();
    registry
}

#[test]
fn project_rows_are_visible_masked_and_count_toward_first_site_but_remain_read_only() -> Result<()>
{
    let root = tempfile::tempdir()?;
    let registry = registry_for(root.path());
    let path = root.path().join("hosts/host.json");
    let project = json!({"id":7,"name":"app.test","type":"node","projectPort":3333,"envFile":".env","startCommand":"npm start","isTop":true,"internal":"private","ssl":{"cert":"public.crt","key":"private.key"}});
    std::fs::write(&path, json!([project]).to_string())?;
    let call = |name: &str, args: Value, mask| {
        dispatch(&registry, root.path(), name, &args, mask, None, |_, _| {
            panic!("A project already exists")
        })
    };
    let list = call("list_sites", json!({}), true)?;
    assert_eq!(list[0]["id"], 7);
    assert_eq!(list[0]["projectPort"], 3333);
    assert_eq!(list[0]["type"], "node");
    assert_eq!(list[0]["ssl"], json!({"cert":"public.crt","key":"******"}));
    assert!(list[0].get("internal").is_none());
    assert_eq!(
        call("list_sites", json!({}), false)?[0]["ssl"]["key"],
        "private.key"
    );
    for method in ["delete_site", "update_site"] {
        assert!(
            call(
                method,
                json!({"siteName":"app.test","mark":"changed"}),
                true
            )
            .is_err()
        );
    }
    let saved = call(
        "create_site",
        json!({"name":"web.test","root":root.path(),"useSSL":false,"autoSSL":false,"port":{"nginx":18080,"caddy":18081}}),
        true,
    )?;
    assert_eq!(saved["data"]["host"][0], list[0]);
    assert_eq!(saved["data"]["host"][1]["name"], "web.test");
    assert!(!saved.to_string().contains("private.key"));
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(path)?).unwrap()[0],
        project
    );
    Ok(())
}

#[test]
fn stale_site_approval_cannot_mutate_a_newer_document() -> Result<()> {
    let root = tempfile::tempdir()?;
    let registry = registry_for(root.path());
    let approved = revision(&registry)?;
    let path = root.path().join("hosts/host.json");
    let current = json!([{"id":"a","name":"app.test","type":"php"}]).to_string();
    std::fs::write(&path, &current)?;
    assert_ne!(revision(&registry)?, approved);
    assert_eq!(rows(root.path(), &approved).unwrap_err().code, "conflict");
    for name in ["create_site", "delete_site", "update_site"] {
        let args = json!({"siteName":"app.test","name":"other.test","root":root.path()});
        let error = dispatch(
            &registry,
            root.path(),
            name,
            &args,
            true,
            Some(&approved),
            |_, _| panic!(),
        )
        .unwrap_err();
        assert_eq!(error.code, "conflict");
        assert_eq!(std::fs::read_to_string(&path)?, current);
    }
    Ok(())
}

#[test]
fn network_warnings_describe_the_saved_state_without_exposing_paths() {
    let mut state = json!({"available":false, "enabled":false, "writeHosts":false, "running":false,
        "domains":["test","one.dev"], "installed":[], "conflicts":[], "error":null});
    let check = |state: &Value| network_warning(Ok(state.clone()));
    assert_eq!(check(&state), None);
    state["writeHosts"] = json!(true);
    assert_eq!(check(&state), Some(NETWORK_PENDING));
    state["available"] = json!(true);
    assert_eq!(check(&state), None);
    state["enabled"] = json!(true);
    assert_eq!(check(&state), Some(NETWORK_PENDING));
    state["running"] = json!(true);
    state["installed"] = json!(["one.dev", "test"]);
    assert_eq!(check(&state), None);
    state["installed"] = json!(["one.dev", "wrong.dev"]);
    assert_eq!(check(&state), Some(NETWORK_PENDING));
    state["conflicts"] = json!(["test"]);
    state["error"] = json!("private path: /private/example");
    assert_eq!(check(&state), Some(NETWORK_CONFLICT));
    state["conflicts"] = json!([]);
    assert_eq!(check(&state), Some(NETWORK_PENDING));
    assert_eq!(
        network_warning(Err(Error::new("siteNetwork", "private"))),
        Some(NETWORK_UNKNOWN)
    );
    assert_eq!(network_warning(Ok(json!({}))), Some(NETWORK_UNKNOWN));
    state["error"] = Value::Null;
    state["domains"] = json!([]);
    assert_eq!(check(&state), Some(NETWORK_PENDING));
    state["installed"] = json!([]);
    state["running"] = json!(false);
    assert_eq!(check(&state), None);
}
