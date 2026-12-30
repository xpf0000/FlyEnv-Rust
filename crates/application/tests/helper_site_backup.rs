//! The selected Site backup is ordinary user data. Only an accepted registration
//! can make the renderer schedule its separate Hosts synchronization.
#![cfg(any(windows, target_os = "macos"))]
use flyenv_application::AppContext;
use flyenv_shared::Result;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn preview(app: &AppContext, path: &Path) -> Result<Value> {
    #[cfg(windows)]
    let data = app.preview_site_backup(path)?;
    #[cfg(target_os = "macos")]
    let data = app.request(
        "hosts.ext.previewLegacySites",
        &json!({"path":path}).to_string(),
    )?;
    Ok(serde_json::from_str(&data).unwrap())
}

fn submit(app: &AppContext, plan: &Value) -> Result<String> {
    app.request(
        "hosts.ext.applyLegacySites",
        &json!({"token": plan["token"]}).to_string(),
    )
}

fn registration(folder: &Path) -> Value {
    json!({"id":31, "type":"php", "name":"probe.test", "alias":"", "root":folder,
           "useSSL":false, "port":{"nginx":18180,"nginx_ssl":0}, "nginx":{"rewrite":""}, "ssl":{}})
}

#[test]
fn tomcat_export_counts_pending_review_without_exposing_it_to_the_editor() {
    let home = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let catalog =
        || serde_json::from_str::<Value>(&app.request("tomcat.ext.sites", "{}").unwrap()).unwrap();
    assert_eq!(catalog()["hasSites"], false);
    app.request("hosts.ext.sites", "{}").unwrap();
    let hosts = home.path().join("hosts");
    let mut pending = registration(home.path());
    pending["legacyReview"] = json!(true);
    for kind in ["php", "tomcat"] {
        pending["type"] = json!(kind);
        fs::write(hosts.join("host.json"), json!([pending]).to_string()).unwrap();
        let data = catalog();
        assert_eq!(data["hasSites"], true);
        assert_eq!(data["items"], json!([]));
        assert_eq!(data["otherNames"], json!([]));
    }
}

#[test]
fn backup_cancellation_change_and_confirmation_use_the_real_provider_once() {
    let home = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let output = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let path = input.path().join("hosts-custom.json");
    let saved = home.path().join("hosts/host.json");
    let source = json!([registration(input.path())]).to_string();
    fs::write(&path, &source).unwrap();
    #[cfg(windows)]
    assert_eq!(
        app.request(
            "hosts.ext.previewLegacySites",
            &json!({"path":path}).to_string()
        )
        .unwrap_err()
        .code,
        "staleImport"
    );
    let select = || preview(&app, &path).unwrap();
    let first = select();
    assert_eq!(first["count"], 1);
    let cancel = || {
        app.request(
            "hosts.ext.cancelLegacySites",
            &json!({"token":first["token"]}).to_string(),
        )
        .unwrap()
    };
    assert_eq!(cancel(), "true");
    assert_eq!(cancel(), "false");
    assert_eq!(submit(&app, &first).unwrap_err().code, "staleImport");
    let before = select();
    fs::write(&path, format!("{source}\n")).unwrap();
    assert_eq!(submit(&app, &before).unwrap_err().code, "importConflict");
    fs::write(&path, &source).unwrap();
    let fragments = [
        ("nginx", "index home.html;"),
        ("apache", "<VirtualHost *:80>\n</VirtualHost>"),
        ("rewrite", "location / { try_files $uri /other.php; }"),
    ];
    for (engine, content) in fragments {
        let before = select();
        fs::write(
            input.path().join(format!("probe.test.{engine}.conf")),
            content,
        )
        .unwrap();
        assert_eq!(submit(&app, &before).unwrap_err().code, "importConflict");
        assert_eq!(submit(&app, &before).unwrap_err().code, "staleImport");
    }
    assert!(!saved.exists());
    let plan = select();
    assert_eq!(plan["entries"][0]["status"], "needsReview");
    let reply: Value = serde_json::from_str(&submit(&app, &plan).unwrap()).unwrap();
    assert_eq!(reply["items"][0]["id"], "31");
    assert_eq!(submit(&app, &plan).unwrap_err().code, "staleImport");
    assert_eq!(select()["count"], 0);
    let snapshot = fs::read(&saved).unwrap();
    let dest = output.path().join("hosts-custom.json");
    assert_eq!(app.export_site_backup(&dest).unwrap(), 0);
    let rows: Value = serde_json::from_slice(&fs::read(&dest).unwrap()).unwrap();
    assert_eq!(rows[0]["id"], 31);
    for (engine, content) in fragments {
        let name = format!("probe.test.{engine}.conf");
        assert_eq!(
            fs::read_to_string(input.path().join(&name)).unwrap(),
            content
        );
        assert_eq!(
            fs::read_to_string(output.path().join(&name)).unwrap(),
            content
        );
    }
    let keep = output.path().join("probe.test.nginx.conf");
    fs::write(&keep, "keep").unwrap();
    assert_eq!(app.export_site_backup(&dest).unwrap(), 3);
    assert_eq!(fs::read_to_string(keep).unwrap(), "keep");
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    assert_eq!(fs::read(saved).unwrap(), snapshot);
}

