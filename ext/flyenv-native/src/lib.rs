mod base64_file;
mod highlight;
mod http_serve_drop;
mod panels;
mod tomcat;
use flyenv_application::AppContext;
use nsh_core::prelude::*;
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(JsObject)]
pub struct PickedProjectFile {
    pub path: String,
    pub selection: String,
}

#[derive(Debug, Clone, Copy, PropEnum)]
pub enum DockVisibility {
    Hidden,
    Visible,
}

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

async fn export_qr(destination: std::path::PathBuf, response: String) -> Result<(), String> {
    use base64::{Engine, engine::general_purpose::STANDARD};

    let source: String = serde_json::from_str(&response).map_err(|e| failure("json", e))?;
    let encoded = source
        .strip_prefix("data:image/png;base64,")
        .ok_or_else(|| failure("qr", "Invalid QR image"))?;
    let bytes = STANDARD.decode(encoded).map_err(|e| failure("qr", e))?;
    let saved = destination.clone();
    blocking(move || {
        context()?
            .export_media_snapshot(&destination, &bytes)
            .map_err(|e| failure(e.code, e.message))
    })
    .await
    .map_err(|e| failure("worker", e))??;
    reveal_path(saved).await.map_err(|e| failure("reveal", e))
}

#[module]
impl FlyEnv {
    /// The standalone window can remain accessible from the tray while hidden.
    pub fn set_dock_visibility(visibility: DockVisibility) {
        #[cfg(target_os = "macos")]
        {
            use objc2::MainThreadMarker;
            use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
            let apply = move |mtm| {
                let app = NSApplication::sharedApplication(mtm);
                let policy = match visibility {
                    DockVisibility::Hidden => NSApplicationActivationPolicy::Accessory,
                    DockVisibility::Visible => NSApplicationActivationPolicy::Regular,
                };
                let _ = app.setActivationPolicy(policy);
            };
            if let Some(mtm) = MainThreadMarker::new() {
                apply(mtm);
            } else {
                dispatch2::DispatchQueue::main().exec_async(move || {
                    if let Some(mtm) = MainThreadMarker::new() {
                        apply(mtm);
                    }
                });
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = visibility;
    }

    /// Read the first dropped file or ask for a single file.
    pub async fn import_base64_file(path: Option<String>) -> Result<Option<String>, String> {
        let path = if let Some(path) = path {
            std::path::PathBuf::from(path)
        } else {
            let Some(path) = pick_paths(nsh_core::file_dialog::OpenDialog::files())
                .await?
                .and_then(|paths| paths.into_iter().next())
            else {
                return Ok(None);
            };
            path
        };
        blocking(move || {
            base64_file::encode(&path)
                .map(Some)
                .map_err(|e| failure("read", e))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Decode canonical payload only. The native panel owns overwrite confirmation.
    pub async fn export_base64_file(payload: String) -> Result<bool, String> {
        let dialog = nsh_core::file_dialog::SaveDialog::new().file_name("base64.bin");
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(false);
        };
        let saved = blocking(move || {
            let bytes = base64_file::decode(&payload).map_err(|e| failure("base64", e))?;
            context()?
                .export_media_snapshot(&path, &bytes)
                .map(|()| path)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(saved).await.map_err(|e| failure("reveal", e))?;
        Ok(true)
    }

    /// System time-zone offset in milliseconds at a Unix millisecond.
    pub fn local_time_offset(epoch: f64) -> Option<i32> {
        flyenv_application::local_time_offset(epoch)
    }

    /// Observe Http Serve state while its window is visible.
    #[cfg(target_os = "macos")]
    pub fn watch_http_serve(#[args(snapshot)] listener: Callback<String>, cx: CallCx<'_>) -> Stop {
        subscribe("httpserver.ext.list".into(), listener, cx)
    }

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

    /// The renderer supplies only the registered wrapper ID.
    #[cfg(any(windows, target_os = "macos"))]
    pub async fn reveal_alias(id: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .alias_for_reveal(&id)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(path).await.map_err(|e| failure("reveal", e))
    }

    /// Resolve the saved CLI through its verified wrapper, never a raw UI path.
    #[cfg(any(windows, target_os = "macos"))]
    pub async fn reveal_alias_interpreter(id: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .alias_interpreter_for_reveal(&id)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(path).await.map_err(|e| failure("reveal", e))
    }

    /// Initialize missing translation templates and open the profile language directory.
    pub async fn open_language_directory(locale: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .language_directory(&locale)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        open_path(path).await.map_err(|e| failure("open", e))
    }

    /// Only a row discovered by this module may resolve an installation directory.
    pub async fn open_installation(module_id: String, bin: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .installation_directory(&module_id, bin.as_ref())
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        open_path(path).await.map_err(|e| failure("open", e))
    }

    /// Open only a module-authorized storage directory of a verified installation.
    pub async fn open_service_data_directory(module_id: String, bin: String) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .service_data_directory(&module_id, bin.as_ref())
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        open_path(path).await.map_err(|e| failure("open", e))
    }

    /// Copy an active MinIO Console credential without returning it to the UI.
    pub async fn copy_minio_console_credential(
        generation: String,
        secret: bool,
    ) -> Result<(), String> {
        let generation = generation
            .parse::<u64>()
            .map_err(|_| failure("argument", "Invalid MinIO service generation"))?;
        let credential = blocking(move || {
            context()?
                .minio_console_credential(generation, secret)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        match set_clipboard(credential).await {
            ClipboardWrite::Failed => Err(failure("clipboard", "Could not copy MinIO credentials")),
            ClipboardWrite::Written | ClipboardWrite::Requested => Ok(()),
        }
    }

    /// Bind the selected folder directly to the verified installation.
    pub async fn choose_service_data_directory(
        module_id: String,
        bin: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        let Some(folder) =
            panels::open(nsh_core::file_dialog::OpenDialog::folders(), show_hidden).await?
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .picked_service_data_directory(&module_id, bin.as_ref(), &folder)
                .map(|dir| Some(dir.to_string_lossy().into_owned()))
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Grant only the selected module permission to create a new project here.
    pub async fn choose_creation_directory(
        module_id: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        let Some(folder) =
            panels::open(nsh_core::file_dialog::OpenDialog::folders(), show_hidden).await?
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .picked_creation_directory(&module_id, &folder)
                .map(|dir| Some(dir.to_string_lossy().into_owned()))
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Return the directory explicitly picked for a project registration.
    pub async fn choose_project_directory(
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        Ok(
            panels::open(nsh_core::file_dialog::OpenDialog::folders(), show_hidden)
                .await?
                .map(|path| path.to_string_lossy().into_owned()),
        )
    }

    /// A launch setting needs a path, never a config or log editing grant.
    pub async fn choose_project_launch_file(
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        Ok(
            panels::open(nsh_core::file_dialog::OpenDialog::files(), show_hidden)
                .await?
                .map(|path| path.to_string_lossy().into_owned()),
        )
    }

    /// Save the fixed memory rules only to the destination selected in this dialog.
    #[cfg(target_os = "macos")]
    pub async fn export_memory_rules(zh: bool) -> Result<bool, String> {
        let dialog = nsh_core::file_dialog::SaveDialog::new()
            .file_name("flyenv-memory-rules".to_owned())
            .filter(nsh_core::file_dialog::FileFilter::new("Markdown", ["md"]));
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(false);
        };
        blocking(move || {
            context()?
                .export_memory_rules(&path, zh)
                .map_err(|e| failure("memory", e))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        Ok(true)
    }

    /// Return the chosen destination without creating or overwriting it.
    pub async fn choose_save_path(
        filename: String,
        preview_id: Option<String>,
    ) -> Result<Option<String>, String> {
        let name = std::path::Path::new(&filename)
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or_else(|| "Invalid filename".to_owned())?;
        let dialog = nsh_core::file_dialog::SaveDialog::new().file_name(name.to_owned());
        let chosen = pick_save_path(dialog).await?;
        #[cfg(windows)]
        if let (Some(path), Some(preview)) = (&chosen, preview_id.as_deref()) {
            context()?.remember_preview_destination(path, preview);
        }
        #[cfg(not(windows))]
        let _ = preview_id;
        Ok(chosen.map(|path| path.to_string_lossy().into_owned()))
    }

    /// Resume a single previously selected file, never a supplied path.
    pub async fn resume_selected_file(
        ticket: String,
        cancel: bool,
    ) -> Result<Option<String>, String> {
        #[cfg(windows)]
        return blocking(move || {
            context()?
                .resume_selected_file(&ticket, cancel)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?;
        #[cfg(not(windows))]
        {
            let _ = (ticket, cancel);
            Err(failure("unsupported_capability", "Windows selected file"))
        }
    }

    /// A file setting stores only the path. Selection grants no read or write access.
    pub async fn choose_config_path(
        current: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        let mut dialog = nsh_core::file_dialog::OpenDialog::files();
        let path = std::path::Path::new(&current);
        if path.is_absolute()
            && let Some(parent) = path.parent()
        {
            dialog = dialog.directory(parent);
        }
        Ok(panels::open(dialog, show_hidden)
            .await?
            .map(|path| path.to_string_lossy().into_owned()))
    }

    /// Select the root certificate in Finder without adding it to Keychain.
    pub async fn reveal_ssl_root(path: String) -> Result<(), String> {
        let path = std::path::PathBuf::from(path);
        if !path.is_absolute() || path.extension().and_then(|ext| ext.to_str()) != Some("crt") {
            return Err("Invalid certificate path".into());
        }
        reveal_path(path).await.map_err(|e| failure("reveal", e))
    }

    /// Return the chosen path only. Never load the key into JavaScript.
    pub async fn choose_certificate_path(
        current: String,
        kind: String,
    ) -> Result<Option<String>, String> {
        use nsh_core::file_dialog::{FileFilter, OpenDialog};
        let filter = match kind.as_str() {
            "rootCA" => FileFilter::new("ROOT CA Certificate", ["crt"]),
            "crt" => FileFilter::new("Certificate", ["crt", "pem", "cer", "cert"]),
            "key" => FileFilter::new("Private key", ["key", "pem"]),
            _ => return Err("Unknown certificate file kind".into()),
        };
        let mut dialog = OpenDialog::files().filter(filter);
        let path = std::path::Path::new(&current);
        if path.is_absolute()
            && let Some(parent) = path.parent()
        {
            dialog = dialog.directory(parent);
        }
        Ok(pick_paths(dialog)
            .await?
            .and_then(|paths| paths.into_iter().next())
            .map(|path| path.to_string_lossy().into_owned()))
    }

    /// A directory setting stores only the path picked in the folder dialog.
    pub async fn choose_config_directory(
        current: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        let mut dialog = nsh_core::file_dialog::OpenDialog::folders();
        let path = std::path::Path::new(&current);
        if path.is_absolute() {
            dialog = dialog.directory(path);
        }
        Ok(panels::open(dialog, show_hidden)
            .await?
            .map(|path| path.to_string_lossy().into_owned()))
    }

    /// A deployment can be either a WAR or a directory. Return only the
    /// selection, without granting the project editor access to its contents.
    pub async fn choose_config_entry(current: String) -> Result<Option<String>, String> {
        let mut dialog = nsh_core::file_dialog::OpenDialog::files_and_folders();
        let path = std::path::Path::new(&current);
        if path.is_absolute() {
            dialog = dialog.directory(path);
        }
        Ok(pick_paths(dialog)
            .await?
            .and_then(|paths| paths.into_iter().next())
            .map(|path| path.to_string_lossy().into_owned()))
    }

    /// Bind only the actual path returned by the operating system picker.
    pub async fn choose_project_file(
        module_id: String,
        project: String,
        kind: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<PickedProjectFile>, String> {
        let Some(file) =
            panels::open(nsh_core::file_dialog::OpenDialog::files(), show_hidden).await?
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .picked_project_file(&module_id, project.as_ref(), &kind, &file)
                .map(|(path, selection)| {
                    Some(PickedProjectFile {
                        path: path.to_string_lossy().into_owned(),
                        selection,
                    })
                })
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Ask the user to choose an existing directory for this module’s scan preferences.
    pub async fn choose_scan_directory(
        module_id: String,
        show_hidden: Option<bool>,
    ) -> Result<Option<String>, String> {
        let Some(path) =
            panels::open(nsh_core::file_dialog::OpenDialog::folders(), show_hidden).await?
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .selected_scan_directory(&module_id, &path)
                .map(|dir| Some(dir.to_string_lossy().into_owned()))
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Select the application-owned journal in the system file manager.
    pub async fn reveal_application_log() -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .application_log_for_reveal()
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(path).await.map_err(|e| failure("reveal", e))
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

    /// Select a managed document in its platform file manager.
    pub async fn reveal_config(module_id: String, target: Option<String>) -> Result<(), String> {
        let path = blocking(move || {
            context()?
                .config_file_for_reveal_target(&module_id, target.as_deref())
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(path).await.map_err(|e| failure("reveal", e))
    }

    /// Ask the user to select their old FlyEnv user.json and return the license status.
    pub async fn import_legacy_license() -> Result<Option<String>, String> {
        use nsh_core::file_dialog::{FileFilter, OpenDialog};
        let dialog = OpenDialog::files().filter(FileFilter::new("FlyEnv user.json", ["json"]));
        let Some(path) = pick_paths(dialog)
            .await?
            .and_then(|files| files.into_iter().next())
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .import_legacy_license(&path)
                .map(Some)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Import from a file explicitly chosen in the system picker.
    pub async fn import_config(show_hidden: Option<bool>) -> Result<Option<String>, String> {
        let Some(path) =
            panels::open(nsh_core::file_dialog::OpenDialog::files(), show_hidden).await?
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .import_config_snapshot(&path)
                .map(Some)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Choose source images or directories for the image compression tool.
    pub async fn choose_image_compress_paths(batch: bool) -> Result<Vec<String>, String> {
        use nsh_core::file_dialog::{FileFilter, OpenDialog};
        let filter = FileFilter::new(
            "Images",
            ["jpeg", "jpg", "png", "webp", "avif", "gif", "tiff", "heif"],
        );
        let dialog = if batch {
            OpenDialog::files_and_folders().multiple(true)
        } else {
            OpenDialog::files()
        };
        Ok(pick_paths(dialog.filter(filter))
            .await?
            .unwrap_or_default()
            .into_iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect())
    }

    /// Image watermarks can also use SVG artwork.
    pub async fn choose_image_watermark() -> Result<Option<String>, String> {
        use nsh_core::file_dialog::{FileFilter, OpenDialog};
        let filter = FileFilter::new(
            "Images",
            [
                "jpeg", "jpg", "png", "webp", "avif", "gif", "tiff", "heif", "svg",
            ],
        );
        Ok(pick_paths(OpenDialog::files().filter(filter))
            .await?
            .and_then(|paths| paths.into_iter().next())
            .map(|path| path.to_string_lossy().into_owned()))
    }

    /// Open a batch destination or reveal an exported image.
    pub async fn show_image_compress_output(path: String, directory: bool) -> Result<(), String> {
        let path = std::path::PathBuf::from(path);
        if !path.is_absolute() {
            return Err("Expected an absolute image path".to_owned());
        }
        if directory {
            open_path(path).await
        } else {
            reveal_path(path).await
        }
        .map_err(|error| failure("reveal", error))
    }

    /// Open structured text with the original JSON Converter's file filter.
    pub async fn import_json_converter() -> Result<Option<String>, String> {
        let dialog = nsh_core::file_dialog::OpenDialog::files().filter(
            nsh_core::file_dialog::FileFilter::new(
                "Parse File",
                [
                    "txt", "json", "js", "xml", "plist", "yml", "yaml", "php", "ts", "mjs", "ini",
                    "conf", "cnf",
                ],
            ),
        );
        let Some(path) = pick_paths(dialog)
            .await?
            .and_then(|paths| paths.into_iter().next())
        else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .import_config_snapshot(&path)
                .map(Some)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Save the JSON Converter's editable output and reveal the saved file.
    pub async fn export_json_converter(
        suggested_name: String,
        text: String,
    ) -> Result<bool, String> {
        let filename = suggested_name
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("json-converter.txt");
        let dialog = nsh_core::file_dialog::SaveDialog::new().file_name(filename);
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(false);
        };
        let saved = path.clone();
        blocking(move || {
            context()?
                .export_config_snapshot(&path, &text)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))??;
        reveal_path(saved).await.map_err(|e| failure("reveal", e))?;
        Ok(true)
    }

    /// Export the supplied draft snapshot to the user's chosen destination.
    pub async fn export_config(
        suggested_name: String,
        text: String,
        filter_extension: Option<String>,
        show_hidden: Option<bool>,
    ) -> Result<bool, String> {
        let dialog = panels::config_dialog(&suggested_name, filter_extension.as_deref());
        let Some(path) = panels::save(dialog, show_hidden).await? else {
            return Ok(false);
        };
        blocking(move || {
            context()?
                .export_config_snapshot(&path, &text)
                .map(|()| true)
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Register a directory returned by the system folder picker and start serving it.
    #[cfg(target_os = "macos")]
    pub async fn choose_http_serve_directory() -> Result<bool, String> {
        let Some(path) = pick_paths(nsh_core::file_dialog::OpenDialog::folders())
            .await?
            .and_then(|mut paths| paths.pop())
        else {
            return Ok(false);
        };
        blocking(move || http_serve_drop::add_directories(&[path]))
            .await
            .map_err(|e| failure("worker", e))??;
        Ok(true)
    }

    /// Reveal a directory currently registered by Http Serve.
    pub async fn open_http_serve_directory(path: String) -> Result<(), String> {
        let response = Self::request(
            "httpserver.ext.rootPath".into(),
            json!({"path":path}).to_string(),
        )
        .await?;
        let folder: std::path::PathBuf =
            serde_json::from_str(&response).map_err(|e| failure("json", e))?;
        open_path(folder).await.map_err(|e| failure("open", e))
    }

    /// Export the PNG for a current, module-authorized Http Serve link.
    pub async fn save_http_serve_qr(path: String, url: String) -> Result<(), String> {
        let parsed = url::Url::parse(&url).map_err(|e| failure("url", e))?;
        let name = match (parsed.host_str(), parsed.port()) {
            (Some(host), Some(port)) => format!("{host}-{port}"),
            _ => return Err(failure("url", "Missing Http Serve address")),
        };
        let dialog = nsh_core::file_dialog::SaveDialog::new()
            .file_name(name)
            .filter(nsh_core::file_dialog::FileFilter::new("PNG Image", ["png"]));
        let Some(destination) = pick_save_path(dialog).await? else {
            return Ok(());
        };
        let response = Self::request(
            "httpserver.ext.qr".into(),
            json!({"path": path, "url": url, "export": true}).to_string(),
        )
        .await?;
        export_qr(destination, response).await
    }

    /// Recreate only the frozen preview, never accept a path or image bytes from JS.
    pub async fn save_tool_qr(input: String) -> Result<(), String> {
        let dialog = nsh_core::file_dialog::SaveDialog::new().file_name("qr-code.png");
        let Some(destination) = pick_save_path(dialog).await? else {
            return Ok(());
        };
        let response = Self::request("tools.ext.generateQr".into(), input).await?;
        export_qr(destination, response).await
    }

    /// Execute one application request off the UI thread and return its serialized result.
    pub async fn request(route: String, body: String) -> Result<String, String> {
        blocking(move || {
            context()?.request(&route, &body).map_err(|error| {
                serde_json::to_string(&error).unwrap_or_else(|_| failure(error.code, error.message))
            })
        })
        .await
        .map_err(|e| failure("worker", e))?
    }
}

#[native_module("flyenv-native")]
fn native(registry: &mut Registry) {
    registry.setup(highlight::register).module::<FlyEnv>();
    registry.module::<tomcat::TomcatPanel>();
    // The shared bundle imports the component before it selects a page.
    registry.register::<http_serve_drop::HttpServeDrop>();
}
