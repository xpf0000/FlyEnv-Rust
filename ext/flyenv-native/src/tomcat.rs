use super::*;

/// Only a registered site's QR snapshot can be saved, to a native destination.
#[module]
pub struct TomcatPanel;

#[module]
impl TomcatPanel {
    /// Suggest the site URL basename and reveal the saved PNG in Finder.
    pub async fn save_site_qr(id: String, revision: String, url: String) -> Result<(), String> {
        let id = id.parse::<u64>().map_err(|e| failure("site", e))?;
        let response = FlyEnv::request(
            "tomcat.ext.siteQr".into(),
            json!({"id":id, "revision":revision, "export":true}).to_string(),
        )
        .await?;
        // The original defaultPath is the URL with a .png suffix. Only its
        // final component is a filename, never a destination from the client.
        let name = url.rsplit('/').next().unwrap_or_default();
        if name.is_empty() || name.contains(['\\', '\0']) {
            return Err(failure("site", "Invalid Tomcat site name"));
        }
        let dialog = nsh_core::file_dialog::SaveDialog::new().file_name(format!("{name}.png"));
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(());
        };
        export_qr(path, response).await
    }
}
