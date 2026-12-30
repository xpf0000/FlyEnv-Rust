use super::*;
use crate::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

mod real;

fn call(app: &AppContext, route: &str, input: Value) -> Result<Value> {
    serde_json::from_str(&app.request(route, &input.to_string())?)
        .map_err(|error| Error::new("testResponse", error))
}

fn original_installation(base: &Path, name: &str) -> Result<(PathBuf, PathBuf)> {
    let path = base.join(name);
    fs::create_dir_all(path.join("sbin"))?;
    let bin = path.join("sbin/nginx");
    fs::write(
        &bin,
        "#!/bin/sh\nprintf 'nginx version: nginx/9.19.23\\n' >&2\n",
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    Ok((path, bin))
}

#[test]
fn confirmation_matches_full_installation_and_keeps_current_notes() -> Result<()> {
    let home = tempfile::tempdir()?;
    let base = home.path().canonicalize()?;
    let root = base.join("native");
    let (one, first) = original_installation(&base, "Custom first")?;
    let (two, second) = original_installation(&base, "Custom second")?;
    let old = base.join("user.json");
    let notes = base.join("notes.json");
    let prefs = json!({
        "setup": { "nginx":{"dirs":[one,two,"D:/old"]}, "alien":{"dirs":[two]} },
        "server": {"nginx":{"current":{"bin":second,"path":two,"version":"9.19.23","pid":1234,"note":"ignored"}}}
    }).to_string();
    fs::write(&old, &prefs)?;
    let key = |bin: &PathBuf, path: &PathBuf| json!(["nginx", "9.19.23", bin, path]).to_string();
    fs::write(
        &notes,
        json!({
            "format":"flyenv-installed-version-notes","version":1,
            "notes":{(key(&first, &one)):"Old remark", (key(&second, &two)):" Second remark "}
        })
        .to_string(),
    )?;
    let note_bytes = fs::read(&notes)?;
    let app = AppContext::open(root.clone())?;
    call(
        &app,
        "nginxPreferences.save",
        json!({
            "dirs":[], "notes":{(first.to_string_lossy()):"Keep my remark"}, "selected":""
        }),
    )?;
    let target = root.join("nginx-preferences.json");
    let initial = fs::read(&target)?;
    let args = json!({"preferences":old,"notes":notes});
    let preview = call(&app, "settings.previewLegacyVersions", args.clone())?;
    assert_eq!(preview["unavailable"], json!(["alien"]));
    assert_eq!(preview["modules"][0]["selection"]["bin"], json!(second));
    assert_eq!(preview["modules"][0]["invalidEntries"], 1);
    assert_eq!(preview["modules"][0]["notes"], 2);
    let token = json!({"token":preview["token"]});
    assert_eq!(
        call(&app, "settings.cancelLegacyVersions", token.clone())?,
        true
    );
    assert!(
        call(&app, "settings.applyLegacyVersions", token).is_err_and(|e| e.code == "staleImport")
    );
    assert_eq!(fs::read(&target)?, initial);
    let preview = call(&app, "settings.previewLegacyVersions", args.clone())?;
    let result = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    let row = &result["modules"][0];
    assert_eq!(row["changed"], true, "{row}");
    assert_eq!(row["directories"], 2);
    assert_eq!(row["selected"], json!(second), "{row}");
    assert_eq!(row["notes"], 1);
    let saved = call(&app, "nginxPreferences.get", Value::Null)?;
    assert_eq!(saved["notes"][first.to_str().unwrap()], "Keep my remark");
    assert_eq!(saved["notes"][second.to_str().unwrap()], "Second remark");
    let stale: Value = serde_json::from_slice(&initial).unwrap();
    assert!(
        call(
            &app,
            "nginxPreferences.saveChecked",
            json!({
                "expected":stale, "value":stale
            })
        )
        .is_err_and(|error| error.code == "conflict")
    );
    assert_eq!(call(&app, "nginxPreferences.get", Value::Null)?, saved);
    assert_eq!(call(&app, "nginx.status", json!({}))?["state"], "stopped");
    drop(app);
    let reopened = AppContext::open(root)?;
    assert_eq!(call(&reopened, "nginxPreferences.get", Value::Null)?, saved);
    let preview = call(&reopened, "settings.previewLegacyVersions", args)?;
    let repeat = call(
        &reopened,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    assert_eq!(repeat["modules"][0]["changed"], false);
    assert_eq!(fs::read_to_string(&old)?, prefs);
    assert_eq!(fs::read(&notes)?, note_bytes);
    Ok(())
}

#[test]
fn original_replacement_after_preview_never_selects_a_different_file() -> Result<()> {
    let home = tempfile::tempdir()?;
    let base = home.path().canonicalize()?;
    let (directory, bin) = original_installation(&base, "Original")?;
    let root = base.join("native");
    let copy = base.join("user.json");
    fs::write(
        &copy,
        json!({
            "setup":{"nginx":{"dirs":[directory]}},
            "server":{"nginx":{"current":{"bin":bin,"path":directory,"version":"9.19.23"}}}
        })
        .to_string(),
    )?;
    let app = AppContext::open(root)?;
    let preview = call(
        &app,
        "settings.previewLegacyVersions",
        json!({"preferences":copy}),
    )?;
    let prior = bin.with_extension("previous");
    fs::rename(&bin, &prior)?;
    fs::copy(&prior, &bin)?;
    let result = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    assert_eq!(result["modules"][0]["changed"], true);
    assert_eq!(result["modules"][0]["directories"], 1);
    assert!(result["modules"][0].get("selected").is_none());
    let preferences = call(&app, "nginxPreferences.get", Value::Null)?;
    assert_eq!(preferences["dirs"], json!([directory]));
    assert_eq!(preferences["selected"], "");
    Ok(())
}

#[test]
fn a_retargeted_alias_never_changes_the_committed_scan_root() -> Result<()> {
    use std::{
        os::unix::fs::symlink,
        thread,
        time::{Duration, Instant},
    };
    let home = tempfile::tempdir()?;
    let base = home.path().canonicalize()?;
    let (directory, bin) = original_installation(&base, "Original")?;
    let alias = base.join("Existing alias");
    let (replacement, other_bin) = original_installation(&base, "Replacement folder")?;
    symlink(&directory, &alias)?;
    let marker = base.join("probe started");
    let ready = base.join("new alias ready");
    fs::write(
        &bin,
        format!(
            "#!/bin/sh\n: > '{}'\nfor i in 1 2 3 4 5 6 7 8 9 10; do [ -f '{}' ] && break; sleep 0.2; done\nprintf 'nginx version: nginx/9.19.23\\n' >&2\n",
            marker.display(),
            ready.display(),
        ),
    )?;
    let root = base.join("native");
    let copy = base.join("user.json");
    fs::write(
        &copy,
        json!({"setup":{"nginx":{"dirs":[alias]}},
        "server":{"nginx":{"current":{"bin":alias.join("sbin/nginx"),"path":alias,"version":"9.19.23"}}}})
        .to_string(),
    )?;
    let profile = root.join("nginx-preferences.json");
    let app = AppContext::open(root)?;
    let preview = call(
        &app,
        "settings.previewLegacyVersions",
        json!({"preferences":copy}),
    )?;
    let committed = directory.clone();
    let change = thread::spawn(move || -> Result<()> {
        let until = Instant::now() + Duration::from_secs(4);
        while !marker.exists() && Instant::now() < until {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(marker.exists(), "version command did not run");
        let saved: Value = serde_json::from_slice(&fs::read(profile)?).expect("committed profile");
        assert_eq!(saved["dirs"], json!([committed]));
        fs::remove_file(&alias)?;
        symlink(&replacement, &alias)?;
        fs::write(ready, b"")?;
        Ok(())
    });
    let result = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    );
    change.join().expect("retarget worker completed")?;
    let result = result?;
    assert_eq!(result["modules"][0]["changed"], true, "{result}");
    assert_eq!(result["modules"][0]["directories"], 1);
    assert!(result["modules"][0].get("selected").is_none());
    assert!(
        result["modules"][0]["warnings"]
            .to_string()
            .contains("did not match a verified installation")
    );
    let saved = call(&app, "nginxPreferences.get", Value::Null)?;
    assert_eq!(saved["dirs"], json!([directory]));
    assert_eq!(saved["selected"], "");
    let cached = call(
        &app,
        "application.installed",
        json!({
            "mode":"cached","targets":[{"module":"nginx","dirs":[directory]}]
        }),
    )?;
    assert_eq!(cached[0]["state"], "ready");
    let rows = cached[0]["items"].as_array().expect("installation rows");
    assert!(rows.iter().any(|row| row["bin"] == json!(bin)));
    assert!(rows.iter().all(|row| row["bin"] != json!(other_bin)));
    assert!(
        call(&app, "nginx.check", json!({"bin":other_bin})).is_err_and(|e| e.code == "selection")
    );
    Ok(())
}

#[test]
fn a_directory_retargeted_before_confirmation_cannot_authorize_a_binary() -> Result<()> {
    use std::os::unix::fs::symlink;

    let home = tempfile::tempdir()?;
    let base = home.path().canonicalize()?;
    let (original, bin) = original_installation(&base, "Original")?;
    let (replacement, other_bin) = original_installation(&base, "Replacement")?;
    let alias = base.join("Scanned folder alias");
    symlink(original, &alias)?;
    let copy = base.join("user.json");
    fs::write(&copy, json!({"setup":{"nginx":{"dirs":[alias]}},
        "server":{"nginx":{"current":{"bin":alias.join("sbin/nginx"),"path":alias,"version":"9.19.23"}}}}).to_string())?;
    let app = AppContext::open(base.join("native"))?;
    assert!(call(&app, "nginx.check", json!({"bin":bin})).is_err_and(|e| e.code == "selection"));
    let preview = call(
        &app,
        "settings.previewLegacyVersions",
        json!({"preferences":copy}),
    )?;
    fs::remove_file(&alias)?;
    symlink(replacement, &alias)?;
    let result = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    let outcome = &result["modules"][0];
    assert_eq!(outcome["changed"], false, "{result}");
    assert!(
        outcome["warnings"]
            .to_string()
            .contains("directories are missing or changed")
    );
    assert!(call(&app, "nginx.check", json!({"bin":bin})).is_err_and(|e| e.code == "selection"));
    assert!(
        call(&app, "nginx.check", json!({"bin":other_bin})).is_err_and(|e| e.code == "selection")
    );
    let lists = call(
        &app,
        "application.installed",
        json!({
            "mode":"cached","targets":[{"module":"nginx","dirs":[]}]
        }),
    )?;
    assert_eq!(lists[0]["state"], "unscanned");
    Ok(())
}

#[test]
fn a_failed_directory_save_does_not_probe_or_authorize_its_installation() -> Result<()> {
    let home = tempfile::tempdir()?;
    let base = home.path().canonicalize()?;
    let root = base.join("native");
    let (directory, bin) = original_installation(&base, "Not approved")?;
    let marker = base.join("unexpected scan");
    fs::write(
        &bin,
        format!(
            "#!/bin/sh\n: > '{}'\nprintf 'nginx version: nginx/9.19.23\\n' >&2\n",
            marker.display()
        ),
    )?;
    let copy = base.join("user.json");
    fs::write(
        &copy,
        json!({"setup":{"nginx":{"dirs":[directory]}},
        "server":{"nginx":{"current":{"bin":bin,"path":directory,"version":"9.19.23"}}}})
        .to_string(),
    )?;
    let app = AppContext::open(root.clone())?;
    let before = call(
        &app,
        "nginxPreferences.save",
        json!({"dirs":[],"selected":"","notes":{}}),
    )?;
    let preview = call(
        &app,
        "settings.previewLegacyVersions",
        json!({"preferences":copy}),
    )?;
    let original = fs::metadata(&root)?.permissions();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o500))?;
    let result = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    );
    fs::set_permissions(&root, original)?;
    let result = result?;
    assert_eq!(
        result["modules"][0]["error"]["code"], "preferences",
        "{result}"
    );
    assert_eq!(result["modules"][0]["changed"], false);
    assert_eq!(call(&app, "nginxPreferences.get", Value::Null)?, before);
    assert!(!marker.exists());
    assert!(call(&app, "nginx.check", json!({"bin":bin})).is_err_and(|e| e.code == "selection"));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn runtime_notes_import_uses_verified_release_and_preserves_exact_and_legacy_remarks() -> Result<()>
{
    let temp = tempfile::tempdir()?;
    let base = temp.path().canonicalize()?;
    let app = AppContext::open(base.join("native"))?;
    let mut dirs = Vec::new();
    let mut keys = Vec::new();
    let mut old = serde_json::Map::new();
    for name in ["kept", "legacy", "new"] {
        let dir = base.join(name);
        let bin = dir.join("bin/node");
        fs::create_dir_all(dir.join("bin"))?;
        fs::write(&bin, "#!/bin/sh\necho v23.12.30\n")?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
        let key = json!(["node", "23.12.30", bin, dir]).to_string();
        old.insert(key.clone(), json!(format!(" imported {name} ")));
        dirs.push(dir);
        keys.push(key);
    }
    let legacy = dirs[1].join("bin/node").to_string_lossy().into_owned();
    let prefs = base.join("user.json");
    let notes = base.join("notes.json");
    fs::write(&prefs, json!({"setup":{"node":{"dirs":dirs}}}).to_string())?;
    fs::write(
        &notes,
        json!({"format":"flyenv-installed-version-notes","version":1,"notes":old}).to_string(),
    )?;
    call(
        &app,
        "nodePreferences.save",
        json!({"selected":"","dirs":[],
        "notes":{(keys[0].clone()):"Keep exact", (legacy.clone()):"Keep legacy"}}),
    )?;
    for expected in [1, 0] {
        let preview = call(
            &app,
            "settings.previewLegacyVersions",
            json!({"preferences":prefs,"notes":notes}),
        )?;
        let result = call(
            &app,
            "settings.applyLegacyVersions",
            json!({"token":preview["token"]}),
        )?;
        assert_eq!(result["modules"][0]["notes"], expected, "{result}");
        let saved = call(&app, "nodePreferences.get", Value::Null)?;
        assert_eq!(
            saved["notes"],
            json!({
                (keys[0].clone()): "Keep exact", (legacy.clone()):"Keep legacy", (keys[2].clone()):"imported new"
            })
        );
    }
    Ok(())
}

#[test]
fn search_directories_respect_the_available_plugin_set() -> Result<()> {
    let base = tempfile::tempdir()?;
    let dir = base.path().canonicalize()?;
    let mut supported = std::collections::BTreeSet::from([
        "elasticsearch",
        "meilisearch",
        "typesense",
        "zincsearch",
    ]);
    let mut setup = json!({});
    for id in supported.iter().copied().chain(["opensearch"]) {
        setup[id] = json!({"dirs":[dir, dir, "relative"]});
    }
    let data = json!({"setup":setup}).to_string();
    let hidden = source::parse(Some(&data), None, &supported)?;
    assert_eq!(hidden.unavailable, ["opensearch"]);
    assert!(!hidden.modules.contains_key("opensearch"));
    supported.insert("opensearch");
    let parsed = source::parse(Some(&data), None, &supported)?;
    assert!(parsed.unavailable.is_empty());
    for id in supported {
        let entry = &parsed.modules[id];
        assert_eq!(entry.directories.len(), 1, "{id}");
        assert_eq!(entry.directories[0].still_available(), Some(dir.as_path()));
        assert_eq!(entry.invalid_entries, 1, "{id}");
    }
    Ok(())
}
