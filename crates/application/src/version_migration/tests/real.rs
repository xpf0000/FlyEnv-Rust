//! Inputs from the fixed Electron export and two actual private executable copies.
use super::*;

#[test]
#[ignore = "Run with tests/parity/version-notes/run.py --native-nginx"]
fn original_version_backup_round_trip() -> Result<()> {
    let argument = |name| std::env::var_os(name).ok_or_else(|| Error::new("fixture", name));
    let original = PathBuf::from(argument("FLYENV_VERSION_TEST_ORIGINAL")?);
    let notes = PathBuf::from(argument("FLYENV_VERSION_TEST_NOTES")?);
    let first = PathBuf::from(argument("FLYENV_VERSION_TEST_FIRST")?);
    let second = PathBuf::from(argument("FLYENV_VERSION_TEST_SECOND")?);
    let home = tempfile::tempdir()?;
    let root = home.path().join("data");
    let app = AppContext::open(root.clone())?;
    let before = fs::read(&original)?;
    let backup = fs::read(&notes)?;
    let args = json!({"preferences":original,"notes":notes});
    let request = || call(&app, "settings.previewLegacyVersions", args.clone());
    let preview = request()?;
    let item = &preview["modules"][0];
    assert_eq!(item["module"], "nginx");
    assert_eq!(item["selection"]["bin"], json!(second));
    assert_eq!(item["notes"], 2);
    let token = json!({"token":preview["token"]});
    assert_eq!(call(&app, "settings.cancelLegacyVersions", token)?, true);
    assert!(!root.join("nginx-preferences.json").exists());
    let token = json!({"token":request()?["token"]});
    let imported = call(&app, "settings.applyLegacyVersions", token)?;
    let row = &imported["modules"][0];
    assert_eq!(row["selected"], json!(second), "{row}");
    assert_eq!(row["directories"], 2, "{row}");
    assert_eq!(row["notes"], 2, "{row}");
    let saved = call(&app, "nginxPreferences.get", Value::Null)?;
    assert_eq!(
        saved["notes"][first.to_str().unwrap()],
        "First installed version"
    );
    assert_eq!(saved["notes"][second.to_str().unwrap()], "实际导入的备注");
    assert_eq!(call(&app, "nginx.status", json!({}))?["state"], "stopped");
    drop(app);
    let reopened = AppContext::open(root)?;
    assert_eq!(call(&reopened, "nginxPreferences.get", Value::Null)?, saved);
    let rows = call(
        &reopened,
        "application.installed",
        json!({
            "targets":[{"module":"nginx","dirs":saved["dirs"]}],"mode":"load"
        }),
    )?;
    let rows = rows[0]["items"].as_array().unwrap();
    for bin in [&first, &second] {
        assert!(
            rows.iter()
                .any(|row| row["bin"] == json!(bin)
                    && row["version"] == item["selection"]["version"])
        );
    }
    assert_eq!(fs::read(original)?, before);
    assert_eq!(fs::read(notes)?, backup);
    assert_eq!(
        call(&reopened, "nginx.status", json!({}))?["state"],
        "stopped"
    );
    println!(
        "original Electron user.json and notes restored two real same-version Nginx copies; selection, notes, rescan and source hashes verified; stopped"
    );
    Ok(())
}

#[test]
#[ignore = "Runs the real Apple or FLYENV_APACHE_WRAPPER installation in an isolated profile"]
fn apache_original_wrapper_round_trip() -> Result<()> {
    let wrapper = std::env::var_os("FLYENV_APACHE_WRAPPER")
        .map_or_else(|| PathBuf::from("/usr/sbin/apachectl"), PathBuf::from)
        .canonicalize()?;
    let executable = wrapper.with_file_name("httpd");
    let installation = wrapper
        .parent()
        .and_then(Path::parent)
        .expect("installation root");
    let reported = std::process::Command::new(&wrapper).arg("-v").output()?;
    assert!(reported.status.success());
    let banner = String::from_utf8_lossy(&reported.stdout);
    let version = banner
        .split_whitespace()
        .find_map(|word| word.strip_prefix("Apache/"))
        .expect("original wrapper version banner");
    let home = tempfile::tempdir()?;
    let copy = home.path().join("user.json");
    let notes = home.path().join("notes.json");
    fs::write(
        &copy,
        json!({"server":{"apache":{"current":{
            "bin":wrapper,"path":installation,"version":version
        }}}})
        .to_string(),
    )?;
    let key = json!(["apache", version, wrapper, installation]).to_string();
    fs::write(
        &notes,
        json!({"format":"flyenv-installed-version-notes","version":1,
        "notes":{(key):"Original wrapper note"}})
        .to_string(),
    )?;
    let root = home.path().join("native");
    let app = AppContext::open(root.clone())?;
    let preview = call(
        &app,
        "settings.previewLegacyVersions",
        json!({"preferences":copy,"notes":notes}),
    )?;
    let applied = call(
        &app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    assert_eq!(
        applied["modules"][0]["selected"],
        json!(executable),
        "{applied}"
    );
    assert_eq!(applied["modules"][0]["notes"], 1);
    assert_eq!(call(&app, "apache.status", json!({}))?["state"], "stopped");
    drop(app);
    let reopened = AppContext::open(root)?;
    let saved = call(&reopened, "apachePreferences.get", Value::Null)?;
    assert_eq!(saved["selected"], json!(executable));
    assert_eq!(
        saved["notes"][executable.to_str().unwrap()],
        "Original wrapper note"
    );
    println!(
        "Apache {version}: restored the selected installation and note from {}",
        wrapper.display()
    );
    Ok(())
}
