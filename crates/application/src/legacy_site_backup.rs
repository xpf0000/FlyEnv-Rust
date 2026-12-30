//! Decode the fixed original Site registry without loading the old Electron owner.
use flyenv_hosts::{LegacySiteBackup, MAX_SITE_BACKUP as MAX_JSON};
use flyenv_shared::{Error, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[cfg(target_os = "macos")]
use {
    crate::settings::legacy::{read_copy, read_copy as read_companion},
    base64::{Engine, engine::general_purpose::STANDARD},
    rsa::{RsaPublicKey, pkcs8::DecodePublicKey, traits::PublicKeyParts},
    std::sync::OnceLock,
};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use {
    toolbar_rows as rows,
    windows::{read_companion, read_copy},
};

fn invalid() -> Error {
    Error::new(
        "legacySites",
        "Choose a valid original host.json or hosts-custom.json copy",
    )
}

fn over_limit() -> Error {
    Error::new(
        "legacySitesLimit",
        "The site backup exceeds the 5 MiB JSON limit",
    )
}

// Host/Index.vue validates the complete array before looking up any companions.
// The Windows toolbar accepts a JSON export, never an internal registry copy.
#[cfg(any(windows, test))]
fn toolbar_rows(source: &str) -> Result<Vec<Value>> {
    let rows: Vec<Value> = serde_json::from_str(source).map_err(|_| invalid())?;
    let keys = [
        "id", "name", "alias", "useSSL", "ssl", "port", "nginx", "root",
    ];
    if !rows
        .iter()
        .all(|row| keys.iter().all(|key| row.get(key).is_some()))
    {
        return Err(invalid());
    }
    Ok(rows)
}

#[cfg(target_os = "macos")]
pub(crate) fn rows(source: &str) -> Result<Vec<Value>> {
    const PUBLIC_KEY: &str = include_str!("legacy-site-public.pub");
    // Original NodeRSA splits private-encryption input at 86 bytes for this 1024-bit key.
    const MAX_ENCODED: usize = (MAX_JSON.div_ceil(86) * 128).div_ceil(3) * 4;
    static KEY: OnceLock<Option<RsaPublicKey>> = OnceLock::new();
    let text = source.trim();
    if text.is_empty() || matches!(text.as_bytes()[0], b'[' | b'{') {
        if source.len() > MAX_JSON {
            return Err(over_limit());
        }
        return if text.is_empty() {
            Ok(Vec::new())
        } else {
            serde_json::from_str(text).map_err(|_| invalid())
        };
    }
    if text.len() > MAX_ENCODED {
        return Err(over_limit());
    }
    let encoded = STANDARD.decode(text).map_err(|_| invalid())?;
    let key = KEY
        .get_or_init(|| RsaPublicKey::from_public_key_pem(PUBLIC_KEY).ok())
        .as_ref()
        .ok_or_else(invalid)?;
    if encoded.is_empty() || encoded.len() % key.size() != 0 {
        return Err(invalid());
    }
    let mut data = Vec::new();
    for block in encoded.chunks_exact(key.size()) {
        let bytes = crate::legacy_rsa::recover_block(key, block).ok_or_else(invalid)?;
        if data.len() + bytes.len() > MAX_JSON {
            return Err(over_limit());
        }
        data.extend(bytes);
    }
    serde_json::from_slice(&data).map_err(|_| invalid())
}

pub(crate) fn read(root: &Path, path: &Path) -> Result<LegacySiteBackup> {
    let source = read_copy(root, path)?;
    let mut backup = LegacySiteBackup {
        digest: format!("{:x}", Sha256::digest(source.as_bytes())),
        rows: rows(&source)?,
    };
    backup.read_companions(path, |p| read_companion(root, p))?;
    Ok(backup)
}

impl crate::AppContext {
    /// Called only with a path returned by the app's native Save dialog.
    pub fn export_site_backup(&self, path: &Path) -> Result<usize> {
        #[cfg(windows)]
        windows::check_destination(&self.root, path)?;
        let response = self.request("hosts.ext.exportSites", "{}")?;
        let source: String = serde_json::from_str(&response).map_err(|_| invalid())?;
        self.admission.request(false, || {
            flyenv_hosts::export_site_backup(&self.root, path, &source)
        })
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn registration(id: u64, name: &str, port: u16, root: &Path) -> Value {
        serde_json::json!({
            "id":id, "type":"php", "name":name, "alias":"", "root":root, "useSSL":false,
            "port":{"nginx":port, "nginx_ssl":0}, "nginx":{"rewrite":""}, "ssl":{}
        })
    }

    #[test]
    fn toolbar_validates_all_eight_fields_before_opening_companion_files() {
        let row = registration(11, "same.test", 18081, Path::new("/tmp"));
        assert_eq!(
            toolbar_rows(&serde_json::json!([row]).to_string()).unwrap(),
            std::slice::from_ref(&row)
        );
        assert!(toolbar_rows("[]").unwrap().is_empty());
        // cloneTomcatSiteHost and our Tomcat provider both omit the two
        // Web-only fields. The original Windows toolbar rejects such a mix.
        let mut tomcat = serde_json::to_value(flyenv_tomcat::site::Site::default()).unwrap();
        tomcat["type"] = Value::from("tomcat");
        assert!(tomcat.get("alias").is_none() && tomcat.get("nginx").is_none());
        assert!(toolbar_rows(&serde_json::json!([row, tomcat]).to_string()).is_err());
        for text in ["", "  ", "null", "{}", "not a backup", "[null]"] {
            assert!(toolbar_rows(text).is_err());
        }
        for key in [
            "id", "name", "alias", "useSSL", "ssl", "port", "nginx", "root",
        ] {
            let mut bad = row.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(toolbar_rows(&serde_json::json!([row, bad]).to_string()).is_err());
        }
    }

    #[test]
    fn exported_site_fragments_round_trip_by_id_and_do_not_replace_companions() {
        let home = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let root = home.path();
        let output = dir.path().join("hosts-custom.json");
        let managed = root.join("hosts/vhost/managed/nginx");
        std::fs::create_dir_all(&managed).unwrap();
        std::fs::write(root.join("hosts/initialized"), "").unwrap();
        let rows = vec![
            registration(11, "same.test", 18081, dir.path()),
            registration(12, "Same.test", 18082, dir.path()),
            registration(13, "other.test", 18083, dir.path()),
        ];
        std::fs::write(
            root.join("hosts/host.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
        for n in 11..=13 {
            std::fs::write(
                managed.join(format!("{n}.conf")),
                format!("index page-{n}.html;"),
            )
            .unwrap();
        }
        let sources = || {
            std::iter::once(root.join("hosts/host.json"))
                .chain((11..=13).map(|n| managed.join(format!("{n}.conf"))))
                .map(|path| std::fs::read(path).unwrap())
                .collect::<Vec<_>>()
        };
        let original = sources();
        let app = crate::AppContext::open(root.into()).unwrap();
        assert!(app.export_site_backup(&root.join("other.json")).is_err());
        assert!(!root.join("other.json").exists());
        assert_eq!(app.export_site_backup(&output).unwrap(), 2);
        assert!(!dir.path().join("same.test.nginx.conf").exists());
        assert!(!dir.path().join("Same.test.nginx.conf").exists());
        assert_eq!(sources(), original);
        let exported = std::fs::read(&output).unwrap();
        let other = dir.path().join("other.test.nginx.conf");
        assert_eq!(
            std::fs::read_to_string(&other).unwrap(),
            "index page-13.html;"
        );
        std::fs::write(&other, "index preserved.htm;").unwrap();
        assert_eq!(app.export_site_backup(&output).unwrap(), 3);
        assert_eq!(std::fs::read(&output).unwrap(), exported);
        assert_eq!(
            std::fs::read_to_string(&other).unwrap(),
            "index preserved.htm;"
        );
        let next = tempfile::tempdir().unwrap();
        let app = crate::AppContext::open(next.path().into()).unwrap();
        let call = |route: &str, body: Value| -> Value {
            serde_json::from_str(
                &app.request(&format!("hosts.ext.{route}"), &body.to_string())
                    .unwrap(),
            )
            .unwrap()
        };
        let preview = call("previewLegacySites", serde_json::json!({"path": output}));
        assert_eq!(preview["count"], 3);
        assert_eq!(preview["entries"][2]["ambiguousVhost"], true);
        let list = call(
            "applyLegacySites",
            serde_json::json!({"token":preview["token"]}),
        );
        for n in 11..=13 {
            let text = call(
                "readSiteVhost",
                serde_json::json!({"engine":"nginx","site":{"id":n.to_string(),"revision":list["revision"]}}),
            );
            let full = text["file"]["text"].as_str().unwrap();
            let indexes = full
                .lines()
                .map(str::trim)
                .filter(|s| s.starts_with("index "))
                .collect::<Vec<_>>();
            assert_eq!(indexes, [format!("index page-{n}.html;")]);
            assert!(full.contains(&format!("listen {};", 18070 + n)));
            assert_eq!(
                std::fs::read_to_string(text["file"]["path"].as_str().unwrap()).unwrap(),
                full
            );
        }
        assert_eq!(sources(), original);
        assert_eq!(std::fs::read(&output).unwrap(), exported);
        assert_eq!(std::fs::read(other).unwrap(), b"index preserved.htm;");
    }

    #[test]
    fn new_export_keeps_the_imported_archive_and_the_current_document_inert() {
        let input = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        let source = input.path().join("hosts-custom.json");
        let output = dest.path().join("hosts-custom.json");
        let row = registration(51, "archive.test", 18051, input.path());
        std::fs::write(&source, serde_json::to_vec(&[row]).unwrap()).unwrap();
        let old = "server { include archived.conf; }";
        let latest = "server { include hand-written.conf; }";
        std::fs::write(input.path().join("archive.test.nginx.conf"), old).unwrap();
        let check = |home: &Path, file: &Path, edit: bool| {
            let app = crate::AppContext::open(home.to_path_buf()).unwrap();
            let call = |route: &str, body: Value| -> Value {
                serde_json::from_str(
                    &app.request(&format!("hosts.ext.{route}"), &body.to_string())
                        .unwrap(),
                )
                .unwrap()
            };
            let preview = call("previewLegacySites", serde_json::json!({"path":file}));
            assert_eq!(preview["count"], 1, "{preview}");
            assert_eq!(preview["entries"][0]["archivedVhost"], true);
            let list = call(
                "applyLegacySites",
                serde_json::json!({"token":preview["token"]}),
            );
            let target = serde_json::json!({"engine":"nginx","site":{"id":"51","revision":list["revision"]}});
            let actual = call("readSiteVhost", target.clone());
            let text = actual["file"]["text"].as_str().unwrap();
            assert!(
                text.contains("listen 18051;")
                    && !text.contains("archived.conf")
                    && !text.contains("hand-written.conf")
            );
            if edit {
                let saved = call(
                    "saveSiteVhost",
                    serde_json::json!({"target":target,"text":latest,"revision":actual["file"]["revision"]}),
                );
                assert_eq!(saved["file"]["text"], latest);
                assert_eq!(app.export_site_backup(&output).unwrap(), 0);
            }
        };
        check(home.path(), &source, true);
        let backup: Value = serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
        assert_eq!(backup[0]["flyenvArchivedVhost"]["nginx"], old);
        assert_eq!(backup[0]["flyenvSavedVhost"]["nginx"], latest);
        assert_eq!(
            std::fs::read_to_string(dest.path().join("archive.test.nginx.conf")).unwrap(),
            latest
        );
        let next = tempfile::tempdir().unwrap();
        check(next.path(), &output, false);
    }

    #[test]
    fn backup_preview_tracks_added_changed_and_removed_companions_and_rejects_links() {
        let home = tempfile::tempdir().unwrap();
        let input = tempfile::tempdir().unwrap();
        let path = input.path().join("hosts-custom.json");
        let name = "probe.test";
        let mut row = registration(31, name, 18180, input.path());
        let write =
            |row: &Value| std::fs::write(&path, serde_json::to_vec(&[row]).unwrap()).unwrap();
        write(&row);
        let nginx = input.path().join("probe.test.nginx.conf");
        let apache = input.path().join("probe.test.apache.conf");
        let rewrite = input.path().join("probe.test.rewrite.conf");
        let app = crate::AppContext::open(home.path().into()).unwrap();
        let preview = || -> Value {
            let source = serde_json::json!({"path":path});
            serde_json::from_str(
                &app.request("hosts.ext.previewLegacySites", &source.to_string())
                    .unwrap(),
            )
            .unwrap()
        };
        let apply = |p: &Value| {
            app.request(
                "hosts.ext.applyLegacySites",
                &serde_json::json!({"token":p["token"]}).to_string(),
            )
        };
        let initial = preview();
        std::fs::write(&nginx, "index home.html;").unwrap();
        assert_eq!(apply(&initial).unwrap_err().code, "importConflict");
        let before = preview();
        std::fs::write(&nginx, "index changed.html;").unwrap();
        assert_eq!(apply(&before).unwrap_err().code, "importConflict");
        let before = preview();
        std::fs::remove_file(&nginx).unwrap();
        assert_eq!(apply(&before).unwrap_err().code, "importConflict");
        std::os::unix::fs::symlink(&path, &nginx).unwrap();
        assert!(read(home.path(), &path).is_err());
        std::fs::remove_file(&nginx).unwrap();
        std::fs::hard_link(&path, &nginx).unwrap();
        assert!(read(home.path(), &path).is_err());
        std::fs::remove_file(&nginx).unwrap();
        row["flyenvVhost"] = serde_json::json!({"nginx":"include example.conf;"});
        write(&row);
        assert_eq!(preview()["count"], 0);
        row.as_object_mut().unwrap().remove("flyenvVhost");
        write(&row);
        std::fs::write(&nginx, "index home.html;").unwrap();
        std::fs::write(&apache, "<VirtualHost *:80>\n</VirtualHost>").unwrap();
        std::fs::write(&rewrite, "location / { try_files $uri /other.php; }").unwrap();
        let plan = preview();
        assert_eq!(plan["entries"][0]["archivedVhost"], true);
        assert_eq!(plan["entries"][0]["customRewrite"], true);
        assert_eq!(plan["entries"][0]["status"], "needsReview");
        apply(&plan).unwrap();
        let data: Value =
            serde_json::from_slice(&std::fs::read(home.path().join("hosts/host.json")).unwrap())
                .unwrap();
        assert_eq!(data[0]["flyenvVhost"]["nginx"], "index home.html;");
        assert!(data[0]["flyenvVhost"]["apache"].is_null());
        assert_eq!(
            data[0]["flyenvArchivedVhost"]["apache"],
            std::fs::read_to_string(&apache).unwrap()
        );
        assert_eq!(
            data[0]["nginx"]["rewrite"],
            std::fs::read_to_string(&rewrite).unwrap()
        );
        assert_eq!(preview()["count"], 0);
    }

    #[test]
    fn native_export_does_not_rebind_missing_settings_to_stale_files() {
        let home = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let folder = external.path();
        let path = folder.join("hosts-custom.json");
        let source =
            serde_json::to_string(&[registration(51, "old.test", 18080, home.path())]).unwrap();
        std::fs::write(folder.join("old.test.nginx.conf"), "index wrong.html;").unwrap();
        std::fs::write(folder.join("old.test.rewrite.conf"), "wordpress").unwrap();
        std::os::unix::fs::symlink(&path, folder.join("old.test.apache.conf")).unwrap();
        flyenv_hosts::export_site_backup(home.path(), &path, &source).unwrap();
        let backup = read(home.path(), &path).unwrap();
        let row = &backup.rows[0];
        assert_eq!(row["nginx"]["rewrite"], "");
        assert!(row["flyenvVhost"].is_null());
        assert!(row["flyenvArchivedVhost"].is_null());
        assert!(row["flyenvBackupVersion"].is_null());
        assert_eq!(
            std::fs::read_to_string(folder.join("old.test.nginx.conf")).unwrap(),
            "index wrong.html;"
        );
    }

    #[test]
    fn export_checks_the_final_json_limit_before_writing_any_file() {
        let home = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let path = external.path().join("hosts-custom.json");
        let mut row = registration(51, "huge.test", 18080, home.path());
        row["flyenvVhost"] = serde_json::json!({"nginx": "index safe.html;"});
        row["mark"] = Value::String(String::new());
        let empty = serde_json::to_string(&[&row]).unwrap().len();
        row["mark"] = Value::String("x".repeat(MAX_JSON - empty));
        let source = serde_json::to_string(&[row]).unwrap();
        assert_eq!(source.len(), MAX_JSON);
        // Adding the snapshot marker pushes the actual UTF-8 file over 5 MiB.
        let error = flyenv_hosts::export_site_backup(home.path(), &path, &source).unwrap_err();
        assert_eq!(error.code, "legacySitesLimit");
        assert!(external.path().read_dir().unwrap().next().is_none());
        std::fs::write(&path, "unchanged").unwrap();
        let error =
            flyenv_hosts::export_site_backup(home.path(), &path, &(source + " ")).unwrap_err();
        assert_eq!(error.code, "legacySitesLimit");
        assert_eq!(std::fs::read_to_string(path).unwrap(), "unchanged");
    }

    #[test]
    fn plain_site_backup_limit_is_inclusive_and_names_cannot_escape_the_folder() {
        let home = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let folder = external.path().join("dir");
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("hosts-custom.json");
        let mut body = String::from("[]");
        body.push_str(&" ".repeat(MAX_JSON - 2));
        assert!(rows(&body).is_ok());
        body.push(' ');
        assert_eq!(rows(&body).unwrap_err().code, "legacySitesLimit");
        let mut row = registration(12, "../escape", 18080, home.path());
        row["flyenvVhost"] = serde_json::json!({"nginx":"index safe.html;"});
        let body = serde_json::to_string(&[row]).unwrap();
        assert_eq!(
            flyenv_hosts::export_site_backup(home.path(), &path, &body).unwrap(),
            1
        );
        assert!(!external.path().join("escape.nginx.conf").exists());
        std::fs::write(
            external.path().join("escape.apache.conf"),
            "DirectoryIndex hello.php",
        )
        .unwrap();
        let data = read(home.path(), &path).unwrap();
        assert!(data.rows[0]["flyenvVhost"]["apache"].is_null());
    }

    #[test]
    #[ignore = "run through tests/parity/legacy-sites/run.py with original fixtures"]
    fn decodes_backups_written_by_the_fixed_original_host_registry() {
        let encrypted = PathBuf::from(
            std::env::var_os("FLYENV_LEGACY_SITE_ENCRYPTED").expect("encrypted fixture path"),
        );
        let plaintext = PathBuf::from(
            std::env::var_os("FLYENV_LEGACY_SITE_PLAINTEXT").expect("plaintext fixture path"),
        );

        for path in [encrypted, plaintext] {
            let root = tempfile::tempdir().unwrap();
            let before = std::fs::read(&path).unwrap();
            let backup = read(root.path(), &path).unwrap();
            assert_eq!(backup.rows.len(), 2);
            assert_eq!(backup.rows[0]["id"], 1731234567890u64);
            assert_eq!(backup.rows[1]["id"], "park-fixture-0001");
            assert!(
                backup.rows[1]["ssl"]["cert"]
                    .as_str()
                    .unwrap()
                    .ends_with("missing.pem")
            );
            assert_eq!(backup.rows[0]["name"], "localhost");

            let app = crate::AppContext::open(root.path().into()).unwrap();
            let call = |operation: &str, args: Value| -> Value {
                serde_json::from_str(
                    &app.request(&format!("hosts.ext.{operation}"), &args.to_string())
                        .unwrap(),
                )
                .unwrap()
            };
            let source = serde_json::json!({"path":path});
            let destination = root.path().join("hosts/host.json");
            let preview = call("previewLegacySites", source.clone());
            assert_eq!(preview["count"], 2);
            assert!(!destination.exists());
            let cancelled = call(
                "cancelLegacySites",
                serde_json::json!({"token":preview["token"]}),
            );
            assert_eq!(cancelled, true);
            assert!(!destination.exists());
            let preview = call("previewLegacySites", source.clone());
            let imported = call(
                "applyLegacySites",
                serde_json::json!({"token":preview["token"]}),
            );
            assert_eq!(imported["items"][0]["id"], "1731234567890");
            assert_eq!(imported["items"][1]["id"], "park-fixture-0001");
            assert_eq!(imported["items"][0]["legacyReview"], true);
            assert_eq!(imported["items"][1]["legacyReview"], true);
            assert_eq!(call("previewLegacySites", source)["count"], 0);
            let stored: Value =
                serde_json::from_slice(&std::fs::read(destination).unwrap()).unwrap();
            assert_eq!(stored[0]["mark"], "站点备份");
            assert_eq!(stored[0]["cronJobs"], backup.rows[0]["cronJobs"]);
            assert_eq!(std::fs::read(path).unwrap(), before);
        }
    }
}
