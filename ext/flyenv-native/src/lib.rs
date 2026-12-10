mod highlight;
use flyenv_application::AppContext;
use nsh_core::prelude::*;
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

/// NSH transport and event subscription for the registered application context.
#[module]
pub struct FlyEnv;

fn context() -> Result<Arc<AppContext>, String> {
    static CONTEXT: Mutex<Option<Arc<AppContext>>> = Mutex::new(None);
    let mut context = CONTEXT.lock().map_err(|e| failure("backend", e))?;
    if let Some(active) = context.as_ref() {
        return Ok(active.clone());
    }
    let root = flyenv_application::data_dir().map_err(|e| failure("data_directory", e))?;
    let active = Arc::new(AppContext::open(root).map_err(|e| failure(e.code, e.message))?);
    *context = Some(active.clone());
    Ok(active)
}

fn failure(code: &str, message: impl std::fmt::Display) -> String {
    json!({"code": code, "message":message.to_string()}).to_string()
}

fn subscribe(route: String, listener: Callback<String>, cx: CallCx<'_>) -> Stop {
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let observing = active.clone();
    cx.start(async move {
        let mut previous = None;
        while observing.get() {
            let snapshot = FlyEnv::request(route.clone(), "{}".into())
                .await
                .unwrap_or_else(|e| json!({"state":"error","error":e}).to_string());
            if observing.get() && previous.as_ref() != Some(&snapshot) {
                listener.post(snapshot.clone());
                previous = Some(snapshot);
            }
            timer(Duration::from_millis(250)).await;
        }
    });
    Stop::new(move || active.set(false))
}

#[module]
impl FlyEnv {
    /// Subscribe to the download owned by one registered module.
    pub fn watch_transfer(
        module_id: String,
        #[args(snapshot)] listener: Callback<String>,
        cx: CallCx<'_>,
    ) -> Stop {
        subscribe(format!("{module_id}.downloadStatus"), listener, cx)
    }

    /// Compatibility with the first PoC's single implicit provider.
    pub fn watch_download(#[args(snapshot)] listener: Callback<String>, cx: CallCx<'_>) -> Stop {
        subscribe(flyenv_application::legacy_transfer_route(), listener, cx)
    }

    /// Select a registered module's existing log in the platform file manager.
    pub async fn reveal_log(module_id: String, kind: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .log_file_for_reveal(&module_id, &kind)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(path).await.map_err(|e| failure("reveal", e))
    }

    /// Execute one application request off the UI thread and return its serialized result.
    pub async fn request(route: String, body: String) -> Result<String, String> {
        blocking(move || {
            context()?
                .request(&route, &body)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }
}

#[native_module("flyenv-native")]
fn native(registry: &mut Registry) {
    registry.setup(highlight::register).module::<FlyEnv>();
}
