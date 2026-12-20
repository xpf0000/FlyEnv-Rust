//! Tools owns the private draft snapshot. Only explicit saves change the global binding.
#[cfg(target_os = "macos")]
mod output;
use flyenv_core::files;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
    time::SystemTime,
};

#[derive(Default, Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    key: Vec<String>,
    dir: String,
    name: String,
    #[serde(default)]
    trial_start_time: u64,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    action: String,
    key: Vec<String>,
    dir: String,
    name: String,
    chinese: bool,
}
#[derive(Serialize)]
pub(super) struct State {
    #[serde(flatten)]
    settings: Settings,
    locked: bool,
    active: bool,
}
pub(super) struct Capture {
    root: PathBuf,
    serial: Mutex<()>,
    active: Box<dyn Fn() -> Result<bool> + Send + Sync>,
}

static SHORTCUT: Mutex<Option<(Weak<Capture>, bool)>> = Mutex::new(None);
fn problem(msg: impl ToString) -> Error {
    Error::new("capturer", msg)
}
fn expired(start: u64, now: u64, active: bool) -> bool {
    !active && start != 0 && now.saturating_sub(start) > 259200
}
impl Capture {
    pub(super) fn new(
        root: &Path,
        active: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            root: root.into(),
            serial: Mutex::new(()),
            active: Box::new(active),
        })
    }
    fn read(&self) -> Result<(Settings, String)> {
        let path = self.root.join("capturer.json");
        if !path.is_symlink() && !path.try_exists()? {
            return Ok((
                Settings {
                    name: "flyenv-capturer-{timestamp}".into(),
                    ..Settings::default()
                },
                String::new(),
            ));
        }
        let checked = files::checked_private_file(&path, &self.root)?;
        let doc = files::read_config(&checked, &self.root)?;
        Ok((
            serde_json::from_str(&doc.text).map_err(problem)?,
            doc.revision,
        ))
    }
    fn persist(&self, settings: &Settings, revision: &str) -> Result<()> {
        let path = self.root.join("capturer.json");
        let text = serde_json::to_string(settings).map_err(problem)?;
        if revision.is_empty() {
            let mut file = tempfile::NamedTempFile::new_in(&self.root)?;
            file.write_all(text.as_bytes())?;
            file.as_file().sync_all()?;
            file.persist_noclobber(path).map_err(|e| e.error)?;
        } else {
            files::save_private_config(&path, &self.root, &text, revision)?;
        }
        Ok(())
    }
    fn bind(self: &Arc<Self>, key: &[String], zh: bool) -> Result<()> {
        if key.is_empty() && lock(&SHORTCUT)?.is_none() {
            return Ok(());
        }
        native(json!({"action":"bind","key":key,"zh":zh}))?;
        *lock(&SHORTCUT)? = (!key.is_empty()).then(|| (Arc::downgrade(self), zh));
        Ok(())
    }
    pub(super) fn request(self: &Arc<Self>, input: Input) -> Result<State> {
        let action = input.action.as_str();
        let zh = input.chinese;
        if matches!(action, "record" | "stop" | "choose") {
            let reply = native(json!({"action":action,"zh":zh}))?;
            let settings = Settings {
                dir: reply["dir"].as_str().unwrap_or_default().into(),
                key: serde_json::from_value(reply["key"].clone()).map_err(problem)?,
                ..Settings::default()
            };
            return Ok(State {
                settings,
                locked: false,
                active: false,
            });
        }
        let _serial = lock(&self.serial)?;
        let (mut settings, rev) = self.read()?;
        let active = (self.active)()?;
        let now = || {
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs_f64().round() as u64)
                .map_err(problem)
        };
        let locked = expired(settings.trial_start_time, now()?, active);
        match action {
            "read" => {}
            "load" | "save" => {
                let previous = settings.clone();
                if action == "save" {
                    if input.name.contains(['/', '\\', '\0'])
                        || input.dir.contains('\0')
                        || (!input.dir.is_empty() && !Path::new(&input.dir).is_absolute())
                    {
                        return Err(problem(if zh {
                            "请使用绝对目录和不含路径分隔符的文件名"
                        } else {
                            "Use an absolute directory and a filename without path separators"
                        }));
                    }
                    settings.key = input.key;
                    settings.dir = input.dir;
                    settings.name = input.name;
                }
                let keys = |s: &Settings| if locked { Vec::new() } else { s.key.clone() };
                self.bind(&keys(&settings), zh)?;
                if action == "save"
                    && let Err(error) = self.persist(&settings, &rev)
                {
                    self.bind(&keys(&previous), zh)?;
                    return Err(error);
                }
            }
            "capture" | "hide" | "hotkey" => {
                if locked {
                    self.bind(&[], zh)?;
                    if action == "hotkey" {
                        native(json!({"action":"expired","zh":zh}))?;
                    }
                } else if action != "hotkey" || !settings.key.is_empty() {
                    if !active && settings.trial_start_time == 0 {
                        let answer = native(json!({"action":"trial","zh":zh}))?;
                        if answer["accept"] != true {
                            return Ok(State {
                                settings,
                                locked,
                                active,
                            });
                        }
                        settings.trial_start_time = now()?;
                        self.persist(&settings, &rev)?;
                    }
                    native(
                        json!({"action":"start","hide":action=="hide","zh":zh,"dir":settings.dir,"name":settings.name}),
                    )?;
                }
            }
            _ => return Err(problem("Unknown capture action")),
        }
        Ok(State {
            settings,
            locked,
            active,
        })
    }
}

