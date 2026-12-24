//! Preview existing version preferences with two private copies of the same release.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn request(app: &AppContext, endpoint: &str, args: Value) -> Value {
    let text = app
        .request(endpoint, &args.to_string())
        .unwrap_or_else(|e| panic!("{endpoint}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn distribution(source: &Path, target: &Path) {
    for name in [
        "bin/catalina.sh",
        "bin/setclasspath.sh",
        "bin/startup.sh",
        "bin/version.sh",
        "bin/bootstrap.jar",
        "lib/catalina.jar",
    ] {
        let path = target.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(source.join(name), path).unwrap();
    }
}

#[test]
#[ignore = "requires an official Tomcat 10.1.63 and JAVA_HOME"]
fn legacy_startup_does_not_select_catalina_or_attach_its_notes() {
    let source = PathBuf::from(env::var_os("FLYENV_TEST_TOMCAT").unwrap());
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let a = base.join("first");
    let b = base.join("second");
    for dir in [&a, &b] {
        distribution(&source, dir)
    }
    let old = base.join("user.json");
    let notes = base.join("notes.json");
    let bin = b.join("bin/catalina.sh");
    let startup = b.join("bin/startup.sh");
    let input = |script: &Path, version: &str| {
        fs::write(
            &old,
            json!({"setup":{"tomcat":{"dirs":[a,b]}},
            "server":{"tomcat":{"current":{"bin":script,"path":b,"version":version}}}})
            .to_string(),
        )
        .unwrap();
        let key = json!(["tomcat", version, script, b]).to_string();
        fs::write(&notes,json!({"format":"flyenv-installed-version-notes","version":1,"notes":{(key):"private Tomcat"}}).to_string()).unwrap();
    };
    let preview = |app: &AppContext| {
        let doc = request(
            app,
            "settings.previewLegacyVersions",
            json!({"preferences":old,"notes":notes}),
        );
        assert_eq!(doc["modules"][0]["notes"], 1, "{doc}");
        json!({"token":doc["token"]})
    };
    let apply =
        |app: &AppContext, token: Value| request(app, "settings.applyLegacyVersions", token);
    let saved = |app: &AppContext| request(app, "tomcatPreferences.get", Value::Null);
    let root = base.join("app");
    let app = AppContext::open(root.clone()).unwrap();
    input(&startup, "10.1.63");
    let initial = saved(&app);
    let token = preview(&app);
    assert_eq!(request(&app, "settings.cancelLegacyVersions", token), true);
    assert_eq!(saved(&app), initial);
    // Even when version, home and both executable identities are valid, the
    // legacy launcher is not the installation key chosen by the user in Rust.
    let legacy = apply(&app, preview(&app));
    assert!(
        legacy["modules"][0]["warnings"]
            .as_array()
            .is_some_and(|v| !v.is_empty()),
        "{legacy}"
    );
    assert_eq!(saved(&app)["selected"], "");
    assert_eq!(saved(&app)["notes"], json!({}));
    for script in [&startup, &bin] {
        input(script, "10.1.63");
        let token = preview(&app);
        fs::rename(script, script.with_extension("previous")).unwrap();
        fs::copy(script.with_extension("previous"), script).unwrap();
        let result = apply(&app, token);
        assert_eq!(saved(&app)["selected"], "", "{result}");
        assert_eq!(saved(&app)["notes"], json!({}));
    }
    for (script, version) in [
        (&bin, "10.1.62"),
        (&a.join("bin/catalina.sh"), "10.1.63"),
        (&b.join("bin/version.sh"), "10.1.63"),
    ] {
        input(script, version);
        let result = apply(&app, preview(&app));
        assert_eq!(saved(&app)["selected"], "", "{result}");
        assert_eq!(saved(&app)["notes"], json!({}));
    }
    input(&bin, "10.1.63");
    let source_copy = [fs::read(&old).unwrap(), fs::read(&notes).unwrap()];
    let result = apply(&app, preview(&app));
    assert_eq!(result["modules"][0]["selected"], json!(bin), "{result}");
    let current = saved(&app);
    assert_eq!(current["notes"][bin.to_str().unwrap()], "private Tomcat");
    assert_eq!(apply(&app, preview(&app))["modules"][0]["changed"], false);
    assert_eq!(
        [fs::read(&old).unwrap(), fs::read(&notes).unwrap()],
        source_copy
    );
    drop(app);
    let reopened = AppContext::open(root.clone()).unwrap();
    assert_eq!(saved(&reopened), current);
    request(&reopened, "tomcat.scan", json!({"dirs":[a,b]}));
    let first = a.join("bin/catalina.sh");
    let preferred = json!({"selected":first,"dirs":[a,b],"notes":{(bin.to_string_lossy()):"keep"}});
    request(&reopened, "tomcatPreferences.save", preferred);
    let snapshot = saved(&reopened);
    assert_eq!(snapshot["selected"], json!(first));
    for script in [&startup, &bin] {
        input(script, "10.1.63");
        let outcome = apply(&reopened, preview(&reopened));
        assert_eq!(saved(&reopened), snapshot, "{outcome}");
    }
    assert!(!root.join("tomcat/bases.json").exists());
}
