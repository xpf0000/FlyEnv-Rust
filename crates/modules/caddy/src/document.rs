use super::{runtime::Plan, *};
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use std::io::Write;

fn quote(path: &Path) -> Result<String> {
    let name = path
        .to_str()
        .filter(|value| !value.contains(['\r', '\n', '\0']))
        .ok_or_else(|| Error::new("config", "Unsupported Caddy directory name"))?;
    Ok(format!(
        "\"{}\"",
        name.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

pub(super) fn initialize(root: &Path) -> Result<()> {
    let default = format!(
        "{{\n\tadmin off\n\tauto_https off\n\tskip_install_trust\n\tlog {{\n\t\toutput file {} {{\n\t\t\troll_size 1gb\n\t\t\troll_keep 5\n\t\t\troll_keep_for 720h\n\t\t}}\n\t}}\n\tstorage file_system {{\n\t\troot {}\n\t}}\n}}\n\nhttp://127.0.0.1:8180 {{\n\tbind 127.0.0.1\n\troot * {}\n\tfile_server\n\tlog\n}}\n",
        quote(&root.join("caddy.log"))?,
        quote(&root.join("storage"))?,
        quote(&root.join("www"))?,
    );
    for (name, bytes) in [
        ("Caddyfile.default", default.as_bytes()),
        ("Caddyfile", default.as_bytes()),
        (
            "www/index.html",
            b"<!doctype html><title>FlyEnv Caddy</title><h1>FlyEnv Caddy</h1>\n",
        ),
    ] {
        let path = root.join(name);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, root)?;
            continue;
        }
        let directory = path.parent().ok_or_else(|| Error::new("path", name))?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        file.write_all(bytes)?;
        file.persist_noclobber(&path).map_err(|error| error.error)?;
    }
    Ok(())
}

impl CaddyModule {
    pub(super) fn selected(&self) -> Result<PathBuf> {
        let bin = PathBuf::from(self.get_preferences()?.selected);
        self.verified_bin(&bin)?;
        Ok(bin)
    }

    pub(super) fn config_file(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        files::checked_private_file(&path, &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }

    pub(super) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        if kind != "error" {
            return Err(Error::new("argument", "Expected Caddy log kind"));
        }
        if self.owner.path.canonicalize()? != self.owner.path {
            return Err(Error::new(
                "ownership",
                "The Caddy journal directory changed",
            ));
        }
        let path = self.owner.path.join("caddy.log");
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}

impl ConfigProvider for CaddyModule {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        self.config_file("Caddyfile")
    }

    fn default_text(&self) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        Ok(Some(self.config_file("Caddyfile.default")?.text))
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let previous = self.config_file("Caddyfile")?;
        if previous.revision != revision {
            return Err(Error::new(
                "conflict",
                "Configuration changed. Reload to see current content.",
            ));
        }
        Plan::new(self, &self.selected()?, text)?;
        files::save_private_config(
            &self.owner.path.join("Caddyfile"),
            &self.owner.path,
            text,
            revision,
        )
    }
}

impl LogProvider for CaddyModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let path = self.log_path(kind)?;
        if let Some(output) = lock(&self.output)?.as_ref() {
            output.flush()?;
        }
        files::read_log(&path, &self.owner.path, kind, cursor)
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let path = self.log_path(kind)?;
        if let Some(output) = lock(&self.output)?.as_ref() {
            return output.clear(kind);
        }
        files::clear_log(&path, &self.owner.path, kind)
    }
}
