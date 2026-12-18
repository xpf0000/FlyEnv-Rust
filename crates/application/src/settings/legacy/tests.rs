use super::*;
use crate::AppContext;
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn call(app: &AppContext, name: &str, body: Value) -> Result<Value> {
    let output = app.request(&format!("settings.{name}"), &body.to_string())?;
    serde_json::from_str(&output).map_err(|e| Error::new("testResponse", e))
}

fn fixture() -> Result<(tempfile::TempDir, AppContext, PathBuf)> {
    let home = tempfile::tempdir()?;
    let path = home.path().join("Original preferences copy.json");
    let app = AppContext::open(home.path().join("native"))?;
    fs::write(
        &path,
        json!({
            "moduleOnboardingVersion": 1,
            "password": "excluded-secret",
            "server": {"php": {"current":{"pid": 100}}},
            "setup": {
                "lang": "zh_CN", "theme": "dark", "trayMenuBarStyle": "classic",
                "appFont": "Avenir", "codeFont": "",
                "editorConfig": {"theme": "hc-dark", "fontSize": 0, "lineHeight": 1.6},
                "common": {"showItem": {"nginx":false,"php":false,"settings":false,"Nginx":true}},
                "proxy": {"on":true, "proxy":"excluded-proxy"}, "autoStartService": true
            }
        })
        .to_string(),
    )?;
    Ok((home, app, path))
}

fn preview(app: &AppContext, path: &Path) -> Result<Value> {
    call(
        app,
        "previewLegacyPreferences",
        json!({"path": path, "modules":["nginx", "php"]}),
    )
}

fn import(app: &AppContext, path: &Path) -> Result<Value> {
    let plan = preview(app, path)?;
    call(
        app,
        "applyLegacyPreferences",
        json!({"token":plan["token"]}),
    )
}

#[test]
fn original_appearance_and_visibility_import_without_overwriting_existing_visibility() -> Result<()>
{
    let (home, app, path) = fixture()?;
    let original = fs::read(&path)?;
    call(
        &app,
        "save",
        json!({"locale":"en", "theme":"light", "accent":"#aa3366"}),
    )?;
    call(
        &app,
        "setVisibility",
        json!({"modules":["php"],"visible":true}),
    )?;
    let first = preview(&app, &path)?;
    assert_eq!(first["appearance"].as_array().unwrap().len(), 8);
    assert_eq!(
        first["visibility"],
        json!([{"module":"nginx","visible":false}])
    );
    assert_eq!(first["completesOnboarding"], true);
    assert_eq!(
        first["warnings"],
        json!(["unsupportedModules", "existingVisibility"])
    );
    let args = json!({"token":first["token"]});
    assert_eq!(call(&app, "cancelLegacyPreferences", args.clone())?, true);
    assert!(call(&app, "applyLegacyPreferences", args).is_err_and(|e| e.code == "staleImport"));
    assert_eq!(call(&app, "get", json!({}))?["theme"], "light");
    let approved = preview(&app, &path)?;
    let imported = call(
        &app,
        "applyLegacyPreferences",
        json!({"token":approved["token"]}),
    )?;
    assert_eq!(
        imported["settings"],
        json!({
            "locale":"zh-CN", "theme":"dark", "accent":"#aa3366", "trayStyle":"classic",
            "appFont":"Avenir", "codeFont":"",
            "editorConfig":{"theme":"hc-black","fontSize":0.0,"lineHeight":1.6}
        })
    );
    assert_eq!(
        imported["startup"]["visibility"],
        json!([
            {"module":"nginx","visible":false}, {"module":"php","visible":true}
        ])
    );
    assert_eq!(imported["startup"]["onboardingVersion"], 1);
    assert_eq!(fs::read(&path)?, original);
    let reopened = AppContext::open(home.path().join("native"))?;
    assert_eq!(call(&reopened, "get", Value::Null)?, imported["settings"]);
    assert_eq!(
        call(&reopened, "moduleStartup", Value::Null)?,
        imported["startup"]
    );
    assert!(preview(&reopened, &path).is_err_and(|e| e.code == "alreadyImported"));
    Ok(())
}

