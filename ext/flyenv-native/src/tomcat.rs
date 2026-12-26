use super::*;

/// Native destination selection for registered web and Tomcat sites.
#[module]
pub struct TomcatPanel;

#[module]
impl TomcatPanel {
    /// No paths or file contents are accepted from the script. AppKit appends .json.
    #[cfg(target_os = "macos")]
    pub async fn export_web_sites() -> Result<Option<u32>, String> {
        let dialog = nsh_core::file_dialog::SaveDialog::new()
            .file_name("hosts-custom")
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

async fn save_registered_qr(url: String, response: String) -> Result<(), String> {
    // The original defaultPath is the URL with a .png suffix. Only its
    // final component is a filename, never a destination from the client.
    let name = url.rsplit('/').next().unwrap_or_default();
    if name.is_empty() || name.contains(['\\', '\0']) {
        return Err(failure("site", "Invalid site name"));
    }
    let dialog = nsh_core::file_dialog::SaveDialog::new().file_name(format!("{name}.png"));
    let Some(path) = pick_save_path(dialog).await? else {
        return Ok(());
    };
    export_qr(path, response).await
}
