mod highlight;
mod settings;
mod terminal;

use flyenv_nginx::Backend;
use nsh_core::prelude::*;
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

/// FlyEnv desktop operations and live transfer notifications.
#[module]
pub struct FlyEnv;

#[module]
impl FlyEnv {
    /// Subscribe to changed transfer snapshots until the page closes or stops listening.
    pub fn watch_download(#[args(snapshot)] listener: Callback<String>, cx: CallCx<'_>) -> Stop {
        let active = std::rc::Rc::new(std::cell::Cell::new(true));
        let observing = active.clone();
        cx.start(async move {
            let mut previous = None;
            while observing.get() {
                let snapshot = Self::request("nginx.downloadStatus".into(), "{}".into())
                    .await
                    .unwrap_or_else(|err| json!({"state":"error","error":err}).to_string());
                if observing.get() && previous.as_ref() != Some(&snapshot) {
                    listener.post(snapshot.clone());
                    previous = Some(snapshot);
                }
                timer(Duration::from_millis(250)).await;
            }
        });
        Stop::new(move || active.set(false))
    }

    /// Runs a FlyEnv operation off the native UI thread and returns its JSON result.
    pub async fn request(route: String, body: String) -> Result<String, String> {
        blocking(move || dispatch(&route, &body))
            .await
            .map_err(|e| failure("worker", e))?
    }
}

fn failure(code: &str, message: impl std::fmt::Display) -> String {
    json!({"code": code, "message": message.to_string()}).to_string()
}

fn nginx(root: &Path) -> Result<Arc<Backend>, String> {
    static INSTANCE: Mutex<Option<Arc<Backend>>> = Mutex::new(None);
    let mut slot = INSTANCE.lock().map_err(|e| failure("backend", e))?;
    if let Some(backend) = slot.as_ref() {
        return Ok(backend.clone());
    }
    let backend = Arc::new(Backend::open(root.to_owned()).map_err(|e| failure(e.code, e.message))?);
    *slot = Some(backend.clone());
    Ok(backend)
}

fn dispatch(route: &str, body: &str) -> Result<String, String> {
    let args: Value = serde_json::from_str(body).map_err(|e| failure("json", e))?;
    let root = settings::data_dir().map_err(|e| failure("data_directory", e))?;
    let result = match route {
        "nginxPreferences.get" => {
            json!(settings::get_versions(&root).map_err(|e| failure("preferences", e))?)
        }
        "nginxPreferences.save" => {
            let p = serde_json::from_value(args).map_err(|e| failure("preferences", e))?;
            json!(settings::save_versions(&root, p).map_err(|e| failure("preferences", e))?)
        }
        "settings.get" => json!(settings::get(&root).map_err(|e| failure("settings", e))?),
        "settings.save" => {
            let settings = serde_json::from_value(args).map_err(|e| failure("settings", e))?;
            json!(settings::save(&root, settings).map_err(|e| failure("settings", e))?)
        }
        r if r.starts_with("terminal.") => {
            static TERMINAL: std::sync::LazyLock<terminal::TerminalBridge> =
                std::sync::LazyLock::new(terminal::TerminalBridge::default);
            TERMINAL.dispatch(r, args, flyenv_nginx::HOMEBREW_FORMULA)
        }
        .map_err(|e| failure("terminal", e))?,
        r if r.starts_with("nginx.") => nginx(&root)?
            .dispatch(&r["nginx.".len()..], args)
            .map_err(|e| failure(e.code, e.message))?,
        _ => return Err(failure("unknown_operation", route)),
    };
    Ok(result.to_string())
}

#[native_module("flyenv-native")]
fn native(registry: &mut Registry) {
    registry.setup(highlight::register).module::<FlyEnv>();
}
