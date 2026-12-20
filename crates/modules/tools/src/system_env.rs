//! Explicit profile editing. Never source a file, run shell code or elevate.
use flyenv_core::files;
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[cfg(target_os = "macos")]
pub(crate) use flyenv_core::command_env::with_profile_edit;

#[cfg(not(target_os = "macos"))]
pub(crate) fn with_profile_edit<T>(_: impl FnOnce() -> Result<T>) -> Result<T> {
    Err(Error::new("platform", "System Env requires macOS"))
}

const USER: [&str; 7] = [
    ".config/fish/config.fish",
    ".bashrc",
    ".profile",
    ".bash_login",
    ".zprofile",
    ".zshrc",
    ".bash_profile",
];
const SYSTEM: [&str; 2] = ["paths", "profile"];

#[derive(Serialize)]
pub(crate) struct Listing {
    items: Vec<PathBuf>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Selection {
    path: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    path: PathBuf,
    text: String,
    identity: String,
    revision: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Document {
    text: String,
    identity: String,
    revision: String,
    read_only: bool,
}

fn home() -> Result<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err(Error::new("platform", "System Env requires macOS"));
    }
    std::env::home_dir()
        .filter(|p| p.is_absolute() && p.parent().is_some())
        .ok_or_else(|| Error::new("path", "Missing home directory"))
}

fn candidates(home: &Path) -> impl Iterator<Item = (&Path, &'static str, bool)> {
    USER.into_iter().map(move |name| (home, name, false)).chain(
        SYSTEM
            .into_iter()
            .map(|name| (Path::new("/etc"), name, true)),
    )
}

pub(crate) fn list() -> Result<Listing> {
    Ok(Listing {
        items: existing(&home()?),
    })
}

fn existing(home: &Path) -> Vec<PathBuf> {
    candidates(home)
        .map(|(base, name, _)| base.join(name))
        .filter(|path| path.exists())
        .collect()
}

struct Profile {
    root: PathBuf,
    target: PathBuf,
    read_only: bool,
}

impl Profile {
    fn select(home: &Path, path: &Path) -> Result<Self> {
        let (base, name, system) = candidates(home)
            .find(|(base, name, _)| base.join(name).as_os_str() == path.as_os_str())
            .ok_or_else(|| Error::new("ownership", "Unknown environment file"))?;
        // Only canonicalize the trusted base (e.g. /etc -> /private/etc).
        let root = base.canonicalize()?;
        let target = root.join(name);
        if !target.try_exists()? {
            return Err(Error::new("systemEnvMissing", "systemEnvMissing"));
        }
        files::checked_private_file(&target, &root)?;
        let read_only = system
            || ["/etc", "/private/etc", "/opt/local"]
                .iter()
                .any(|p| target.starts_with(p));
        Ok(Self {
            root,
            target,
            read_only,
        })
    }

    fn identity(&self) -> Result<String> {
        let path = files::checked_private_file(&self.target, &self.root)?;
        files::file_id(&path.metadata()?)
    }

    fn document(&self, file: ConfigFile, identity: String) -> Document {
        Document {
            text: file.text,
            revision: file.revision,
            identity,
            read_only: self.read_only,
        }
    }

    fn read(&self) -> Result<Document> {
        let identity = self.identity()?;
        let file = files::read_config(&self.target, &self.root)?;
        if self.identity()? != identity {
            return Err(Error::new("conflict", "Profile replaced during read"));
        }
        Ok(self.document(file, identity))
    }

    fn save(&self, args: Save) -> Result<Document> {
        if self.read_only {
            return Err(Error::new(
                "ownership",
                "System environment files are read-only",
            ));
        }
        let file = files::save_private_config_bound(
            &self.target,
            &self.root,
            &args.text,
            &args.revision,
            &args.identity,
        )?;
        Ok(self.document(file, self.identity()?))
    }
}

pub(crate) fn read(args: Selection) -> Result<Document> {
    Profile::select(&home()?, &args.path)?.read()
}

pub(crate) fn save(args: Save) -> Result<Document> {
    Profile::select(&home()?, &args.path)?.save(args)
}

pub(crate) fn reveal(args: Selection) -> Result<bool> {
    let profile = Profile::select(&home()?, &args.path)?;
    let output = flyenv_platform::command::command_output(
        Command::new("/usr/bin/open").arg("-R").arg(profile.target),
        Duration::from_secs(10),
    )?;
    if !output.status.success() {
        return Err(Error::new(
            "open",
            "Finder could not reveal the environment file",
        ));
    }
    Ok(true)
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