#[test]
fn stale_source_and_target_are_rejected_and_malformed_leaves_do_not_discard_siblings() -> Result<()>
{
    let (_home, app, path) = fixture()?;
    let approved = preview(&app, &path)?;
    fs::write(
        &path,
        r#"{"moduleOnboardingVersion":0,"setup":{"lang":"zh-Hant","theme":"dark","editorConfig":{"fontSize":0,"lineHeight":"invalid"}}}"#,
    )?;
    let assert_conflict = |approved: Value| {
        assert!(
            call(
                &app,
                "applyLegacyPreferences",
                json!({"token":approved["token"]})
            )
            .is_err_and(|e| e.code == "importConflict")
        );
    };
    assert_conflict(approved);
    let approved = preview(&app, &path)?;
    assert_eq!(
        approved["warnings"],
        json!(["unsupportedLanguage", "invalidPreference"])
    );
    assert_eq!(approved["completesOnboarding"], false);
    call(
        &app,
        "setVisibility",
        json!({"modules":["php"],"visible":false}),
    )?;
    assert_conflict(approved);
    let approved = preview(&app, &path)?;
    let imported = call(
        &app,
        "applyLegacyPreferences",
        json!({"token":approved["token"]}),
    )?;
    assert_eq!(imported["settings"]["locale"], "en");
    assert_eq!(imported["settings"]["theme"], "dark");
    assert_eq!(
        imported["settings"]["editorConfig"],
        json!({"theme":"vs-dark","fontSize":0.0,"lineHeight":2.0})
    );
    assert_eq!(imported["startup"]["onboardingVersion"], 0);
    Ok(())
}

#[test]
fn a_stale_window_patch_and_two_different_imports_keep_confirmed_settings() -> Result<()> {
    let (home, app, first) = fixture()?;
    let stale_window = AppContext::open(home.path().join("native"))?;
    assert_eq!(call(&stale_window, "get", json!({}))?["locale"], "en");
    import(&app, &first)?;
    let patched = call(
        &stale_window,
        "patch",
        json!({
            "accent":"#d83446", "editorConfig":{"lineHeight":1.8}
        }),
    )?;
    assert_eq!(patched["locale"], "zh-CN");
    assert_eq!(patched["theme"], "dark");
    assert_eq!(patched["accent"], "#d83446");
    assert_eq!(
        patched["editorConfig"],
        json!({"theme":"hc-black","fontSize":0.0,"lineHeight":1.8})
    );

    let second = home.path().join("Second backup.json");
    fs::write(&second, r#"{"setup":{"theme":"light"}}"#)?;
    assert_eq!(import(&app, &second)?["settings"]["theme"], "light");
    assert!(preview(&app, &first).is_err_and(|error| error.code == "alreadyImported"));
    assert_eq!(call(&app, "get", json!({}))?["theme"], "light");
    Ok(())
}

#[test]
fn preview_requires_a_legacy_profile_shape_and_ignores_unavailable_modules() -> Result<()> {
    let (_home, app, path) = fixture()?;
    fs::write(&path, r#"{"setup":{"arbitrary":true}}"#)?;
    assert!(preview(&app, &path).is_err_and(|error| error.code == "nothingToImport"));
    fs::write(
        &path,
        r#"{"setup":{"redis":{"dirs":[]},"common":{"showItem":{"nginx":false,"fake":false}}}}"#,
    )?;
    let approved = call(
        &app,
        "previewLegacyPreferences",
        json!({"path":path,"modules":["nginx","fake"]}),
    )?;
    assert_eq!(approved["completesOnboarding"], true);
    assert_eq!(
        approved["visibility"],
        json!([{"module":"nginx","visible":false}])
    );
    Ok(())
}

#[test]
fn reads_an_existing_profile_without_creating_a_lock_in_a_read_only_root() -> Result<()> {
    let parent = tempfile::tempdir()?;
    let root = parent.path().join("existing");
    let app = AppContext::with_registry(root.clone(), crate::registry::ModuleRegistry::default());
    fs::create_dir_all(&root)?;
    fs::write(
        root.join(FILE),
        r##"{"locale":"en","theme":"dark","accent":"#409eff"}"##,
    )?;
    fs::write(
        root.join(visibility::FILE),
        r#"{"onboardingVersion":1,"showItem":{}}"#,
    )?;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o555))?;
    let appearance = call(&app, "get", Value::Null);
    let startup = call(&app, "moduleStartup", Value::Null);
    let lock = root.join("legacy-preferences.lock").exists();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
    assert_eq!(appearance?["theme"], "dark");
    assert_eq!(startup?["onboardingVersion"], 1);
    assert!(!lock);
    Ok(())
}
