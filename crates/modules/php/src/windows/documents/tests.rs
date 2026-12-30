//! Exercise real module operation callbacks against a CGI double. No PHP
//! extension, real installation, external profile or Windows task is used.
use super::*;
use flyenv_platform::version_cache::VersionCache;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};

struct Fixture {
    dir: PathBuf,
    cgi: PathBuf,
    module: PhpModule,
    _tmp: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let dir = root.join("app/php/8.4");
        fs::create_dir_all(&dir).unwrap();
        let cgi = dir.join("php-cgi.exe");
        fs::write(
            &cgi,
            "#!/bin/sh\ntest \"$*\" = '-n -v' && echo 'PHP 8.4.1 (cgi-fcgi)'\n",
        )
        .unwrap();
        fs::set_permissions(&cgi, fs::Permissions::from_mode(0o755)).unwrap();
        let projects = Projects::<Php>::new(
            &root,
            Arc::new(VersionCache::new(root.join("cache"))),
            Arc::new(|| Ok(true)),
        )
        .unwrap();
        let module = PhpModule::new(
            projects,
            Some(Arc::new(|_, _, _, _, _| panic!("unexpected elevation"))),
        );
        let rows = module.installations().unwrap().scan(&[]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].bin, cgi);
        Self {
            _tmp: tmp,
            dir,
            cgi,
            module,
        }
    }
    fn call(&self, op: &str, args: Value) -> Result<Value> {
        let operations = self.module.operations();
        let method = operations.iter().find(|m| m.name == op).unwrap();
        Ok(serde_json::from_str(&method.invoke(&args.to_string())?).unwrap())
    }
    fn target(&self) -> Value {
        self.call("documentTarget", json!({"bin":self.cgi,"document":"ini"}))
            .unwrap()
    }
}

#[test]
fn windows_ini_initialization_identity_and_confirmed_save_are_bound_to_the_cgi() {
    let f = Fixture::new();
    let target = f.target();
    let kind = target["kind"].as_str().unwrap();
    assert!(
        f.call("documentTarget", json!({"bin":f.cgi,"document":"fpm"}))
            .is_err()
    );
    assert!(
        f.call(
            "documentTarget",
            json!({"bin":f.dir.join("php.exe"),"document":"ini"})
        )
        .is_err()
    );
    let config = f.module.config().unwrap();
    assert!(config.read_target(kind).is_err());
    fs::write(f.dir.join("php.ini-production"), "production").unwrap();
    fs::write(
        f.dir.join("php.ini-development"),
        "[PHP]\r\n;development\r\n",
    )
    .unwrap();
    let opened = config.read_target(kind).unwrap();
    assert!(opened.text.contains("development"));
    assert_eq!(
        config.default_for_target(kind).unwrap().unwrap(),
        opened.text
    );
    let next = config
        .save("[PHP]\nmemory_limit=8M", &opened.revision)
        .unwrap();
    assert_eq!(fs::read_to_string(&next.path).unwrap(), next.text);
    assert!(config.save("stale", &opened.revision).is_err());
    let other = f.dir.join("new.ini");
    fs::write(&other, &next.text).unwrap();
    fs::rename(other, &next.path).unwrap();
    assert!(config.save("replaced", &next.revision).is_err());
    fs::write(&f.cgi, "changed executable").unwrap();
    assert!(config.read_target(kind).is_err());
}

#[test]
fn restored_ini_edit_preserves_utf16_endianness_and_line_endings() {
    for le in [true, false] {
        let f = Fixture::new();
        let encode = |s: &str| {
            std::iter::once(0xfeffu16)
                .chain(s.encode_utf16())
                .flat_map(|v| if le { v.to_le_bytes() } else { v.to_be_bytes() })
                .collect::<Vec<_>>()
        };
        let path = f.dir.join("php.ini");
        fs::write(&path, encode("[PHP]\r\n;注释\r\n")).unwrap();
        let config = f
            .module
            .read_target(f.target()["kind"].as_str().unwrap())
            .unwrap();
        f.module.files.lock().unwrap().edits.clear();
        let result = f
            .module
            .save("[PHP]\n;多个汉字\n", &config.revision)
            .unwrap();
        assert_eq!(result.text, "[PHP]\r\n;多个汉字\r\n");
        assert_eq!(fs::read(&path).unwrap(), encode(&result.text));
    }
}

