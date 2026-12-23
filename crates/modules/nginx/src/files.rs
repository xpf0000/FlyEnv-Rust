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

// Publish the main document last. A partial first launch may already have
// installed some of the support files. Never replace those on retry.
pub(super) fn install_factory(main: &Path) -> Result<()> {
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
    {
        let support = |name: &str, bytes: &[u8]| -> Result<()> {
            let path = main.with_file_name(name);
            if path.is_symlink() || path.try_exists()? {
                flyenv_core::files::checked_private_file(
                    &path,
                    main.parent()
                        .ok_or_else(|| Error::new("path", "Missing configuration directory"))?,
                )?;
                return Ok(());
            }
            publish(&path, bytes)
        };
        // static/zip/macOS/nginx-common.zip contains identical .default copies.
        macro_rules! asset {
            ($name:literal) => {
                ($name, include_bytes!(concat!("macos/", $name)).as_slice())
            };
        }
        for (name, bytes) in [
            asset!("fastcgi.conf"),
            asset!("fastcgi_params"),
            asset!("mime.types"),
            asset!("scgi_params"),
            asset!("uwsgi_params"),
        ] {
            support(name, bytes)?;
            support(&format!("{name}.default"), bytes)?;
        }
        for (name, bytes) in [
            asset!("koi-utf"),
            asset!("koi-win"),
            asset!("win-utf"),
            asset!("pathinfo.conf"),
        ] {
            support(name, bytes)?;
        }
        support("nginx.conf.default", FACTORY.as_bytes())?;
    }
    publish(main, FACTORY.as_bytes())
}
