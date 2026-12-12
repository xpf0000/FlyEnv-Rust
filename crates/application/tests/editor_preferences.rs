//! Settings behavior exercised through the normal application routes.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::fs;

fn call(app: &AppContext, route: &str, body: Value) -> Value {
    serde_json::from_str(&app.request(route, &body.to_string()).unwrap()).unwrap()
}

#[test]
fn system_families_load_only_on_demand_without_saving_settings() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().to_owned()).unwrap();
    let fonts = call(&app, "settings.fontFamilies", json!({}));
    let names: Vec<String> = serde_json::from_value(fonts["families"].clone()).unwrap();
    assert!(names.iter().any(|name| name == "Menlo"));
    assert!(
        names
            .windows(2)
            .all(|w| w[0].encode_utf16().cmp(w[1].encode_utf16()).is_lt())
    );
    assert!(
        app.request("settings.fontFamilies", r#"{"path":"/"}"#)
            .is_err()
    );
    assert!(!root.path().join("settings.json").exists());
    println!("{} local families including Menlo", names.len());
}

#[test]
fn independent_fonts_and_editor_survive_legacy_writes_and_clear_explicitly() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("settings.json");
    let app = AppContext::open(root.path().to_owned()).unwrap();
    let mut prefs = call(&app, "settings.get", Value::Null);
    assert_eq!(
        prefs["editorConfig"],
        json!({"theme":"vs-dark","fontSize":16.0,"lineHeight":2.0})
    );
    assert!(!file.exists());
    prefs["appFont"] = json!("Avenir Next");
    prefs["codeFont"] = json!("Menlo");
    prefs["editorConfig"] = json!({"theme":"hc-black","fontSize":17.5,"lineHeight":1.5});
    assert_eq!(call(&app, "settings.save", prefs.clone()), prefs);
    let legacy = json!({"locale":"zh-CN","theme":"light","accent":"#409eff"});
    let mut expected = prefs;
    expected["locale"] = json!("zh-CN");
    expected["theme"] = json!("light");
    assert_eq!(call(&app, "settings.save", legacy.clone()), expected);
    drop(app);
    let app = AppContext::open(root.path().to_owned()).unwrap();
    assert_eq!(call(&app, "settings.get", json!({})), expected);
    let preserved = fs::read(&file).unwrap();
    for (name, bad) in [
        ("appFont", json!("a\nb")),
        ("codeFont", json!("\u{0000}")),
        (
            "editorConfig",
            json!({"theme":"unknown","fontSize":17,"lineHeight":1.5}),
        ),
    ] {
        let mut invalid = expected.clone();
        invalid[name] = bad;
        assert!(app.request("settings.save", &invalid.to_string()).is_err());
        assert_eq!(fs::read(&file).unwrap(), preserved);
    }
    expected["appFont"] = json!("");
    expected["codeFont"] = json!("");
    assert_eq!(call(&app, "settings.save", expected.clone()), expected);
    assert_eq!(call(&app, "settings.get", json!({})), expected);
    fs::write(&file, legacy.to_string()).unwrap();
    assert_eq!(call(&app, "settings.get", json!({})), legacy);
}
