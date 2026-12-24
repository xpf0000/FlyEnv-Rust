use super::{runtime::Plan, *};
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::Error;
use std::io::Write;

pub(super) fn quote(path: &Path) -> Result<String> {
    let name = path
        .to_str()
        .filter(|value| !value.contains(['\r', '\n', '\0']))
        .ok_or_else(|| Error::new("config", "Unsupported Caddy directory name"))?;
    Ok(format!(
        "\"{}\"",
        name.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

impl CaddyModule {
    pub(super) fn vhosts(&self) -> Result<PathBuf> {
        let base = self
            .owner
            .path
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing Caddy base directory"))?;
        Ok(base.join("vhost").join(self.engine.manifest().type_flag))
    }

    // Caller owns files. The main file alone gates initialization. An existing
    // main, even if empty, never authorizes a repair of its default copy.
    pub(super) fn ensure_config(&self) -> Result<()> {
        let root = &self.owner.path;
        let main = root.join("Caddyfile");
        if main.try_exists()? || main.is_symlink() {
            files::checked_private_file(&main, root)?;
            return Ok(());
        }
        if self.engine == Engine::FrankenPhp {
            frankenphp::prepare_site_logs(self)?;
        }
        let backup = root.join("Caddyfile.default");
        if backup.try_exists()? || backup.is_symlink() {
            files::checked_private_file(&backup, root)?;
        }
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", "Caddy directory changed"));
        }
        let log = root.join(self.engine.journal());
        let vhosts = self.vhosts()?;
        let unix_path = |path: PathBuf| {
            path.into_os_string()
                .into_string()
                .ok()
                .filter(|s| !s.contains(['\n', '\r']))
                .ok_or_else(|| Error::new("config", "Unsupported Caddy directory name"))
        };
        let template = match self.engine {
            Engine::Caddy => {
                let ssl = self.owner.create_subdirectory(Path::new("ssl"))?;
                include_str!("Caddyfile").replacen("##SSL_ROOT##", &unix_path(ssl)?, 1)
            }
            Engine::FrankenPhp if self.chinese.as_ref().is_some_and(|read| read()) => {
                include_str!("frankenphp.zh.Caddyfile").to_owned()
            }
            Engine::FrankenPhp => include_str!("frankenphp.Caddyfile").to_owned(),
        };
        let text = template
            .replacen("##LOG_FILE##", &unix_path(log)?, 1)
            .replacen("##VHOST-DIR##", &unix_path(vhosts)?, 1);
        let stage = || -> Result<tempfile::NamedTempFile> {
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(text.as_bytes())?;
            Ok(file)
        };
        let primary = stage()?;
        let copy = stage()?;
        primary.persist_noclobber(main).map_err(|err| err.error)?;
        copy.persist(backup).map_err(|err| err.error)?;
        Ok(())
    }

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
        if self.engine == Engine::FrankenPhp {
            let (stream, version) = kind
                .split_once(':')
                .ok_or_else(|| Error::new("argument", "Expected a versioned FrankenPHP log"))?;
            let selected = self.verified_bin(&self.selected()?)?;
            if selected != version {
                return Err(Error::new("superseded", "FrankenPHP log selection changed"));
            }
            return self.private_log(&frankenphp::startup_name(version, stream)?);
        }
        if kind != "error" {
            return Err(Error::new("argument", "Expected Caddy log kind"));
        }
        self.private_log(self.engine.journal())
    }

    pub(super) fn private_log(&self, name: &str) -> Result<PathBuf> {
        if self.owner.path.canonicalize()? != self.owner.path {
            return Err(Error::new(
                "ownership",
                "The Caddy journal directory changed",
            ));
        }
        let path = self.owner.path.join(name);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}

impl ConfigProvider for CaddyModule {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        self.ensure_config()?;
        self.config_file("Caddyfile")
    }

    fn default_text(&self) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        // Loading a FrankenPHP draft must never regenerate a deleted main
        // or replace the very default file the editor is trying to read.
        if self.engine == Engine::Caddy {
            self.ensure_config()?;
        }
        let path = self.owner.path.join("Caddyfile.default");
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(None);
        }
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
        let selected = PathBuf::from(self.get_preferences()?.selected);
        let bin = if !selected.try_exists()? {
            None
        } else {
            let bin = selected;
            self.verified_bin(&bin)?;
            Plan::new(self, &bin, text)?;
            Some(bin)
        };
        let saved = files::save_private_config(
            &self.owner.path.join("Caddyfile"),
            &self.owner.path,
            text,
            revision,
        )?;
        // ConfigRestarts owns editor saves for the selected running binary.
        // Don't replay a rejected edit after the previous plan is restored.
        if self.engine == Engine::Caddy
            && saved.revision != revision
            && let Some(plan) = lock(&self.runtime)?
                .as_mut()
                .filter(|plan| Some(&plan.bin) == bin.as_ref())
        {
            use sha2::{Digest, Sha256};
            plan.observed = Sha256::digest(&saved.text).into();
            plan.pending = None;
        }
        Ok(saved)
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
        self.clear_current(kind, None)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        self.clear_current(kind, Some(id))
    }
}

impl CaddyModule {
    fn clear_current(&self, kind: &str, id: Option<&str>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let path = self.log_path(kind)?;
        if let Some(output) = lock(&self.output)?.as_ref() {
            return output.clear(kind, id);
        }
        files::clear_module_log(&path, &self.owner.path, kind, id)
    }
}

#[test]
fn clearing_a_replaced_journal_requires_a_new_confirmation() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = CaddyModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?;
    let file = module.log_path("error")?;
    std::fs::write(&file, "original")?;
    let id = module.read_log("error", None)?.cursor.unwrap().id;
    std::fs::rename(&file, file.with_extension("old"))?;
    std::fs::write(&file, "replacement")?;
    assert_eq!(
        module.clear_confirmed("error", &id).unwrap_err().code,
        "conflict"
    );
    assert_eq!(std::fs::read_to_string(&file)?, "replacement");
    let id = module.read_log("error", None)?.cursor.unwrap().id;
    module.clear_confirmed("error", &id)?;
    assert_eq!(file.metadata()?.len(), 0);
    Ok(())
}
