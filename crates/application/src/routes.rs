use flyenv_module_api::{files::LogCursor, module::ServiceProvider, service::ServiceAction};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

pub(crate) fn parse<T: DeserializeOwned>(body: &str) -> Result<T> {
    serde_json::from_str(body).map_err(|error| {
        Error::new(
            if error.is_syntax() || error.is_eof() {
                "json"
            } else {
                "argument"
            },
            error,
        )
    })
}
pub(crate) fn encode<T: Serialize>(value: T) -> Result<String> {
    serde_json::to_string(&value).map_err(|error| Error::new("json", error))
}

#[derive(Deserialize, Default)]
struct Args {
    #[serde(default)]
    dirs: Vec<PathBuf>,
    bin: Option<PathBuf>,
    version: Option<String>,
    kind: Option<String>,
    #[serde(rename = "expectedId")]
    expected_id: Option<String>,
    text: Option<String>,
    revision: Option<String>,
    target: Option<String>,
    #[serde(default, deserialize_with = "log_cursor")]
    cursor: Option<LogCursor>,
}
// Older clients can retain an obsolete cursor after a restart or rotation.
fn log_cursor<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> std::result::Result<Option<LogCursor>, D::Error> {
    let raw = serde_json::Value::deserialize(input)?;
    Ok(serde_json::from_value(raw).ok())
}

impl Args {
    fn executable(&self) -> Result<&Path> {
        self.bin
            .as_deref()
            .ok_or_else(|| Error::new("argument", "bin"))
    }
    fn version(&self) -> Result<&str> {
        required(&self.version, "version")
    }
    fn kind(&self) -> Result<&str> {
        required(&self.kind, "kind")
    }
}
fn required<'a>(value: &'a Option<String>, key: &str) -> Result<&'a str> {
    value.as_deref().ok_or_else(|| Error::new("argument", key))
}

pub(crate) fn scan_dirs(body: &str) -> Result<Vec<PathBuf>> {
    Ok(parse::<Option<Args>>(body)?.unwrap_or_default().dirs)
}

