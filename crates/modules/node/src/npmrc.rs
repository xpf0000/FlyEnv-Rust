//! The user configuration has a fixed target, distinct from project file grants.
use super::NodeModule;
use flyenv_core::files;
use flyenv_module_api::{files::ConfigFile, module::ConfigProvider};
use flyenv_shared::{Error, Result, lock};
use std::{env, path::PathBuf, sync::Mutex};

const KEY: &str = "npmrc";
const PREFIX: &str = "npmrc:";
static EDIT: Mutex<()> = Mutex::new(());

fn unavailable() -> Error {
    Error::new(
        "permission",
        "User configuration unavailable for this profile",
    )
}

impl NodeModule {
    pub(super) fn npm_home(&self) -> Result<PathBuf> {
        // Match the shell integration boundary. An alternate data root must
        // never gain access to the login user's registry or credentials.
        if env::var_os("FLYENV_POC_HOME").is_some() {
            return Err(unavailable());
        }
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or_else(unavailable)?
            .canonicalize()?;
        if home.parent().is_none()
            || ["/etc", "/private/etc", "/opt/local"]
                .iter()
                .any(|dir| home.starts_with(dir))
            || self.projects.root().parent()
                != Some(
                    flyenv_platform::paths::macos_default_root(&home)
                        .canonicalize()?
                        .as_path(),
                )
        {
            return Err(unavailable());
        }
        Ok(home)
    }

    fn npmrc(&self) -> Result<(PathBuf, PathBuf)> {
        let home = self.npm_home()?;
        let file = files::checked_private_file(&home.join(".npmrc"), &home)?;
        Ok((file, home))
    }
}

impl ConfigProvider for NodeModule {
    fn read(&self) -> Result<ConfigFile> {
        self.projects.read()
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        if target != KEY {
            return self.projects.read_target(target);
        }
        let _edit = lock(&EDIT)?;
        let (file, home) = self.npmrc()?;
        let mut doc = files::read_config(&file, &home)?;
        doc.revision.insert_str(0, PREFIX);
        Ok(doc)
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let Some(revision) = revision.strip_prefix(PREFIX) else {
            return self.projects.save(text, revision);
        };
        let _edit = lock(&EDIT)?;
        let (file, home) = self.npmrc()?;
        let mut doc = files::save_private_config(&file, &home, text, revision)?;
        doc.revision.insert_str(0, PREFIX);
        Ok(doc)
    }
}