#[test]
fn windows_disabled_functions_preserve_ini_encoding_and_recheck_the_previous_set() {
    let f = Fixture::new();
    let path = f.dir.join("php.ini");
    fs::write(&path,b"\xef\xbb\xbf[PHP]\r\ndisable_functions = exec ; keep\r\n[other]\r\ndisable_functions = passthru\r\n").unwrap();
    let first = f.call("disabledFunctions", json!({"bin":f.cgi})).unwrap();
    assert_eq!(first["selected"], json!(["exec"]));
    assert_eq!(first["candidates"].as_array().unwrap().len(), 169);
    let edit = json!({"bin":f.cgi,"previous":["exec"],"selected":["mail","exec"]});
    assert_eq!(f.call("saveDisabledFunctions", edit.clone()).unwrap(), true);
    assert_eq!(
        f.call("saveDisabledFunctions", edit).unwrap_err().code,
        "conflict"
    );
    assert!(
        f.call(
            "saveDisabledFunctions",
            json!({"bin":f.cgi,"previous":["mail","exec"],"selected":["a\nx=1"]})
        )
        .is_err()
    );
    assert_eq!(fs::read(&path).unwrap(),b"\xef\xbb\xbf[PHP]\r\ndisable_functions = mail,exec ; keep\r\n[other]\r\ndisable_functions = passthru\r\n");
    assert!(!f.dir.join("php.ini.default").exists());
    assert!(
        f.module
            .default_for_target(f.target()["kind"].as_str().unwrap())
            .unwrap()
            .is_none()
    );
    let candidates = json!({"previous":first["candidates"],"candidates":["exec","mail"]});
    assert_eq!(
        f.call("saveFunctionCandidates", candidates.clone())
            .unwrap(),
        true
    );
    assert_eq!(
        f.call("saveFunctionCandidates", candidates)
            .unwrap_err()
            .code,
        "conflict"
    );
}

#[test]
fn windows_error_log_keeps_the_private_directory_and_confirmed_identity_boundary() {
    let f = Fixture::new();
    let target = f.target();
    let kind = target["errorLogKind"].as_str().unwrap();
    let ini = f.dir.join("php.ini");
    fs::write(&ini, "[PHP]\n;error_log=ignored").unwrap();
    assert!(!f.module.read_log(kind, None).unwrap().exists);
    fs::write(&ini, "[PHP]\nerror_log=../arbitrary.log").unwrap();
    assert_eq!(
        f.module.read_log(kind, None).unwrap_err().code,
        "outsideRoot"
    );
    let logs = f.dir.join("var/log");
    fs::create_dir_all(&logs).unwrap();
    fs::write(&ini, "[PHP]\nerror_log=log/php.log").unwrap();
    let path = logs.join("php.log");
    fs::write(&path, "first").unwrap();
    let log = f.module.read_log(kind, None).unwrap();
    assert_eq!(log.text, "first");
    assert!(f.module.clear(kind).is_err());
    fs::rename(&path, logs.join("old.log")).unwrap();
    fs::write(&path, "second").unwrap();
    assert!(
        f.module
            .clear_confirmed(kind, &log.cursor.unwrap().id)
            .is_err()
    );
    let again = f.module.read_log(kind, None).unwrap();
    assert_eq!(again.text, "second");
    f.module
        .clear_confirmed(kind, &again.cursor.unwrap().id)
        .unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "");
}

#[test]
fn windows_only_real_denials_in_the_managed_tree_can_reach_file_authorization() {
    let mut f = Fixture::new();
    let ini = f.dir.join("php.ini");
    fs::write(&ini, "a").unwrap();
    fs::hard_link(&ini, f.dir.join("copy")).unwrap();
    let row = f.module.bin(&f.cgi).unwrap();
    assert!(
        f.module
            .read_checked(&ini, FileRole::Ini, Some((&row, Next::Final)))
            .is_err()
    );
    assert!(
        f.module
            .fallback(&row, &ini, FileRole::Ini, None, conflict(), Next::Final)
            .is_err()
    );
    assert!(
        f.module
            .fallback(
                &row,
                Path::new("/custom/php.ini"),
                FileRole::Ini,
                None,
                Error::new("permission", "denied"),
                Next::Final
            )
            .is_err()
    );
    let expected = ini.clone();
    f.module.access = Some(Arc::new(move |path, cgi, role, write, _| {
        assert_eq!(cgi, path.with_file_name("php-cgi.exe"));
        assert_eq!(path, expected);
        assert_eq!(role, FileRole::Ini);
        assert!(write.is_none());
        Err(Error::new("windowsFileChoice", "not yet dispatched"))
    }));
    let result = f.module.fallback(
        &row,
        &ini,
        FileRole::Ini,
        None,
        Error::new("permission", "denied"),
        Next::Final,
    );
    assert_eq!(result.err().unwrap().code, "windowsFileChoice");
}

