//! First-run decisions are shared by all windows using the same application data root.
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
}

fn open(root: &Path) -> AppContext {
    AppContext::open(root.to_owned()).unwrap()
}

fn appearance() -> Value {
    json!({"locale":"zh-CN","theme":"dark","accent":"#409eff"})
}

#[test]
fn fresh_interrupted_and_two_windows_keep_the_first_committed_choice() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let first = open(root);
    // A settings save from an earlier client can precede the first UI mount.
    call(&first, "settings.save", appearance());
    assert_eq!(
        call(&first, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        0
    );
    call(
        &first,
        "settings.setVisibility",
        json!({"modules":["other-platform"],"visible":false,"onboardingVersion":0}),
    );
    let second = open(root);
    assert_eq!(
        call(&second, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        0
    );
    let lock = fs::File::options()
        .write(true)
        .open(root.join("module-visibility.lock"))
        .unwrap();
    lock.lock().unwrap();
    let choice = json!({"onboardingVersion":1, "visibility":[{"module":"redis","visible":true}]});
    assert_eq!(
        first
            .request("settings.completeOnboarding", &choice.to_string())
            .unwrap_err()
            .code,
        "busy"
    );
    assert_eq!(
        call(&second, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        0
    );
    lock.unlock().unwrap();
    let saved = call(&first, "settings.completeOnboarding", choice);
    assert_eq!(saved["committed"], true);
    let late = call(
        &second,
        "settings.completeOnboarding",
        json!({"onboardingVersion":1,"visibility":[{"module":"redis","visible":false}]}),
    );
    assert_eq!(late["committed"], false);
    assert_eq!(saved["state"], late["state"]);
    let stale = json!({"modules":["redis"],"visible":false,"onboardingVersion":0});
    assert_eq!(
        second
            .request("settings.setVisibility", &stale.to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    let fresh_client = open(root);
    let state = call(&fresh_client, "settings.moduleStartup", Value::Null);
    assert_eq!(
        state,
        json!({"onboardingVersion":1,"visibility":[{"module":"other-platform","visible":false},{"module":"redis","visible":true}]})
    );
    assert_eq!(
        call(&fresh_client, "settings.get", Value::Null),
        appearance()
    );
    assert!(!root.join("nginx").exists() && !root.join("redis").exists());
}

#[test]
fn old_profiles_corruption_and_custom_are_distinct_from_a_new_choice() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::write(
        root.join("settings.json"),
        serde_json::to_vec(&appearance()).unwrap(),
    )
    .unwrap();
    let app = open(root);
    assert_eq!(
        call(&app, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        1
    );
    let file = root.join("module-visibility.json");
    fs::write(&file, r#"{"showItem":{"future":false}}"#).unwrap();
    assert_eq!(
        call(&app, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        1
    );
    fs::write(&file, b"unfinished").unwrap();
    assert!(app.request("settings.moduleStartup", "{}").is_err());
    assert!(
        app.request("settings.completeOnboarding", r#"{"onboardingVersion":1}"#)
            .is_err()
    );
    assert_eq!(fs::read(&file).unwrap(), b"unfinished");
    fs::write(
        &file,
        r#"{"onboardingVersion":0,"showItem":{"future":false}}"#,
    )
    .unwrap();
    assert_eq!(
        call(&app, "settings.moduleStartup", Value::Null)["onboardingVersion"],
        0
    );
    let before = fs::read(&file).unwrap();
    for bad in [
        json!({"onboardingVersion":2}),
        json!({"onboardingVersion":1,"visibility":[{"module":"settings","visible":false}]}),
        json!({"onboardingVersion":1,"visibility":[{"module":"x","visible":true},{"module":"x","visible":false}]}),
    ] {
        assert_eq!(
            app.request("settings.completeOnboarding", &bad.to_string())
                .unwrap_err()
                .code,
            "argument"
        );
        assert_eq!(fs::read(&file).unwrap(), before);
    }
    let custom = call(
        &app,
        "settings.completeOnboarding",
        json!({"onboardingVersion":1}),
    );
    assert_eq!(
        custom,
        json!({"committed":true,"state":{"onboardingVersion":1,"visibility":[{"module":"future","visible":false}]}})
    );
    let fresh = tempfile::tempdir().unwrap();
    assert_eq!(
        call(&open(fresh.path()), "settings.moduleStartup", Value::Null)["onboardingVersion"],
        0
    );
}
