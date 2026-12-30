use super::*;

/// Native destination selection for registered web and Tomcat sites.
#[module]
pub struct TomcatPanel;

#[module]
impl TomcatPanel {
    /// No paths or file contents are accepted from the script. AppKit appends .json.
    #[cfg(any(target_os = "macos", windows))]
    pub async fn export_web_sites() -> Result<Option<u32>, String> {
        let dialog = nsh_core::file_dialog::SaveDialog::new()
            .file_name(if cfg!(windows) {
                "hosts-custom.json"
            } else {
                "hosts-custom"
            })
            .filter(nsh_core::file_dialog::FileFilter::new(
                "JSON File",
                ["json"],
            ));
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(None);
        };
        blocking(move || {
            context()?
                .export_site_backup(&path)
                .map(|skipped| Some(skipped as u32))
                .map_err(|e| failure(e.code, e.message))
        })
        .await
        .map_err(|e| failure("worker", e))?
    }

    /// Windows opens the native picker directly from the shared Site toolbar.
    /// Neither the path nor the one-use selection ticket crosses the JS bridge.
    pub async fn preview_web_sites() -> Result<Option<String>, String> {
        // NSH describes the bridge on the build host. A different platform
        // must not open a picker or start an import for this Windows action.
        #[cfg(not(windows))]
        return Ok(None);
        #[cfg(windows)]
        return preview_selected_sites().await;
    }

    /// Save the registered web site URL as a PNG after native destination selection.
    pub async fn save_web_site_qr(id: String, revision: String, url: String) -> Result<(), String> {
        let response = FlyEnv::request(
            "hosts.ext.siteQr".into(),
            json!({"id":id,"revision":revision,"href":url,"export":true}).to_string(),
        )
        .await?;
        save_registered_qr(url, response).await
    }

    /// Suggest the site URL basename and reveal the saved PNG in Finder.
    pub async fn save_site_qr(id: String, revision: String, url: String) -> Result<(), String> {
        let id = id.parse::<u64>().map_err(|e| failure("site", e))?;
        let response = FlyEnv::request(
            "tomcat.ext.siteQr".into(),
            json!({"id":id, "revision":revision, "export":true}).to_string(),
        )
        .await?;
        save_registered_qr(url, response).await
    }
}

#[cfg(windows)]
async fn preview_selected_sites() -> Result<Option<String>, String> {
    use nsh_core::file_dialog::{FileFilter, OpenDialog};
    let dialog = OpenDialog::files().filter(FileFilter::new("JSON File", ["json"]));
    let Some(path) = pick_paths(dialog)
        .await?
        .and_then(|paths| paths.into_iter().next())
    else {
        return Ok(None);
    };
    blocking(move || {
        context()?
            .preview_site_backup(&path)
            .map(Some)
            .map_err(|error| failure(error.code, error.message))
    })
    .await
    .map_err(|error| failure("worker", error))?
}

async fn save_registered_qr(url: String, response: String) -> Result<(), String> {
    // The original defaultPath is the URL with a .png suffix. Only its
    // final component is a filename, never a destination from the client.
    let name = url.rsplit('/').next().unwrap_or_default();
    if name.is_empty() || name.contains(['\\', '\0']) {
        return Err(failure("site", "Invalid site name"));
    }
    let dialog = nsh_core::file_dialog::SaveDialog::new().file_name(qr_name(name, cfg!(windows)));
    let Some(path) = pick_save_path(dialog).await? else {
        return Ok(());
    };
    export_qr(path, response).await
}

// Keep the encoded URL intact. Only the native filename suggestion needs
// a replacement for the port separator on Windows.
fn qr_name(name: &str, windows: bool) -> String {
    let filename = format!("{name}.png");
    if windows {
        filename.replace(':', "_")
    } else {
        filename
    }
}

#[test]
fn suggested_qr_filename_handles_port_and_default_port() {
    for windows in [true, false] {
        assert_eq!(qr_name("shop.test", windows), "shop.test.png");
    }
    assert_eq!(qr_name("shop.test:8443", true), "shop.test_8443.png");
    assert_eq!(qr_name("shop.test:8443", false), "shop.test:8443.png");
}
