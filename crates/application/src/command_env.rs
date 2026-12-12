use super::{AppContext, routes};
use flyenv_core::command_env::{self, Change, ProfileApproval};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CommandPathRequest {
    pub module: String,
    pub bin: PathBuf,
    pub enabled: bool,
    pub revision: String,
    pub confirmed: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AliasRequest {
    pub module: String,
    pub bin: PathBuf,
    pub id: Option<String>,
    pub name: Option<String>,
    pub revision: String,
    pub confirmed: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRequest {
    pub revision: String,
    pub confirmed: bool,
}

impl AppContext {
    pub fn alias_for_reveal(&self, id: &str) -> Result<PathBuf> {
        self.admission
            .request(false, || command_env::reveal(&self.root, id))
    }

    pub(super) fn commands(&self, op: &str, body: &str) -> Result<String> {
        let receipt = match op {
            "commandEnvironment" => {
                routes::parse::<Empty>(body)?;
                return routes::encode(command_env::snapshot(&self.root)?);
            }
            "setCommandPath" => {
                let p: CommandPathRequest = routes::parse(body)?;
                let resolve = || self.modules.command_item(&p.module, &p.bin);
                let selection = resolve()?;
                let item = &selection.item;
                let module = self.modules.get(&p.module)?;
                let provider = module
                    .installations()
                    .ok_or_else(|| Error::new("unsupported_capability", "installations"))?;
                command_env::change(
                    &self.root,
                    &p.revision,
                    ProfileApproval {
                        confirmed: p.confirmed,
                    },
                    Change::Path {
                        flag: module.manifest().type_flag,
                        item,
                        enabled: p.enabled,
                        python: provider.needs_python_shims(),
                    },
                    || selection.check_scan(resolve()?),
                )?
            }
            "changeAlias" => {
                let p: AliasRequest = routes::parse(body)?;
                let resolve = || self.modules.command_item(&p.module, &p.bin);
                let selection = resolve()?;
                let item = &selection.item;
                let module = self.modules.get(&p.module)?;
                let command = if p.name.is_some() {
                    let path = module
                        .installations()
                        .and_then(|m| m.command_path(item))
                        .ok_or_else(|| {
                            Error::new("missing", "Command-line executable not installed")
                        })?;
                    let resolved = path.canonicalize()?;
                    if !resolved.starts_with(&item.install_dir) {
                        return Err(Error::new("ownership", "Command outside installation"));
                    }
                    resolved
                } else {
                    item.bin.clone()
                };
                command_env::change(
                    &self.root,
                    &p.revision,
                    ProfileApproval {
                        confirmed: p.confirmed,
                    },
                    Change::Alias {
                        bin: &item.bin,
                        command: &command,
                        id: p.id.as_deref(),
                        name: p.name.as_deref(),
                    },
                    || selection.check_scan(resolve()?),
                )?
            }
            "repairProfiles" => {
                let p: ProfileRequest = routes::parse(body)?;
                command_env::change(
                    &self.root,
                    &p.revision,
                    ProfileApproval {
                        confirmed: p.confirmed,
                    },
                    Change::Repair,
                    || Ok(()),
                )?
            }
            _ => return Err(Error::new("unknown_operation", op)),
        };
        // Return the freshly read command bindings. The process PATH and
        // Homebrew discovery inputs remain unchanged when writing profiles.
        routes::encode(receipt)
    }
}
