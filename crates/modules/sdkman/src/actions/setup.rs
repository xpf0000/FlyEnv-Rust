use super::{Actions, snapshot};
use flyenv_core::package_manager::{
    catalog::locate,
    homebrew::{Confirmation, HomebrewCoordinator},
};
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Setup {
    confirmed: bool,
    resume_only: bool,
    rows: u16,
    cols: u16,
}

const OWNER: &str = "sdkman-setup";
const INSTALL: &str = r#"set -eo pipefail
"$1" install bash
prefix=$("$1" --prefix)
case "$prefix" in /*) ;; *) echo 'Invalid Homebrew prefix' >&2; exit 1 ;; esac
test -x "$prefix/bin/bash" || { echo 'Homebrew Bash is missing' >&2; exit 1; }
curl -q -fsSL --proto '=https' --proto-redir '=https' https://get.sdkman.io | "$prefix/bin/bash"
"#;

impl Actions {
    pub(crate) fn install_manager(
        &self,
        request: Setup,
        packages: &HomebrewCoordinator,
    ) -> Result<Opened> {
        let options = SessionOptions {
            namespace: Some("sdkman".into()),
            key: OWNER.into(),
            mode: if request.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
            rows: request.rows,
            cols: request.cols,
        };
        let confirmation = if request.confirmed {
            Confirmation::Confirmed
        } else {
            Confirmation::Required
        };
        let mut active = lock(&self.active)?;
        let opened =
            packages.open_prerequisite(&self.terminals, options, OWNER, confirmation, || {
                if let Some(id) = *active
                    && self
                        .terminals
                        .running(id)
                        .map_err(|e| Error::new("terminal", e))?
                        == Some(true)
                {
                    return Err(Error::new("busy", "An SDKMAN change is already running"));
                }
                if snapshot::installed_root()?.is_some() {
                    return Err(Error::new(
                        "superseded",
                        "SDKMAN is already installed. Refresh the catalog",
                    ));
                }
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute() && p.is_dir())
                    .ok_or_else(|| Error::new("path", "Home directory is missing"))?;
                let brew = locate(PackageSource::Brew, false)?
                    .ok_or_else(|| Error::new("managerMissing", "Homebrew is missing"))?;
                let path = brew
                    .to_str()
                    .ok_or_else(|| Error::new("path", "Invalid Homebrew path"))?;
                Ok(CommandSpec {
                    program: Program::Executable {
                        path: PathBuf::from("/bin/bash"),
                        args: vec![
                            "--noprofile".into(),
                            "--norc".into(),
                            "-c".into(),
                            INSTALL.into(),
                            OWNER.into(),
                            path.into(),
                        ],
                    },
                    cwd: Some(home),
                    env: BTreeMap::from([("BASH_ENV".into(), String::new())]),
                })
            })?;
        *active = Some(opened.id);
        Ok(opened)
    }
}