#[test]
fn picker_rejects_internal_and_linked_files_and_bounds_the_primary_by_bytes() {
    let home = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let internal = home.path().join("hosts-custom.json");
    fs::write(&internal, "[]").unwrap();
    assert!(preview(&app, &internal).is_err());
    assert!(app.export_site_backup(&internal).is_err());
    let path = input.path().join("站点 备份.json");
    fs::write(&path, "[]").unwrap();
    let link = input.path().join("second.json");
    fs::hard_link(&path, &link).unwrap();
    assert!(preview(&app, &link).is_err());
    fs::remove_file(link).unwrap();
    let exactly = format!("[]{}", " ".repeat(5 * 1024 * 1024 - 2));
    fs::write(&path, &exactly).unwrap();
    assert_eq!(preview(&app, &path).unwrap()["count"], 0);
    fs::write(&path, exactly + " ").unwrap();
    assert_eq!(preview(&app, &path).unwrap_err().code, "legacySitesLimit");
    assert!(!home.path().join("hosts/host.json").exists());
}

#[cfg(windows)]
#[test]
fn import_rejects_the_whole_input_if_any_original_key_is_missing() {
    let home = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let path = input.path().join("hosts-custom.json");
    for data in ["", "  ", "{}", "not a backup", "[null]"] {
        fs::write(&path, data).unwrap();
        assert_eq!(preview(&app, &path).unwrap_err().code, "legacySites");
    }
    let row = registration(input.path());
    for field in [
        "id", "name", "alias", "useSSL", "ssl", "port", "nginx", "root",
    ] {
        let mut bad = row.clone();
        bad.as_object_mut().unwrap().remove(field);
        fs::write(&path, json!([row, bad]).to_string()).unwrap();
        assert_eq!(preview(&app, &path).unwrap_err().code, "legacySites");
    }
    assert!(!home.path().join("hosts/host.json").exists());
}

#[test]
fn companions_have_their_own_aggregate_limit() {
    let home = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let path = input.path().join("hosts-custom.json");
    fs::write(&path, json!([registration(input.path())]).to_string()).unwrap();
    fs::write(
        input.path().join("probe.test.apache.conf"),
        "a".repeat(5 * 1024 * 1024 + 1),
    )
    .unwrap();
    let plan = preview(&app, &path).unwrap();
    assert_eq!(plan["entries"][0]["archivedVhost"], true);
    fs::write(
        input.path().join("probe.test.nginx.conf"),
        "b".repeat(3 * 1024 * 1024),
    )
    .unwrap();
    assert_eq!(preview(&app, &path).unwrap_err().code, "size");
    assert!(!home.path().join("hosts/host.json").exists());
}

#[cfg(windows)]
#[test]
fn oversized_primary_is_reported_before_opening_for_data() {
    use std::os::windows::fs::OpenOptionsExt;
    let home = tempfile::tempdir().unwrap();
    let input = tempfile::tempdir().unwrap();
    let app = AppContext::open(home.path().into()).unwrap();
    let path = input.path().join("hosts-custom.json");
    let held = fs::File::options()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    held.set_len(5 * 1024 * 1024 + 1).unwrap();
    assert!(fs::File::open(&path).is_err());
    assert_eq!(preview(&app, &path).unwrap_err().code, "legacySitesLimit");
    drop(held);
}