#[cfg(target_os = "macos")]
fn native(value: Value) -> Result<Value> {
    use std::ffi::{CStr, CString, c_char};
    unsafe extern "C" {
        fn FlyCapture(input: *const c_char) -> *mut c_char;
        fn FlyRelease(output: *mut c_char);
    }
    let input = CString::new(value.to_string()).map_err(problem)?;
    // SAFETY: the call is synchronous. Host returns one owned strdup or null.
    let reply = unsafe {
        let ptr = FlyCapture(input.as_ptr());
        if ptr.is_null() {
            return Err(problem("Capture host unavailable"));
        }
        let data = serde_json::from_slice::<Value>(CStr::from_ptr(ptr).to_bytes());
        FlyRelease(ptr);
        data.map_err(problem)?
    };
    if let Some(message) = reply["error"].as_str() {
        return Err(problem(message));
    }
    Ok(reply)
}
#[cfg(not(target_os = "macos"))]
fn native(_: Value) -> Result<Value> {
    Err(problem("macOS required"))
}

#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
extern "C" fn FlyCaptureShortcut() {
    let Some((weak, chinese)) = SHORTCUT.lock().ok().and_then(|s| s.clone()) else {
        return;
    };
    if let Some(owner) = weak.upgrade() {
        std::thread::spawn(move || {
            if let Err(e) = owner.request(Input {
                action: "hotkey".into(),
                chinese,
                ..Input::default()
            }) && let Err(show) =
                native(json!({"action":"error","message":e.message,"zh":chinese}))
            {
                eprintln!("{show}");
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expiry_boundary() {
        assert!(!expired(0, 999999, false));
        assert!(!expired(1, 259201, false));
        assert!(expired(1, 259202, false));
        assert!(!expired(1, 259202, true));
    }
    #[test]
    fn roundtrip_and_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let cap = Capture::new(&tmp.path().canonicalize().unwrap(), || Ok(false));
        let save = |name: &str| {
            cap.request(Input {
                action: "save".into(),
                name: name.into(),
                ..Input::default()
            })
        };
        assert!(save("../bad").is_err());
        assert!(save("one").is_ok());
        let (old, rev) = cap.read().unwrap();
        assert!(save("two").is_ok());
        assert!(cap.persist(&old, &rev).is_err());
        assert_eq!(cap.read().unwrap().0.name, "two");
        let file = tmp.path().join("capturer.json");
        std::fs::write(&file, "invalid").unwrap();
        assert!(save("three").is_err());
        assert_eq!(std::fs::read_to_string(file).unwrap(), "invalid");
    }
    #[test]
    fn license_changes_are_observed_without_resetting_trial() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let tmp = tempfile::tempdir().unwrap();
        let enabled = Arc::new(AtomicBool::new(false));
        let read = enabled.clone();
        let cap = Capture::new(&tmp.path().canonicalize().unwrap(), move || {
            Ok(read.load(Ordering::Acquire))
        });
        let settings = Settings {
            trial_start_time: 1,
            ..Settings::default()
        };
        cap.persist(&settings, "").unwrap();
        for active in [false, true, false] {
            enabled.store(active, Ordering::Release);
            let state = cap
                .request(Input {
                    action: "read".into(),
                    ..Input::default()
                })
                .unwrap();
            assert_eq!(state.active, active);
            assert_eq!(state.locked, !active);
            assert_eq!(state.settings, settings);
        }
        let locked = cap
            .request(Input {
                action: "capture".into(),
                ..Input::default()
            })
            .unwrap();
        assert!(locked.locked);
        assert_eq!(cap.read().unwrap().0, settings);
    }
}