#[test]
fn a_denied_ini_save_checks_the_existing_snapshot_without_a_second_admin_read() {
    let mut f = Fixture::new();
    let path = f.dir.join("php.ini");
    let data = b"\xef\xbb\xbf[PHP]\r\nmemory_limit=20M\r\n".to_vec();
    fs::write(&path, &data).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let trace = calls.clone();
    let current = Arc::new(Mutex::new(data));
    let disk = current.clone();
    let expected = path.clone();
    let id = files::windows::selected_id(&path).unwrap();
    f.module.access = Some(Arc::new(move |file, cgi, role, write, _| {
        assert_eq!(cgi, file.with_file_name("php-cgi.exe"));
        assert_eq!(file, expected);
        assert_eq!(role, FileRole::Ini);
        let mut bytes = disk.lock().unwrap();
        if let Some(edit) = write {
            trace.lock().unwrap().push("write");
            assert_eq!(edit.id, id);
            if edit.digest != files::config_revision(&bytes) {
                return Err(conflict());
            }
            *bytes = edit.bytes.to_vec();
        } else {
            trace.lock().unwrap().push("read");
        }
        Ok(Readback {
            id: id.to_owned(),
            bytes: bytes.clone(),
        })
    }));
    let kind = f.target()["kind"].as_str().unwrap().to_owned();
    let target = json!({"bin":f.cgi});
    let list = f.call("disabledFunctions", target).unwrap();
    assert_eq!(list["iniAvailable"], false);
    assert_eq!(list["candidates"].as_array().unwrap().len(), 169);
    assert_eq!(list["selected"], json!([]));
    assert!(calls.lock().unwrap().is_empty());
    let original = f.module.read_target(&kind).unwrap();
    let next = f
        .module
        .save("[PHP]\nmemory_limit=21M\n", &original.revision)
        .unwrap();
    assert_eq!(next.text, "[PHP]\r\nmemory_limit=21M\r\n");
    assert_eq!(
        *current.lock().unwrap(),
        b"\xef\xbb\xbf[PHP]\r\nmemory_limit=21M\r\n"
    );
    assert_eq!(*calls.lock().unwrap(), ["read", "write"]);
    let saved = f
        .module
        .save("[PHP]\nmemory_limit=22M\n", &next.revision)
        .unwrap();
    *current.lock().unwrap() = b"changed".to_vec();
    assert_eq!(
        f.module.save("stale", &saved.revision).unwrap_err().code,
        "conflict"
    );
    assert_eq!(*calls.lock().unwrap(), ["read", "write", "write", "write"]);
    let edit = json!({"bin":f.cgi,"previous":[],"selected":["mail"]});
    *current.lock().unwrap() = b"[PHP]\r\n".to_vec();
    assert_eq!(f.call("saveDisabledFunctions", edit).unwrap(), true);
    assert_eq!(calls.lock().unwrap()[4..], ["read", "write"]);
}

