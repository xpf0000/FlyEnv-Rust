//! Complete each result shape through the same FnOnce used by the picker.
use super::*;

struct Dispatch {
    waiting: Arc<Mutex<Option<Resume>>>,
    calls: Arc<Mutex<Vec<&'static str>>>,
    body: Arc<Mutex<Vec<u8>>>,
}

impl Dispatch {
    fn pause(f: &mut Fixture, path: &Path, role: FileRole) -> Self {
        let selected = path.to_owned();
        let program = f.cgi.clone();
        let id = files::windows::selected_id(path).unwrap();
        let body = Arc::new(Mutex::new(fs::read(path).unwrap()));
        let disk = body.clone();
        let waiting = Arc::new(Mutex::new(None));
        let slot = waiting.clone();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let trace = calls.clone();
        f.module.access = Some(Arc::new(move |path, bin, actual, edit, suspend| {
            assert_eq!(selected, path);
            assert_eq!(program, bin);
            assert_eq!(role, actual);
            let mut events = trace.lock().unwrap();
            if events.is_empty() {
                events.push("pause");
                *slot.lock().unwrap() = Some(suspend().unwrap());
                return Err(Error::new("windowsFileChoice", "pending"));
            }
            let mut data = disk.lock().unwrap();
            if let Some(write) = edit {
                events.push("write");
                if write.id != id || write.digest != files::config_revision(&data) {
                    return Err(conflict());
                }
                *data = write.bytes.to_owned();
            } else {
                events.push("read");
            }
            Ok(Readback {
                id: id.clone(),
                bytes: data.clone(),
            })
        }));
        Self {
            waiting,
            calls,
            body,
        }
    }
    fn resolve(&self) -> Result<Value> {
        let pending = self.waiting.lock().unwrap().take().unwrap();
        Ok(serde_json::from_str(&pending()?).unwrap())
    }
}

#[test]
fn default_template_returns_text_and_never_changes_the_open_revision() {
    let mut f = Fixture::new();
    let kind = f.target()["kind"].as_str().unwrap().to_owned();
    fs::write(f.dir.join("php.ini"), "[PHP]\ncurrent=1").unwrap();
    let opened = f.module.read_target(&kind).unwrap();
    let path = f.dir.join("php.ini.default");
    fs::write(&path, b"\xef\xbb\xbf[PHP]\r\ndefault=1").unwrap();
    let dispatch = Dispatch::pause(&mut f, &path, FileRole::DefaultIni);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(
        f.module.default_for_target(&kind).unwrap_err().code,
        "windowsFileChoice"
    );
    assert_eq!(dispatch.resolve().unwrap(), "[PHP]\r\ndefault=1");
    assert_eq!(*dispatch.calls.lock().unwrap(), ["pause", "read"]);
    assert_eq!(
        lock(&f.module.files).unwrap().edits[&kind].revision(&kind),
        opened.revision
    );
}

#[test]
fn disabled_function_merge_resumes_at_the_failed_step_only() {
    for write_only in [false, true] {
        let mut f = Fixture::new();
        let ini = f.dir.join("php.ini");
        fs::write(
            &ini,
            "[PHP]\r\ndisable_functions = exec ; retained\r\nother=42\r\n",
        )
        .unwrap();
        let dispatch = Dispatch::pause(&mut f, &ini, FileRole::Ini);
        fs::set_permissions(
            &ini,
            fs::Permissions::from_mode(if write_only { 0o400 } else { 0o000 }),
        )
        .unwrap();
        let args = json!({"bin":f.cgi,"previous":["exec"],"selected":["mail","exec"]});
        assert_eq!(
            f.call("saveDisabledFunctions", args).unwrap_err().code,
            "windowsFileChoice"
        );
        assert_eq!(dispatch.resolve().unwrap(), true);
        assert_eq!(
            &*dispatch.body.lock().unwrap(),
            b"[PHP]\r\ndisable_functions = mail,exec ; retained\r\nother=42\r\n"
        );
        let events = dispatch.calls.lock().unwrap();
        if write_only {
            assert_eq!(*events, ["pause", "write"]);
        } else {
            assert_eq!(*events, ["pause", "read", "write"]);
        }
    }
}

#[test]
fn restore_rechecks_the_bytes_before_using_a_saved_draft() {
    for replaced in [false, true] {
        let mut f = Fixture::new();
        let path = f.dir.join("php.ini");
        fs::write(&path, "[PHP]\r\nvalue=41\r\n").unwrap();
        let kind = f.target()["kind"].as_str().unwrap().to_owned();
        let before = f.module.read_target(&kind).unwrap();
        lock(&f.module.files).unwrap().edits.clear();
        let dispatch = Dispatch::pause(&mut f, &path, FileRole::Ini);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(
            f.module
                .save("[PHP]\nvalue=42\n", &before.revision)
                .unwrap_err()
                .code,
            "windowsFileChoice"
        );
        if replaced {
            *dispatch.body.lock().unwrap() = b"[PHP]\nvalue=43\n".to_vec();
            assert_eq!(dispatch.resolve().unwrap_err().code, "conflict");
            assert_eq!(*dispatch.calls.lock().unwrap(), ["pause", "read"]);
        } else {
            let saved = dispatch.resolve().unwrap();
            assert_eq!(saved["text"], "[PHP]\r\nvalue=42\r\n");
            assert_ne!(saved["revision"], before.revision);
            assert_eq!(*dispatch.calls.lock().unwrap(), ["pause", "read", "write"]);
        }
    }
}

#[test]
fn deferred_log_read_and_clear_retain_the_same_drawer_and_physical_file() {
    for replaced in [false, true] {
        let mut f = Fixture::new();
        let ini = f.dir.join("php.ini");
        fs::write(&ini, "[PHP]\nerror_log=log/php.log").unwrap();
        fs::create_dir_all(f.dir.join("var/log")).unwrap();
        let path = f.dir.join("var/log/php.log");
        fs::write(&path, "first").unwrap();
        let target = f
            .call("documentTarget", json!({"bin":f.cgi,"errorLog":true}))
            .unwrap();
        let kind = target["errorLogKind"].as_str().unwrap();
        let dispatch = Dispatch::pause(&mut f, &path, FileRole::ErrorLog);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(
            f.module.read_log(kind, None).unwrap_err().code,
            "windowsFileChoice"
        );
        let chunk = dispatch.resolve().unwrap();
        assert_eq!(chunk["text"], "first");
        let id = chunk["cursor"]["id"].as_str().unwrap();
        dispatch.calls.lock().unwrap().clear();
        assert_eq!(
            f.module.clear_confirmed(kind, id).unwrap_err().code,
            "windowsFileChoice"
        );
        if replaced {
            fs::write(&ini, "[PHP]\nerror_log=log/other.log").unwrap();
            f.call("documentTarget", json!({"bin":f.cgi,"errorLog":true}))
                .unwrap();
            assert_eq!(dispatch.resolve().unwrap_err().code, "conflict");
            assert_eq!(*dispatch.calls.lock().unwrap(), ["pause"]);
            assert_eq!(&*dispatch.body.lock().unwrap(), b"first");
        } else {
            let cleared = dispatch.resolve().unwrap();
            assert_eq!(cleared["text"], "");
            assert_eq!(cleared["cursor"]["offset"], 0);
            assert_eq!(*dispatch.calls.lock().unwrap(), ["pause", "write"]);
        }
    }
}
