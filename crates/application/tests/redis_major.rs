#![cfg(unix)]
use flyenv_application::{AppContext, registry::ModuleRegistry};
use flyenv_redis::{MANIFEST, RedisModule};
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};

#[test]
fn redis_product_routes_bind_documents_and_constrained_file_reveal_to_the_selection() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("profile");
    let mut registry = ModuleRegistry::default();
    let directory = data.clone();
    registry
        .register(MANIFEST, move || {
            Ok(Arc::new(RedisModule::with_major_discovery(
                &directory,
                Arc::new(flyenv_platform::version_cache::VersionCache::new(
                    directory.clone(),
                )),
                Default::default(),
            )?))
        })
        .unwrap();
    let app = AppContext::with_registry(data, registry);
    let call = |op: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(op, &args.to_string()).unwrap()).unwrap()
    };
    assert!(app.request("redis.ext.documentTarget", "{}").is_err());
    let custom = root.path().join("custom");
    fs::create_dir_all(custom.join("bin")).unwrap();
    let raw = custom.join("bin/redis-server");
    fs::write(&raw, "#!/bin/sh\necho 'Redis server v=7.2.1'\n").unwrap();
    fs::set_permissions(&raw, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = raw.canonicalize().unwrap();
    call("redis.scan", json!({"dirs":[custom]}));
    call(
        "redisPreferences.save",
        json!({"dirs":[custom],"notes":{},"selected":bin}),
    );
    let target = call("redis.ext.documentTarget", json!({"bin":bin}));
    assert_eq!(target, call("redis.ext.documentTarget", json!({})));
    assert_eq!(target["major"], 7);
    assert!(
        app.request("redis.ext.documentTarget", r#"{"bin":"/other"}"#)
            .is_err()
    );
    let kind = target["kind"].as_str().unwrap();
    let bound = json!({"target":kind});
    let doc = call("redis.configRead", bound.clone());
    assert_eq!(doc["text"], call("redis.configDefault", bound.clone()));
    assert_eq!(
        app.config_file_for_reveal_target("redis", Some(kind))
            .unwrap()
            .to_str()
            .unwrap(),
        doc["path"]
    );
    assert!(app.config_file_for_reveal("redis").is_err());
    assert!(
        app.config_file_for_reveal_target("redis", Some("stale"))
            .is_err()
    );
    assert!(
        app.request("redis.configRead", r#"{"target":"stale"}"#)
            .is_err()
    );
    assert!(
        app.request("redis.configDefault", r#"{"target":"stale"}"#)
            .is_err()
    );
    let log = call("redis.logs", json!({"kind":kind}));
    assert_eq!(log["exists"], false);
    assert!(
        app.request("redis.logClear", r#"{"kind":"server"}"#)
            .is_err()
    );
    app.shutdown().unwrap();
}