#[test]
fn windows_document_observation_never_requests_protected_contents() {
    let f = Fixture::new();
    let target = f.target();
    let query = |name: &str| json!({"kind":target[name]});
    let state = |name: &str| f.call("documentState", query(name)).unwrap();
    let args = json!({"bin":f.cgi});
    let initial = f.call("disabledFunctions", args.clone()).unwrap();
    assert_eq!(initial["iniAvailable"], false);
    assert_eq!(initial["candidates"].as_array().unwrap().len(), 169);
    let edit = json!({"previous":initial["candidates"], "candidates":["mail"]});
    f.call("saveFunctionCandidates", edit).unwrap();
    assert!(!f.dir.join("php.ini").exists());
    assert_eq!(state("kind")["exists"], false);
    let ini = f.dir.join("php.ini");
    let defaults = f.dir.join("php.ini.default");
    fs::write(
        &ini,
        "[PHP]\r\nerror_log=log/php.log\r\ndisable_functions = exec,mail,exec\r\n",
    )
    .unwrap();
    let list = f.call("disabledFunctions", args).unwrap();
    assert_eq!(list["iniAvailable"], true);
    assert_eq!(list["selected"], json!(["exec", "mail", "exec"]));
    assert_eq!(list["candidates"], json!(["mail"]));
    fs::write(&defaults, "[PHP]\n").unwrap();
    fs::set_permissions(&defaults, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(state("kind")["exists"], true);
    assert_eq!(state("errorLogKind")["exists"], false);
    let logs = f.dir.join("var/log");
    fs::create_dir_all(&logs).unwrap();
    let log = logs.join("php.log");
    fs::write(&log, "a").unwrap();
    fs::set_permissions(&log, fs::Permissions::from_mode(0o200)).unwrap();
    let first = state("errorLogKind");
    assert_eq!(first["exists"], true);
    assert_eq!(first, state("errorLogKind"));
    fs::write(&log, "aa").unwrap();
    let second = state("errorLogKind");
    assert_ne!(first, second);
    let modified = fs::metadata(&log).unwrap().modified().unwrap();
    fs::rename(&log, logs.join("rotated.log")).unwrap();
    fs::write(&log, "bb").unwrap();
    fs::File::options()
        .write(true)
        .open(&log)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    fs::set_permissions(&log, fs::Permissions::from_mode(0o200)).unwrap();
    assert_eq!(fs::metadata(&log).unwrap().modified().unwrap(), modified);
    assert_ne!(state("errorLogKind"), second);
    assert!(
        f.call("documentState", json!({"kind":"C:/Windows/a.ini"}))
            .is_err()
    );
    assert!(
        f.call("documentState", json!({"kind":target["kind"],"path":ini}))
            .is_err()
    );
    if let Some(output) = std::env::var_os("FLYENV_PHP_DOCUMENT_WIRE_SAMPLES") {
        fs::write(
            output,
            json!({"documentState":{"args":query("errorLogKind"),"result":second}}).to_string(),
        )
        .unwrap();
    }
}

#[test]
fn drawer_observation_reveal_and_failed_saves_do_not_generate_an_ini_or_follow_a_new_path() {
    let f = Fixture::new();
    let ini = f.dir.join("php.ini");
    let default = f.dir.join("php.ini.default");
    let logs = f.dir.join("var/log");
    fs::create_dir_all(&logs).unwrap();
    let first = logs.join("a.log");
    let other = logs.join("b.log");
    fs::write(&first, "one").unwrap();
    fs::write(&other, "two").unwrap();
    fs::write(f.dir.join("php.ini-development"), "template").unwrap();
    fs::write(&default, "leave me").unwrap();
    fs::write(&ini, "[PHP]\nerror_log=log/a.log").unwrap();
    let args = json!({"bin":f.cgi,"document":"ini","errorLog":true});
    let target = f.call("documentTarget", args.clone()).unwrap();
    let config = target["kind"].as_str().unwrap();
    let log = target["errorLogKind"].as_str().unwrap();
    let before = f.call("documentState", json!({"kind":log})).unwrap();
    fs::write(&ini, "[PHP]\nerror_log=log/b.log").unwrap();
    assert_eq!(f.module.read_log(log, None).unwrap().text, "one");
    for path in [&first, &ini] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
    }
    assert_eq!(f.module.config_path_for_reveal(config).unwrap(), ini);
    assert_eq!(f.module.log_path_for_reveal(log).unwrap(), first);
    assert_eq!(
        before,
        f.call("documentState", json!({"kind":log})).unwrap()
    );
    fs::remove_file(&ini).unwrap();
    assert!(f.module.config_path_for_reveal(config).is_err());
    let edit = json!({"bin":f.cgi,"previous":[],"selected":["mail"]});
    assert!(f.call("saveDisabledFunctions", edit).is_err());
    assert_eq!(
        before,
        f.call("documentState", json!({"kind":log})).unwrap()
    );
    assert_eq!(f.module.log_path_for_reveal(log).unwrap(), first);
    assert!(!ini.exists());
    assert_eq!(fs::read_to_string(&default).unwrap(), "leave me");
    fs::write(&ini, "[PHP]\nerror_log=log/b.log").unwrap();
    let next = f.call("documentTarget", args).unwrap();
    assert_ne!(next["errorLogKind"], log);
    assert!(f.module.read_log(log, None).is_err());
    assert!(f.module.log_path_for_reveal(log).is_err());
    assert_eq!(
        f.module
            .read_log(next["errorLogKind"].as_str().unwrap(), None)
            .unwrap()
            .text,
        "two"
    );
}

#[test]
fn the_second_ordinary_attempt_only_follows_a_scoped_permission_denial() {
    let f = Fixture::new();
    for (path, err, times) in [
        (f.dir.join("php.ini"), "permission", 2),
        (f.dir.join("php.ini"), "conflict", 1),
        (PathBuf::from("/custom/php.ini"), "permission", 1),
    ] {
        let mut attempts = 0;
        let value = f.module.ordinary(&path, || {
            attempts += 1;
            if attempts == 1 {
                Err(Error::new(err, "denied"))
            } else {
                Ok(true)
            }
        });
        assert_eq!(attempts, times);
        assert_eq!(value.is_ok(), times == 2);
    }
}

