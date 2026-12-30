#[cfg(target_os = "macos")]
use super::{AppContext, installed::CommandSelection, routes};
#[cfg(target_os = "macos")]
use flyenv_core::command_env::{self, AliasInterpreter, Change, ProfileApproval};
#[cfg(any(windows, target_os = "macos"))]
use flyenv_module_api::{module::InstallationProvider, service::Installation};
#[cfg(any(windows, target_os = "macos"))]
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "macos")]
use std::os::unix::fs::MetadataExt;
#[cfg(any(windows, target_os = "macos"))]
use std::path::Path;
use std::path::PathBuf;

#[cfg(any(windows, target_os = "macos"))]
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
    /// The interpreter's installed row key, never a caller-supplied CLI.
    pub interpreter: Option<PathBuf>,
    pub revision: String,
    pub confirmed: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRequest {
    pub revision: String,
    pub confirmed: bool,
}

#[cfg(target_os = "macos")]
struct Binding {
    module: &'static str,
    selection: CommandSelection,
    interpreter: AliasInterpreter,
    command: PathBuf,
}

#[cfg(any(windows, target_os = "macos"))]
fn checked_command<'a>(
    provider: &dyn InstallationProvider,
    item: &'a Installation,
) -> Result<(&'a Path, PathBuf)> {
    let path = provider
        .command_path(item)
        .ok_or_else(|| Error::new("missing", "Command-line executable not installed"))?;
    let resolved = path.canonicalize()?;
    if !path.starts_with(&item.install_dir) || !resolved.starts_with(&item.install_dir) {
        return Err(Error::new("ownership", "Command outside installation"));
    }
    if path != item.bin {
        #[cfg(target_os = "macos")]
        let row = item.bin.metadata()?;
        #[cfg(target_os = "macos")]
        let cli = resolved.metadata()?;
        #[cfg(target_os = "macos")]
        let same = (row.dev(), row.ino()) == (cli.dev(), cli.ino());
        #[cfg(windows)]
        let same = flyenv_platform::version_cache::Fingerprint::read(&item.bin)?
            == flyenv_platform::version_cache::Fingerprint::read(&resolved)?;
        if same {
            return Err(Error::new(
                "selection",
                "Command points to the service executable",
            ));
        }
    }
    Ok((path, resolved))
}

#[cfg(target_os = "macos")]
impl AppContext {
    pub fn alias_for_reveal(&self, id: &str) -> Result<PathBuf> {
        self.admission
            .request(false, || command_env::reveal(&self.root, id))
    }

    pub fn alias_interpreter_for_reveal(&self, id: &str) -> Result<PathBuf> {
        self.admission
            .request(false, || command_env::reveal_interpreter(&self.root, id))
    }

    fn change_alias(
        &self,
        registry: &crate::registry::ModuleRegistry,
        p: &AliasRequest,
    ) -> Result<command_env::Snapshot> {
        let resolve = || registry.command_item(&p.module, &p.bin);
        let selection = resolve()?;
        let item = &selection.item;
        let module = registry.get(&p.module)?;
        let provider = module
            .installations()
            .ok_or_else(|| Error::new("unsupported_capability", "installations"))?;
        let binding = if let Some(bin) = p.interpreter.as_deref() {
            let module_id = provider
                .alias_interpreter()
                .filter(|_| p.name.is_some())
                .ok_or_else(|| Error::new("argument", "Unsupported alias interpreter"))?;
            let selected = self.modules.command_item(module_id, bin)?;
            let module = self.modules.get(module_id)?;
            let provider = module
                .installations()
                .ok_or_else(|| Error::new("unsupported_capability", "installations"))?;
            let (path, command) = checked_command(provider, &selected.item)?;
            let interpreter = AliasInterpreter {
                bin: path.to_owned(),
                version: selected.item.version.clone(),
            };
            Some(Binding {
                module: module_id,
                selection: selected,
                interpreter,
                command,
            })
        } else {
            None
        };
        let command = if let Some(binding) = &binding {
            &binding.command
        } else if p.name.is_some() {
            &checked_command(provider, item)?.1
        } else {
            &item.bin
        };
        command_env::change(
            &self.root,
            &p.revision,
            ProfileApproval {
                confirmed: p.confirmed,
            },
            Change::Alias {
                bin: &item.bin,
                command,
                interpreter: binding.as_ref().map(|b| &b.interpreter),
                id: p.id.as_deref(),
                name: p.name.as_deref(),
            },
            || {
                selection.check_scan(resolve()?)?;
                if let Some(b) = &binding {
                    b.selection
                        .check_scan(self.modules.command_item(b.module, &b.selection.item.bin)?)?;
                }
                Ok(())
            },
        )
    }

    pub(super) fn commands(&self, op: &str, body: &str) -> Result<String> {
        let mut receipt = match op {
            "commandEnvironment" => {
                routes::parse::<Empty>(body)?;
                command_env::snapshot(&self.root)?
            }
            "setCommandPath" => {
                let p: CommandPathRequest = routes::parse(body)?;
                self.plugins
                    .with_registry(&self.modules, &p.module, |registry| {
                        let resolve = || registry.command_item(&p.module, &p.bin);
                        let selection = resolve()?;
                        let item = &selection.item;
                        let module = registry.get(&p.module)?;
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
                        )
                    })?
            }
            "changeAlias" => {
                let p: AliasRequest = routes::parse(body)?;
                self.plugins
                    .with_registry(&self.modules, &p.module, |registry| {
                        self.change_alias(registry, &p)
                    })?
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
        receipt.desktop_paths =
            crate::composition::desktop_environment::paths(&self.root, &receipt.managed_flags);
        routes::encode(receipt)
    }
}

#[cfg(any(test, windows))]
mod priority;

#[cfg(any(test, windows))]
pub(crate) fn desktop_directory(dir: &str) -> bool {
    !dir.contains(['\0', '\r', '\n']) && priority::absolute(&priority::identity(dir))
}
#[cfg(windows)]
pub(crate) mod windows;
#[cfg(any(test, windows))]
#[path = "command_env/windows/aliases.rs"]
mod windows_aliases;
#[cfg(any(test, windows))]
#[path = "command_env/windows/local.rs"]
mod windows_local;
