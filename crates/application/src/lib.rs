//! Resource ownership and composition for a single application data root.
mod admission;
mod app_log;
#[cfg(any(test, windows, target_os = "macos"))]
pub mod command_env;
mod composition;
mod desktop_storage;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod helper;
pub mod installed;
mod legacy_rsa;
#[cfg(any(target_os = "macos", windows))]
mod legacy_site_backup;
mod licensing;
mod plugins;
pub mod registry;
mod routes;
mod settings;
mod terminal;
#[cfg(target_os = "macos")]
mod version_migration;
mod visibility;
mod windows_privilege;
pub use windows_privilege::{WindowsElevationMethod, WindowsPrivilegeSnapshot};

pub use composition::legacy_transfer_route;
use flyenv_shared::{Error, Result};
pub use licensing::Status as LicenseStatus;
use registry::ModuleRegistry;
pub use settings::data_dir;
use std::{path::PathBuf, sync::Arc};
use terminal::TerminalRuntime;

/// Local time-zone offset at a Unix millisecond, including historical seconds.
pub fn local_time_offset(epoch: f64) -> Option<i32> {
    use chrono::TimeZone;
    if !epoch.is_finite() || epoch.abs() > 8_640_000_000_000_000.0 {
        return None;
    }
    let date = chrono::DateTime::from_timestamp_millis(epoch as i64)?;
    Some(
        chrono::Local
            .offset_from_utc_datetime(&date.naive_utc())
            .local_minus_utc()
            * 1000,
    )
}

pub struct AppContext {
    app_log: app_log::AppLog,
    plugins: Arc<plugins::Catalog>,
    probe_cache: Option<Arc<flyenv_platform::version_cache::VersionCache>>,
    root: PathBuf,
    modules: Arc<ModuleRegistry>,
    desktop_storage: desktop_storage::Readiness,
    terminal: Arc<TerminalRuntime>,
    admission: Arc<admission::Admission>,
    license: Arc<licensing::Authority>,
    preference_operations: std::sync::Mutex<()>,
    #[cfg(windows)]
    windows_privilege: Arc<windows_privilege::Access>,
    #[cfg(windows)]
    site_backup_selection: Arc<flyenv_hosts::SiteBackupSelection>,
    #[cfg(target_os = "macos")]
    legacy_preferences: settings::legacy::Import,
    #[cfg(target_os = "macos")]
    legacy_versions: version_migration::Import,
    #[cfg(target_os = "macos")]
    sources: Arc<settings::sources::Sources>,
}

impl AppContext {
    pub fn open(root: PathBuf) -> Result<Self> {
        let license = Arc::new(licensing::Authority::new(&root));
        Self::open_with_license(root, license)
    }