#[test]
fn a_shared_php_ini_authorizes_only_the_cgi_selected_by_the_user() {
    let mut f = Fixture::new();
    let bins = ["x64", "x86"].map(|name| f.dir.join("bin").join(name));
    for dir in &bins {
        fs::create_dir_all(dir).unwrap();
        fs::copy(&f.cgi, dir.join("php-cgi.exe")).unwrap();
    }
    let rows = f.module.installations().unwrap().scan(&bins).unwrap();
    assert_eq!(rows.iter().filter(|r| r.install_dir == f.dir).count(), 3);
    let ini = f.dir.join("php.ini");
    fs::write(&ini, "[PHP]\n").unwrap();
    fs::set_permissions(&ini, fs::Permissions::from_mode(0o000)).unwrap();
    for dir in &bins {
        f.cgi = dir.join("php-cgi.exe");
        let clicked = f.cgi.clone();
        f.module.access = Some(Arc::new(move |_, cgi, role, write, _| {
            assert_eq!(cgi, clicked);
            assert_eq!(role, FileRole::Ini);
            assert!(write.is_none());
            Ok(Readback {
                id: "unique".into(),
                bytes: b"[PHP]\n".to_vec(),
            })
        }));
        let target = f.target();
        let read = f
            .module
            .read_target(target["kind"].as_str().unwrap())
            .unwrap();
        assert_eq!(read.text, "[PHP]\n");
    }
}

#[test]
fn choosing_a_method_does_not_redo_the_ordinary_read_or_write_when_access_changes() {
    for saving in [false, true] {
        let mut f = Fixture::new();
        let path = f.dir.join("php.ini");
        let original = "[PHP]\nmemory_limit=20M\n";
        let replacement = "[PHP]\nmemory_limit=70M\n";
        fs::write(&path, original).unwrap();
        let kind = f.target()["kind"].as_str().unwrap().to_owned();
        let opened = f.module.read_target(&kind).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let pending = Arc::new(Mutex::new(None::<Resume>));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let trace = calls.clone();
        let action = pending.clone();
        let expected = path.clone();
        f.module.access = Some(Arc::new(move |file, _, role, write, suspend| {
            assert_eq!(file, expected);
            assert_eq!(role, FileRole::Ini);
            assert_eq!(write.is_some(), saving);
            if let Some(request) = suspend() {
                trace.lock().unwrap().push("choice");
                *action.lock().unwrap() = Some(request);
                return Err(Error::new("windowsFileChoice", "pending"));
            }
            trace.lock().unwrap().push("dispatch");
            if let Some(next) = write {
                assert_eq!(next.digest, files::config_revision(original.as_bytes()));
                assert_eq!(next.bytes, replacement.as_bytes());
            }
            Ok(Readback {
                id: "00112233445566778899aabb".to_owned(),
                bytes: replacement.as_bytes().to_vec(),
            })
        }));
        let denied = if saving {
            f.module.save(replacement, &opened.revision)
        } else {
            f.module.read_target(&kind)
        };
        assert_eq!(denied.err().unwrap().code, "windowsFileChoice");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let resume = pending.lock().unwrap().take().unwrap();
        let result: Value = serde_json::from_str(&resume().unwrap()).unwrap();
        assert_eq!(result["text"], replacement);
        assert_eq!(*calls.lock().unwrap(), ["choice", "dispatch"]);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        // The returned editor revision must be the newly recorded revision.
        assert_eq!(
            lock(&f.module.files).unwrap().edits[&kind].revision(&kind),
            result["revision"]
        );
    }
}

#[test]
fn closing_the_module_before_choosing_a_method_releases_the_project_and_invalidates_the_request() {
    let f = Fixture::new();
    let owner = Arc::downgrade(&f.module.projects);
    let files = Arc::downgrade(&f.module.files);
    let row = f.module.bin(&f.cgi).unwrap();
    let target = f.target();
    let ticket = f
        .module
        .pause(
            &row,
            &f.dir.join("php.ini"),
            FileRole::Ini,
            None,
            Next::Editor(target["kind"].as_str().unwrap()),
        )
        .unwrap();
    drop(f);
    assert!(owner.upgrade().is_none());
    assert!(files.upgrade().is_none());
    assert_eq!(ticket().unwrap_err().code, "expired");
}

mod pending;