pub(crate) fn invoke(
    registry: &crate::registry::ModuleRegistry,
    app_log: &crate::app_log::AppLog,
    runtime: &crate::TerminalRuntime,
    name: &str,
    operation: &str,
    body: &str,
) -> Result<String> {
    #[cfg(target_os = "macos")]
    if let Some(receipt) = crate::composition::dormant_receipt(registry, name, operation) {
        return receipt.invoke(body);
    }
    let module = registry.get(name)?;
    if let Some(name) = operation.strip_prefix("ext.") {
        let method = module
            .operations()
            .into_iter()
            .find(|op| op.name == name)
            .ok_or_else(|| Error::new("method", operation))?;
        if module.manifest().capabilities.contains(&"projectServices") {
            match name {
                "projectStart" | "projectTerminal" => {
                    return runtime
                        .packages
                        .start(&runtime.terminals, None, || method.invoke(body));
                }
                "saveProject" | "removeProject" => {
                    return registry.with_restart(|| method.invoke(body));
                }
                _ => {}
            }
        }
        return method.invoke(body);
    }
    let args = parse::<Option<Args>>(body)?.unwrap_or_default();
    let unsupported = || Error::new("unsupported_capability", operation);
    let service = || module.service().ok_or_else(unsupported);
    let control = |owner: &dyn ServiceProvider, action, bin: Option<&Path>| {
        app_log.service(module.manifest().type_flag, action, || {
            let run = || registry.with_service_control(name, || owner.control(action, bin));
            if action == ServiceAction::Stop {
                run()
            } else {
                runtime.packages.start(&runtime.terminals, bin, run)
            }
        })
    };
    let versions = || module.versions().ok_or_else(unsupported);
    let config = || module.config().ok_or_else(unsupported);
    let logs = || module.logs().ok_or_else(unsupported);
    match operation {
        "status" => encode(service()?.status()?),
        "start" | "restart" | "startVersion" => {
            let action = match operation {
                "start" => ServiceAction::Start,
                "startVersion" => ServiceAction::StartVersion,
                _ => ServiceAction::Restart,
            };
            encode(control(service()?, action, Some(args.executable()?))?)
        }
        "restartSaved" => {
            let owner = service()?;
            #[derive(Deserialize)]
            struct SavedRestart {
                generation: u64,
            }
            let command: SavedRestart = parse(body)?;
            let result = control(
                owner,
                ServiceAction::RestartSaved {
                    generation: command.generation,
                },
                Some(args.executable()?),
            );
            // Shutdown can also interrupt the validation subprocess before launch.
            flyenv_platform::command::check_active().map_err(|e| Error::new("closing", e))?;
            encode(result?)
        }
        "stopVersion" => encode(control(
            service()?,
            ServiceAction::Stop,
            Some(args.executable()?),
        )?),
        "stop" => encode(control(service()?, ServiceAction::Stop, None)?),
        "check" => encode(
            serde_json::json!({ "output": module.check_provider().ok_or_else(unsupported)?.check(args.executable()?)? }),
        ),
        "packageManagers" => {
            module.package_catalog().ok_or_else(unsupported)?;
            let environment = registry.environment.as_deref().ok_or_else(unsupported)?;
            encode(flyenv_core::package_manager::catalog::managers(
                environment,
            )?)
        }
        #[cfg(target_os = "macos")]
        "brewUpdates" => {
            let spec = module.package_catalog().ok_or_else(unsupported)?;
            encode(flyenv_core::package_manager::catalog::upgrade::updates(
                &spec,
                parse(body)?,
                module.related_packages(),
            )?)
        }
        #[cfg(target_os = "macos")]
        "brewPrepare" => {
            let spec = module.package_catalog().ok_or_else(unsupported)?;
            encode(runtime.packages.prepare_upgrade(
                name,
                &spec,
                parse(body)?,
                module.related_packages(),
            )?)
        }
        #[cfg(target_os = "macos")]
        "brewUpgrade" => {
            let spec = module.package_catalog().ok_or_else(unsupported)?;
            encode(runtime.packages.open_upgrade(
                &runtime.terminals,
                name,
                &spec,
                parse(body)?,
                |target| {
                    let module = registry.get(&target.module)?;
                    let owner = module
                        .service()
                        .filter(|s| s.supports_upgrade_stop())
                        .ok_or_else(unsupported)?;
                    owner.stop_for_upgrade(&target.bin, target.pid, target.generation)
                },
            )?)
        }
        #[cfg(target_os = "macos")]
        "brewSetup" => {
            module.package_catalog().ok_or_else(unsupported)?;
            encode(
                runtime
                    .packages
                    .open_setup(&runtime.terminals, name, parse(body)?)?,
            )
        }
        #[cfg(target_os = "macos")]
        "brewCleanup" => {
            let spec = module.package_catalog().ok_or_else(unsupported)?;
            encode(runtime.packages.open_cleanup(
                &runtime.terminals,
                name,
                &spec,
                parse(body)?,
                module.related_packages(),
            )?)
        }
        #[cfg(target_os = "macos")]
        "relatedRemove" => {
            let provider = module.related_packages().ok_or_else(unsupported)?;
            runtime
                .packages
                .remove_related(&runtime.terminals, provider, parse(body)?)?;
            encode(true)
        }
        #[cfg(target_os = "macos")]
        "relatedInstall" => {
            let provider = module.related_packages().ok_or_else(unsupported)?;
            encode(runtime.packages.install_related(
                &runtime.terminals,
                name,
                provider,
                parse(body)?,
            )?)
        }
        #[cfg(target_os = "macos")]
        "brewStopping" => {
            module.package_catalog().ok_or_else(unsupported)?;
            encode(runtime.packages.stopping(name, parse(body)?)?)
        }
        #[cfg(target_os = "macos")]
        "brewCancel" => {
            module.package_catalog().ok_or_else(unsupported)?;
            encode(runtime.packages.cancel_pending(name, parse(body)?)?)
        }
        "packageCatalog" => {
            let spec = module.package_catalog().ok_or_else(unsupported)?;
            let query: flyenv_module_api::package_catalog::CatalogQuery = parse(body)?;
            spec.validate_part(query.source, query.part)?;
            #[cfg(target_os = "macos")]
            if query.source == flyenv_module_api::package_catalog::PackageSource::Brew
                && let Some(environment) = registry.environment.as_deref()
            {
                flyenv_core::package_manager::catalog::availability::check_brew(environment)?;
            }
            if module.empty_package_catalog(query.source) {
                flyenv_core::package_manager::catalog::locate(query.source, false)?.ok_or_else(
                    || Error::new("managerMissing", "Package manager is not installed"),
                )?;
                return encode(flyenv_module_api::package_catalog::PackageCatalog::default());
            }
            encode(flyenv_core::package_manager::catalog::query_part(
                &spec,
                query.source,
                query.part,
            )?)
        }
        "catalog" => encode(versions()?.catalog()?),
        "removalIdentity" => encode(versions()?.removal_identity(args.version()?)?),
        "download" => encode(versions()?.install(args.version()?)?),
        "downloadStatus" => encode(versions()?.progress()?),
        "cancel" => encode(versions()?.cancel()?),
        "uninstall" => {
            let removal: flyenv_module_api::download::VersionRemoval = parse(body)?;
            if !removal.confirmed {
                return Err(Error::new(
                    "confirmation",
                    "Confirm removal of this installation",
                ));
            }
            let provider = versions()?;
            if provider.requires_delete_phrase()
                && removal.confirmation.as_deref() != Some("Force Delete")
            {
                return Err(Error::new("confirmation", "Type Force Delete to confirm"));
            }
            let version = removal.version;
            let warning =
                provider.uninstall_confirmed(&version, removal.removal_identity.as_deref())?;
            let mut result = serde_json::json!({ "removed": version });
            if let Some(message) = warning {
                result["warning"] = message.into();
            }
            encode(result)
        }
        "configDefault" => {
            let provider = config()?;
            encode(match args.target.as_deref() {
                Some(target) => provider.default_for_target(target)?,
                None => provider.default_text()?,
            })
        }
        "configRead" => {
            let provider = config()?;
            encode(match args.target.as_deref() {
                Some(target) => provider.read_target(target)?,
                None => provider.read()?,
            })
        }
        "configSave" => encode(config()?.save(
            required(&args.text, "text")?,
            required(&args.revision, "revision")?,
        )?),
        "logs" => encode(logs()?.read_log(args.kind()?, args.cursor.as_ref())?),
        "logClear" => {
            let provider = logs()?;
            let kind = args.kind()?;
            encode(match args.expected_id.as_deref() {
                Some(id) => provider.clear_confirmed(kind, id)?,
                None => provider.clear(kind)?,
            })
        }
        _ => Err(Error::new("method", operation)),
    }
}