    fn open_with_license(root: PathBuf, license: Arc<licensing::Authority>) -> Result<Self> {
        let cache = Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.clone(),
        ));
        let terminals = Arc::default();
        let plugins = Arc::new(plugins::Catalog::open(&root));
        #[cfg(windows)]
        let windows_privilege: Arc<windows_privilege::Access> = Arc::default();
        #[cfg(windows)]
        let site_backup_selection: Arc<flyenv_hosts::SiteBackupSelection> = Arc::default();
        #[cfg(target_os = "macos")]
        let start_sites = desktop_storage::site_startup_required(&root);
        let (modules, terminal) = composition::register(
            #[cfg(target_os = "macos")]
            start_sites,
            #[cfg(windows)]
            windows_privilege.clone(),
            #[cfg(windows)]
            site_backup_selection.clone(),
            &root,
            cache.clone(),
            terminals,
            Arc::clone(&license),
            plugins.clone(),
        )?;
        // Register only factories. Convert the browser stores before any
        // factory, initial page or automatic service can read a default.
        let readiness = desktop_storage::first_open(&root, &modules.manifests());
        let mut app = Self::from_shared_registry(root, modules, terminal, license, plugins);
        app.desktop_storage = readiness;
        #[cfg(windows)]
        {
            app.windows_privilege = windows_privilege;
            app.site_backup_selection = site_backup_selection;
        }
        app.probe_cache = Some(cache);
        if let Some(env) = &app.modules.environment {
            env.prewarm();
        }
        #[cfg(target_os = "macos")]
        if start_sites {
            let _ = app.modules.get("hosts");
        }
        #[cfg(target_os = "macos")]
        if flyenv_mcp::Mcp::auto_start(&app.root).unwrap_or(false)
            && let Ok(module) = app.modules.get("mcp")
            && let Some(service) = module.service()
        {
            // A port conflict leaves the desktop usable and the service retryable.
            let _ = service.control(flyenv_module_api::service::ServiceAction::Start, None);
        }
        Ok(app)
    }

    pub fn with_registry(root: PathBuf, modules: ModuleRegistry) -> Self {
        let license = Arc::new(licensing::Authority::new(&root));
        let modules = Arc::new(modules);
        let watched = modules.clone();
        let terminal = TerminalRuntime::new(Arc::default(), move || watched.owned_services());
        let plugins = Arc::new(plugins::Catalog::new(&root));
        Self::from_shared_registry(root, modules, terminal, license, plugins)
    }

    fn from_shared_registry(
        root: PathBuf,
        modules: Arc<ModuleRegistry>,
        terminal: TerminalRuntime,
        license: Arc<licensing::Authority>,
        plugins: Arc<plugins::Catalog>,
    ) -> Self {
        Self {
            desktop_storage: Default::default(),
            app_log: app_log::AppLog::new(&root),
            plugins,
            probe_cache: None,
            root,
            terminal: Arc::new(terminal),
            admission: modules.admission.clone(),
            modules,
            license,
            preference_operations: Default::default(),
            #[cfg(windows)]
            windows_privilege: Default::default(),
            #[cfg(windows)]
            site_backup_selection: Default::default(),
            #[cfg(target_os = "macos")]
            legacy_preferences: Default::default(),
            #[cfg(target_os = "macos")]
            legacy_versions: Default::default(),
            #[cfg(target_os = "macos")]
            sources: Default::default(),
        }
    }

    /// Wait for startup detection without initiating a new detection generation.
    pub fn wait_discovery_environment(&self) -> Result<()> {
        self.admission.request(false, || {
            if let Some(environment) = &self.modules.environment {
                environment.wait_ready()?;
            }
            Ok(())
        })
    }

    pub fn request(&self, route: &str, body: &str) -> Result<String> {
        if matches!(
            route,
            "application.shutdown" | "application.modules" | "settings.get" | "terminal.closeAll"
        ) || route.ends_with("Preferences.get")
        {
            routes::parse::<serde::de::IgnoredAny>(body)?;
        }
        if route == "application.shutdown" {
            self.shutdown()?;
            return Ok("null".into());
        }
        self.admission.request(
            matches!(route, "settings.get" | "application.modules"),
            || self.dispatch(route, body),
        )
    }

    fn dispatch(&self, route: &str, body: &str) -> Result<String> {
        let (name, operation) = route
            .split_once('.')
            .ok_or_else(|| Error::new("unknown_operation", route))?;
        let id = name.strip_suffix("Preferences").unwrap_or(name);
        #[cfg(target_os = "macos")]
        if operation == "stop"
            && let Some(result) = self.plugins.stop_owned(name, |registry| {
                self.dispatch_registered(registry, name, operation, body)
            })
        {
            return result;
        }
        self.plugins.with_registry(&self.modules, id, |registry| {
            self.dispatch_registered(registry, name, operation, body)
        })
    }

    fn dispatch_registered(
        &self,
        registry: &ModuleRegistry,
        name: &str,
        operation: &str,
        body: &str,
    ) -> Result<String> {
        let _preference_operation = if name == "settings"
            && matches!(
                operation,
                "get"
                    | "patch"
                    | "save"
                    | "visibility"
                    | "setVisibility"
                    | "moduleStartup"
                    | "completeOnboarding"
                    | "previewLegacyPreferences"
                    | "applyLegacyPreferences"
                    | "cancelLegacyPreferences"
            ) {
            Some(flyenv_shared::lock(&self.preference_operations)?)
        } else {
            None
        };
        match (name, operation) {
            #[cfg(windows)]
            ("settings", "windowsSetLoginItem") => self.windows_login_item(body),
            #[cfg(windows)]
            (
                "settings",
                "windowsPrivilege"
                | "selectWindowsPrivilege"
                | "cancelWindowsPrivilege"
                | "disableWindowsHelper"
                | "windowsRecoverDataDirectory"
                | "helperCheck"
                | "helperRepair",
            ) => self.windows_privilege(operation, body),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            ("settings", "helperCheck" | "helperRepair") => {
                self.helper_check(body, operation == "helperRepair")
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            ("settings", "helperTerminal") => self.helper_terminal(body),
            ("settings", "licenseStatus") => {
                routes::parse::<licensing::Empty>(body)?;
                routes::encode(self.license.status()?)
            }
            ("settings", "activateOfflineLicense") => {
                let invalid = || Error::new("argument", "Invalid offline license submission");
                if body.len() > licensing::MAX_ACTIVATION_BODY {
                    return Err(invalid());
                }
                let activation = routes::parse(body).map_err(|_| invalid())?;
                routes::encode(self.license.activate(activation)?)
            }
            ("settings", "moduleStartup") => {
                routes::parse::<serde::de::IgnoredAny>(body)?;
                routes::encode(visibility::startup(&self.root)?)
            }
            ("settings", "completeOnboarding") => {
                routes::encode(visibility::complete(&self.root, routes::parse(body)?)?)
            }
            ("settings", "visibility") => {
                routes::parse::<serde::de::IgnoredAny>(body)?;
                routes::encode(visibility::get(&self.root)?)
            }
            ("settings", "setVisibility") => {
                routes::encode(visibility::update(&self.root, routes::parse(body)?)?)
            }
            #[cfg(target_os = "macos")]
            ("settings", "previewLegacyPreferences") => {
                let mut supported: std::collections::BTreeSet<_> = self
                    .modules
                    .manifests()
                    .into_iter()
                    .map(|module| module.type_flag.to_owned())
                    .collect();
                if supported.contains("php") {
                    supported.insert("php-fpm".into());
                }
                if let Ok(plugins) = self.plugins.visible_modules(&self.modules) {
                    supported.extend(plugins);
                }
                routes::encode(self.legacy_preferences.preview(
                    &self.root,
                    routes::parse(body)?,
                    &supported,
                )?)
            }
            #[cfg(target_os = "macos")]
            ("settings", "applyLegacyPreferences") => routes::encode(
                self.legacy_preferences
                    .apply(&self.root, routes::parse(body)?)?,
            ),
            #[cfg(target_os = "macos")]
            ("settings", "cancelLegacyPreferences") => {
                routes::encode(self.legacy_preferences.cancel(routes::parse(body)?)?)
            }
            #[cfg(target_os = "macos")]
            ("settings", "previewLegacyVersions") => {
                routes::encode(self.legacy_versions.preview(self, routes::parse(body)?)?)
            }
            #[cfg(target_os = "macos")]
            ("settings", "applyLegacyVersions") => {
                routes::encode(self.legacy_versions.apply(self, routes::parse(body)?)?)
            }
            #[cfg(target_os = "macos")]
            ("settings", "cancelLegacyVersions") => {
                routes::encode(self.legacy_versions.cancel(routes::parse(body)?)?)
            }
            ("application", "log") => {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Read {
                    cursor: Option<flyenv_module_api::files::LogCursor>,
                }
                let query: Read = routes::parse(body)?;
                routes::encode(self.app_log.read(query.cursor.as_ref())?)
            }
            ("application", "clearLog") => {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Clear {
                    id: String,
                }
                let query: Clear = routes::parse(body)?;
                routes::encode(self.app_log.clear(&query.id)?)
            }
            #[cfg(target_os = "macos")]
            ("plugins", "shortcuts") => routes::encode(self.plugins.shortcuts(
                &self.modules,
                &self.root,
                routes::parse(body)?,
            )?),
            #[cfg(target_os = "macos")]
            ("plugins", "memory") => {
                routes::encode(self.plugins.memory(&self.modules, routes::parse(body)?)?)
            }
            #[cfg(target_os = "macos")]
            ("plugins", "sources" | "market" | "installed") => {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Query {}
                routes::parse::<Query>(body)?;
                match operation {
                    "sources" => routes::encode(self.plugins.sources()?),
                    "market" => routes::encode(self.plugins.market(&self.modules)?),
                    _ => routes::encode(self.plugins.installed(&self.modules)?),
                }
            }
            #[cfg(target_os = "macos")]
            ("plugins", "addSource" | "removeSource") => routes::encode(
                self.plugins
                    .change_source(routes::parse(body)?, operation == "addSource")?,
            ),
            #[cfg(target_os = "macos")]
            ("plugins", "install" | "uninstall" | "toggle") => routes::encode(
                self.plugins
                    .change(&self.modules, &self.license, operation, body)?,
            ),
            ("plugins", "catalog") => {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Query {}
                routes::parse::<Query>(body)?;
                routes::encode(self.plugins.read(&self.modules)?)
            }
            ("application", "modules") => routes::encode(self.modules.manifests()),
            ("application", "installed") => routes::encode(
                routes::parse::<installed::InstalledQuery>(body)?
                    .run_with_plugins(registry, Some(&self.plugins))?,
            ),
            #[cfg(windows)]
            (
                "application",
                "commandEnvironment" | "setCommandPath" | "changeAlias" | "resumeWindowsCommand",
            ) => self.windows_commands(operation, body),
            #[cfg(target_os = "macos")]
            (
                "application",
                "commandEnvironment" | "setCommandPath" | "changeAlias" | "repairProfiles",
            ) => self.commands(operation, body),
            ("application", "redetectEnvironment") => {
                routes::parse::<serde::de::IgnoredAny>(body)?;
                if let Some(env) = &registry.environment {
                    env.redetect()?;
                }
                routes::encode(())
            }
            ("application", "invalidateInstallations") => {
                routes::parse::<serde::de::IgnoredAny>(body)?;
                routes::encode(registry.invalidate_lists()?)
            }
            (module, "scan")
                if !matches!(module, "settings" | "terminal" | "application")
                    && !module.ends_with("Preferences") =>
            {
                let dirs = routes::scan_dirs(body)?;
                let deadline = flyenv_platform::scan::deadline();
                let list = flyenv_platform::scan::with_deadline(deadline, || {
                    registry.installed(
                        module,
                        &dirs,
                        installed::QueryMode::Refresh,
                        &Default::default(),
                        registry.observe_environment(),
                    )
                })?;
                if let Some(error) = list.error {
                    return Err(error);
                }
                routes::encode(list.items)
            }
            (name, "configMode" | "configSetMode") => {
                let module = registry.get(name)?;
                if module.config().is_none() {
                    return Err(Error::new("unsupported_capability", "config"));
                }
                // Registered manifest identifiers select independent preferences files.
                let id = module.manifest().type_flag;
                let filename = format!("{id}-common-config.json");
                let value: bool = if operation == "configMode" {
                    routes::parse::<serde::de::IgnoredAny>(body)?;
                    flyenv_shared::preferences::read(&self.root, &filename)
                } else {
                    flyenv_shared::preferences::write(
                        &self.root,
                        &filename,
                        routes::parse::<bool>(body)?,
                    )
                }
                .map_err(|e| Error::new("preferences", e))?;
                routes::encode(value)
            }
            #[cfg(target_os = "macos")]
            ("settings", "fontFamilies") => {
                routes::parse::<settings::FontQuery>(body)?;
                let families =
                    flyenv_platform::fonts::families().map_err(|e| Error::new("fonts", e))?;
                routes::encode(settings::FontFamilies { families })
            }
            #[cfg(target_os = "macos")]
            (
                "settings",
                "brewSource" | "switchBrewSource" | "macPortsSource" | "macPortsPreview"
                | "macPortsApply" | "macPortsReport",
            ) => self.source_operation(operation, body),
            ("settings", "languages" | "language" | "get" | "save" | "patch") => {
                self.settings_operation(operation, body)
            }
            ("terminal", "catalogOpen") => {
                use flyenv_module_api::package_catalog::{
                    CatalogChange, CatalogOpen, OfficialBrew,
                };
                flyenv_platform::command::check_active()?;
                let request: CatalogOpen = routes::parse(body)?;
                let id = request.module.clone();
                let id = id.as_str();
                self.plugins.with_registry(&self.modules, id, |registry| {
                    let module = registry.get(id)?;
                    let mut spec = module
                        .package_catalog()
                        .ok_or_else(|| Error::new("unsupported_capability", "packageCatalog"))?;
                    let target = &request.target;
                    if target.action == CatalogChange::Tap
                        && let Some(&tap) =
                            module.additional_taps().iter().find(|s| **s == target.name)
                    {
                        spec.official_brew = Some(OfficialBrew { tap, families: &[] });
                    }
                    self.terminal.catalog_open(request, spec)
                })
            }
            ("terminal", op) => self.terminal.request(op, body, |id| {
                registry
                    .get(composition::terminal_owner(id))
                    .ok()?
                    .homebrew_formula()
            }),
            (group, op) if group.ends_with("Preferences") => {
                let module = registry.get(group.strip_suffix("Preferences").unwrap_or(group))?;
                let prefs = module
                    .preferences()
                    .ok_or_else(|| Error::new("unsupported_capability", name))?;
                match op {
                    "get" => routes::encode(prefs.get_preferences()?),
                    "save" | "saveChecked" => {
                        registry.with_version_preferences(module.manifest().type_flag, || {
                            let submitted = if op == "saveChecked" {
                                #[derive(serde::Deserialize)]
                                #[serde(deny_unknown_fields)]
                                struct Checked {
                                    expected: flyenv_module_api::preferences::VersionPreferences,
                                    value: flyenv_module_api::preferences::VersionPreferences,
                                }
                                let change: Checked = routes::parse(body)?;
                                if prefs.get_preferences()? != change.expected {
                                    return Err(Error::new(
                                        "conflict",
                                        "The module preferences changed. Try again.",
                                    ));
                                }
                                change.value
                            } else {
                                routes::parse(body)?
                            };
                            let value = prefs.save_preferences(submitted)?;
                            registry.preferences_saved(module.manifest().type_flag, &value.dirs)?;
                            routes::encode(value)
                        })
                    }
                    _ => Err(Error::new(
                        "unknown_operation",
                        format!("{name}.{operation}"),
                    )),
                }
            }
            ("settings" | "application", _) => Err(Error::new(
                "unknown_operation",
                format!("{name}.{operation}"),
            )),
            _ => routes::invoke(
                registry,
                &self.app_log,
                &self.terminal,
                name,
                operation,
                body,
            ),
        }
    }

    pub fn application_log_for_reveal(&self) -> Result<PathBuf> {
        self.admission.request(false, || self.app_log.reveal())
    }

    pub fn installation_directory(
        &self,
        module_id: &str,
        bin: &std::path::Path,
    ) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.plugins
                .with_registry(&self.modules, module_id, |registry| {
                    registry.installation_directory(module_id, bin)
                })
        })
    }

    pub fn service_data_directory(&self, module: &str, bin: &std::path::Path) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.modules.get(module)?.service_data_directory(bin)
        })
    }

    pub fn minio_console_credential(&self, generation: u64, secret: bool) -> Result<String> {
        self.admission.request(false, || {
            self.modules
                .get("minio")?
                .console_credential(generation, secret)
        })
    }

    pub fn picked_service_data_directory(
        &self,
        module: &str,
        bin: &std::path::Path,
        path: &std::path::Path,
    ) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.modules
                .get(module)?
                .picked_service_data_directory(bin, path)
        })
    }

    pub fn add_selected_directories(&self, module: &str, paths: &[PathBuf]) -> Result<()> {
        self.admission.request(false, || {
            self.modules.get(module)?.add_selected_directories(paths)
        })
    }

    pub fn picked_creation_directory(
        &self,
        module: &str,
        path: &std::path::Path,
    ) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.modules.get(module)?.picked_creation_directory(path)
        })
    }

    pub fn picked_project_file(
        &self,
        module: &str,
        project: &std::path::Path,
        kind: &str,
        file: &std::path::Path,
    ) -> Result<(PathBuf, String)> {
        self.admission.request(false, || {
            self.modules
                .get(module)?
                .picked_project_file(project, kind, file)
        })
    }

    pub fn selected_scan_directory(
        &self,
        module_id: &str,
        path: &std::path::Path,
    ) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.plugins
                .with_registry(&self.modules, module_id, |registry| {
                    let module = registry.get(module_id)?;
                    if module.installations().is_none() || module.preferences().is_none() {
                        return Err(Error::new("unsupported_capability", "scan directories"));
                    }
                    if !path.is_absolute() || !path.is_dir() {
                        return Err(Error::new("argument", "Choose an existing directory"));
                    }
                    Ok(path.canonicalize()?)
                })
        })
    }

    /// Resolve a log through the same module capability and file checks used to read it.
    pub fn log_file_for_reveal(&self, module_id: &str, kind: &str) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.plugins
                .with_registry(&self.modules, module_id, |registry| {
                    let module = registry.get(module_id)?;
                    let logs = module
                        .logs()
                        .ok_or_else(|| Error::new("unsupported_capability", "logs"))?;
                    logs.log_path_for_reveal(kind)
                })
        })
    }

    pub fn export_config_snapshot(&self, path: &std::path::Path, text: &str) -> Result<()> {
        self.admission.request(false, || {
            flyenv_core::files::export_config(path, &self.root, text)
        })
    }

    pub fn export_media_snapshot(&self, path: &std::path::Path, bytes: &[u8]) -> Result<()> {
        self.admission.request(false, || {
            flyenv_core::files::export_bytes(path, &self.root, bytes)
        })
    }

    /// Called only with a file returned by the native settings picker.
    pub fn import_legacy_license(&self, path: &std::path::Path) -> Result<String> {
        self.admission.request(false, || {
            routes::encode(self.license.import_selected(path)?)
        })
    }

    pub fn import_config_snapshot(&self, path: &std::path::Path) -> Result<String> {
        self.admission.request(false, || {
            #[cfg(windows)]
            return self.import_selected_document(path);
            #[cfg(not(windows))]
            flyenv_core::files::import_config(path)
        })
    }

    pub fn config_file_for_reveal(&self, module_id: &str) -> Result<PathBuf> {
        self.config_file_for_reveal_target(module_id, None)
    }

    pub fn config_file_for_reveal_target(
        &self,
        module_id: &str,
        target: Option<&str>,
    ) -> Result<PathBuf> {
        self.admission.request(false, || {
            self.plugins
                .with_registry(&self.modules, module_id, |registry| {
                    let module = registry.get(module_id)?;
                    let config = module
                        .config()
                        .ok_or_else(|| Error::new("unsupported_capability", "config"))?;
                    config.config_path_for_reveal(target.unwrap_or(""))
                })
        })
    }

    #[cfg(target_os = "macos")]
    pub fn export_memory_rules(&self, target: &std::path::Path, zh: bool) -> Result<()> {
        use std::io::Write;
        self.admission.request(false, || {
            let rules = self.plugins.memory(
                &self.modules,
                routes::parse(&serde_json::json!({"method":"rules","args":[zh]}).to_string())?,
            )?;
            let mut file = tempfile::NamedTempFile::new_in(
                target
                    .parent()
                    .ok_or_else(|| Error::new("memory", "Invalid export directory"))?,
            )?;
            file.write_all(
                rules
                    .as_str()
                    .ok_or_else(|| Error::new("memory", "Missing rules"))?
                    .as_bytes(),
            )?;
            file.as_file().sync_all()?;
            file.persist(target).map_err(|e| e.error)?;
            Ok(())
        })
    }
    pub fn shutdown(&self) -> Result<()> {
        let modules = self.modules.clone();
        let terminal = self.terminal.clone();
        let active_terminals = terminal.clone();
        #[cfg(target_os = "macos")]
        let sources = Arc::clone(&self.sources);
        #[cfg(target_os = "macos")]
        let ingress = modules.clone();
        #[cfg(target_os = "macos")]
        let service_plugins = self.plugins.clone();
        #[cfg(target_os = "macos")]
        let workers = self.plugins.workers();
        #[cfg(target_os = "macos")]
        let pending_workers = workers.clone();
        let cache = self.probe_cache.clone();
        self.admission.shutdown(
            std::time::Duration::from_secs(30),
            move || {
                #[cfg(target_os = "macos")]
                composition::stop_ingress(&ingress);
                #[cfg(target_os = "macos")]
                if let Err(e) = pending_workers.close_all() {
                    tracing::warn!("Plugin shutdown: {e}");
                }
                // Closing the PTY releases an admitted writer blocked on its child.
                if let Err(error) = active_terminals.shutdown() {
                    tracing::warn!("Interrupting terminal input: {error}");
                }
            },
            move || {
                #[cfg(target_os = "macos")]
                composition::stop_ingress(&modules);
                let module_result = modules.shutdown();
                let terminal_result = terminal.shutdown();
                #[cfg(target_os = "macos")]
                if terminal_result.is_ok() {
                    sources.release_previews();
                }
                if let Some(env) = &modules.environment {
                    env.close();
                }
                if let Some(cache) = cache
                    && let Err(error) = cache.flush()
                {
                    tracing::warn!("Version cache flush: {error}");
                }
                let result = module_result.and(terminal_result);
                #[cfg(target_os = "macos")]
                let result = result
                    .and(service_plugins.shutdown_services())
                    .and(workers.close_all());
                result
            },
        )
    }
}

impl Drop for AppContext {
    fn drop(&mut self) {
        if let Err(error) = self.shutdown() {
            tracing::warn!("Application shutdown: {error}");
        }
    }
}
