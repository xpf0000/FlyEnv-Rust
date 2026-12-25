use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};

impl NginxModule {
    pub(crate) fn read_config(&self) -> Result<ConfigFile> {
        files::read_config(&self.config(), &self.root)
    }
    pub(crate) fn save_config(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _write = lock(&self.file_write)?;
        files::save_config(&self.config(), &self.root, text, revision)
    }
    pub(crate) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        match kind {
            "access" | "error" => Ok(self.prefix().join("logs").join(format!("{kind}.log"))),
            _ => Err(Error::new("argument", "Expected access or error log")),
        }
    }

    pub(crate) fn clear_log(&self, kind: &str, expected_id: Option<&str>) -> Result<LogChunk> {
        let _write = lock(&self.file_write)?;
        files::clear_module_log(
            &self.log_path(kind)?,
            &self.prefix().join("logs"),
            kind,
            expected_id,
        )
    }
    pub(crate) fn logs(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(
            &self.log_path(kind)?,
            &self.prefix().join("logs"),
            kind,
            cursor,
        )
    }
}

fn publish(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| Error::new("path", "Missing configuration directory"))?,
    )?;
    tmp.write_all(bytes)?;
    tmp.persist_noclobber(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn support(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let path = dir.join(name);
    if path.is_symlink() || path.try_exists()? {
        files::checked_private_file(&path, dir)?;
        return Ok(());
    }
    publish(&path, bytes)
}

#[cfg(target_os = "macos")]
const FASTCGI: &[u8] = include_bytes!("macos/fastcgi.conf");
#[cfg(target_os = "macos")]
const PATHINFO: &[u8] = include_bytes!("macos/pathinfo.conf");

#[cfg(target_os = "macos")]
pub(super) fn install_php_support(dir: &Path) -> Result<()> {
    support(dir, "fastcgi.conf", FASTCGI)?;
    support(dir, "pathinfo.conf", PATHINFO)
}

// Publish the main document last. A partial first launch may already have
// installed some of the support files. Never replace those on retry.
pub(super) fn install_factory(main: &Path, root: &Path) -> Result<()> {
    let factory = factory_text(root)?;
    #[cfg(target_os = "macos")]
    {
        let dir = main
            .parent()
            .ok_or_else(|| Error::new("path", "Missing configuration directory"))?;
        // static/zip/macOS/nginx-common.zip contains identical .default copies.
        macro_rules! asset {
            ($name:literal) => {
                ($name, include_bytes!(concat!("macos/", $name)).as_slice())
            };
        }
        for (name, bytes) in [
            ("fastcgi.conf", FASTCGI),
            asset!("fastcgi_params"),
            asset!("mime.types"),
            asset!("scgi_params"),
            asset!("uwsgi_params"),
        ] {
            support(dir, name, bytes)?;
            support(dir, &format!("{name}.default"), bytes)?;
        }
        for (name, bytes) in [
            asset!("koi-utf"),
            asset!("koi-win"),
            asset!("win-utf"),
            ("pathinfo.conf", PATHINFO),
        ] {
            support(dir, name, bytes)?;
        }
        support(dir, "nginx.conf.default", factory.as_bytes())?;
    }
    publish(main, factory.as_bytes())
}

#[cfg(target_os = "macos")]
pub(super) fn vhost_pattern(root: &Path) -> Result<String> {
    let server = root
        .parent()
        .ok_or_else(|| Error::new("path", "Missing server directory"))?;
    directive_path(&server.join("vhost/nginx/*.conf"))
}

#[cfg(target_os = "macos")]
fn directive_path(path: &Path) -> Result<String> {
    let path = path
        .to_str()
        .ok_or_else(|| Error::new("path", path.display()))?;
    if path.contains(['$', '\n', '\r']) {
        return Err(Error::new("path", path));
    }
    if path.contains(char::is_whitespace) || path.contains(['#', ';', '{', '}', '"', '\'', '\\']) {
        return Ok(format!(
            "\"{}\"",
            path.replace('\\', "\\\\").replace('"', "\\\"")
        ));
    }
    Ok(path.to_owned())
}

pub(super) fn factory_text(root: &Path) -> Result<String> {
    #[cfg(target_os = "macos")]
    {
        let access = directive_path(&root.join("common/logs/access.log"))?;
        // A newly created configuration must not run workers as root.
        Ok(include_str!("macos/nginx.conf.in")
            .trim_start_matches("user root owner;\n")
            .replace("#PREFIX#/common/logs/access.log", &access)
            .replace("#VHostPath#/*.conf", &vhost_pattern(root)?))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = root;
        Ok(FACTORY.to_owned())
    }
}
