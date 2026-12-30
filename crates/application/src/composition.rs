#[cfg(target_os = "macos")]
pub(crate) mod desktop_environment;
#[cfg(target_os = "macos")]
mod mcp;
#[cfg(any(unix, windows))]
mod tomcat;
#[cfg(windows)]
mod windows_projects;

#[cfg(target_os = "macos")]
pub(crate) fn stop_ingress(modules: &ModuleRegistry) {
    if let Some(module) = modules.loaded(flyenv_mcp::MANIFEST.type_flag)
        && let Err(error) = module.shutdown()
    {
        tracing::warn!("Interrupting MCP: {error}");
    }
}
#[cfg(target_os = "macos")]
mod mkcert;
use crate::registry::ModuleRegistry;
use flyenv_hosts::Sites;
use flyenv_nginx::{MANIFEST, NginxModule};
use flyenv_shared::{Error, Result, lock};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
};

/// A passive startup receipt must not open a dormant provider. Both cold
/// and loaded calls use the provider's usual argument and result types.
#[cfg(target_os = "macos")]
pub(super) fn dormant_receipt(
    registry: &ModuleRegistry,
    name: &str,
    operation: &str,
) -> Option<flyenv_module_api::module::ModuleOperation<'static>> {
    (name == flyenv_hosts::MANIFEST.type_flag
        && operation == "ext.syncSiteHosts"
        && registry.dormant(name))
    .then(|| flyenv_hosts::HostModule::startup_receipt(None))
}

// Read only owners the application already holds. A headless launch (MCP)
// need not have a UI controller, and looking up a cold module initializes it.
#[cfg(unix)]
fn site_services(registry: &ModuleRegistry, first: bool) -> Result<flyenv_hosts::SiteServices> {
    use flyenv_module_api::service::Phase;
    let mut result = flyenv_hosts::SiteServices {
        first_site_ready: first,
        tomcat_running: false,
    };
    for id in ["tomcat", "nginx", "apache", "caddy", "frankenphp"] {
        if let Some(module) = registry.loaded(id)
            && let Some(service) = module.service()
        {
            for status in service.owned_statuses()? {
                if id == "tomcat" && status.state == Phase::Running {
                    result.tomcat_running = true;
                }
                if status.pid.is_some()
                    || matches!(
                        status.state,
                        Phase::Starting | Phase::Running | Phase::Stopping
                    )
                {
                    result.first_site_ready = false;
                }
            }
        }
        if !result.first_site_ready {
            break;
        }
    }
    Ok(result)
}

#[cfg(unix)]
mod site_restarts;

pub(crate) fn register(
    #[cfg(target_os = "macos")] start_sites: bool,
    #[cfg(windows)] windows_access: Arc<crate::windows_privilege::Access>,
    #[cfg(windows)] site_backup_selection: Arc<flyenv_hosts::SiteBackupSelection>,
    root: &Path,
    cache: Arc<flyenv_platform::version_cache::VersionCache>,
    terminals: Arc<flyenv_terminal::TerminalManager>,
    license: Arc<crate::licensing::Authority>,
    plugins: Arc<crate::plugins::Catalog>,
) -> Result<(Arc<ModuleRegistry>, crate::terminal::TerminalRuntime)> {
    let shared = Arc::new(std::sync::OnceLock::<std::sync::Weak<ModuleRegistry>>::new());
    let watched = shared.clone();
    let terminal = crate::terminal::TerminalRuntime::new(terminals.clone(), move || {
        watched
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| Error::new("closing", "Module registry is closing"))?
            .owned_services()
    });
    let node_registry = shared.clone();
    let environment = Arc::new(flyenv_platform::discovery_env::DiscoveryEnvironment::default());
    let mut registry = ModuleRegistry::with_environment(Arc::clone(&environment));
    #[cfg(any(unix, windows))]
    let tomcat_license = Arc::clone(&license);
    let site_license = Arc::clone(&license);
    let project_license = Arc::clone(&license);
    let project_entitlement: flyenv_core::language_projects::ProjectEntitlement =
        Arc::new(move || project_license.active());
    let groups_root = root.to_owned();
    let groups_license = Arc::clone(&license);
    registry.register(flyenv_startup_group::MANIFEST, move || {
        let license = Arc::clone(&groups_license);
        let module = flyenv_startup_group::StartupGroups::new(&groups_root)?
            .with_entitlement(move || license.active());
        Ok(Arc::new(module))
    })?;
    #[cfg(target_os = "macos")]
    let tunnel_license = license.clone();
    let cron_root = root.to_owned();
    let image_license = Arc::clone(&license);
    registry.register(flyenv_cron::MANIFEST, move || {
        let license = Arc::clone(&license);
        let module = flyenv_cron::Cron::new(&cron_root)?.with_entitlement(move || license.active());
        Ok(Arc::new(module))
    })?;
    #[cfg(windows)]
    let project_shell = crate::windows_privilege::shell_access(root, windows_access.clone());
    #[cfg(windows)]
    let tomcat_files = crate::windows_privilege::tomcat_access(root, windows_access.clone());
    #[cfg(windows)]
    let php_files = crate::windows_privilege::php_access(root, windows_access.clone());
    #[cfg(windows)]
    windows_projects::register(
        &mut registry,
        root,
        &cache,
        &project_entitlement,
        &project_shell,
        php_files,
    )?;
    #[cfg(windows)]
    let windows_site = Arc::new(flyenv_hosts::WindowsSiteTrust::new(
        crate::windows_privilege::certificate_access(root, windows_access.clone()),
    ));
    #[cfg(windows)]
    let tomcat_trust = windows_site.clone();
    #[cfg(windows)]
    let windows_hosts = crate::windows_privilege::hosts_access(root, windows_access.clone());
    #[cfg(windows)]
    let selected_preview = crate::windows_privilege::preview_access(root, windows_access.clone());
    #[cfg(windows)]
    let path_writer =
        crate::windows_privilege::path_access(root, windows_access, environment.clone());
    let tools_root = root.to_owned();
    let tools_terminals = terminal.terminals.clone();
    registry.register(flyenv_tools::MANIFEST, move || {
        let license = Arc::clone(&image_license);
        let tools = flyenv_tools::Tools::new(&tools_root)?
            .with_terminals(tools_terminals.clone())
            .with_image_entitlement(move || license.active());
        #[cfg(windows)]
        let tools = tools
            .with_windows_path(path_writer.clone())
            .with_preview_destination(selected_preview.clone());
        Ok(Arc::new(tools))
    })?;
    let nginx_environment = Arc::clone(&environment);
    let directory = root.to_owned();
    let nginx_cache = Arc::clone(&cache);
    let site_store = Arc::new(Mutex::new(None));
    let nginx_instance = Arc::new(Mutex::new(None::<Weak<NginxModule>>));
    #[cfg(target_os = "macos")]
    let php_nginx = nginx_instance.clone();
    let source_store = site_store.clone();
    let source_registry = shared.clone();
    let slot = nginx_instance.clone();
    registry.register(MANIFEST, move || {
        // A cold PHP include write may temporarily own the same directory lease.
        let mut slot = lock(&slot)?;
        let root = directory.clone();
        let sites = source_store.clone();
        let registry = source_registry.clone();
        let module = Arc::new(
            NginxModule::with_discovery(
                directory.clone(),
                Arc::clone(&nginx_cache),
                Arc::clone(&nginx_environment),
            )?
            .with_sites(Arc::new(move |imported| {
                let path = flyenv_hosts::registry_path(&root)?;
                if !path.is_symlink() && !path.try_exists()? {
                    return Ok(None);
                }
                let registered = open_sites(&sites, &root)?;
                let list = registered.for_nginx(imported)?;
                let logs = (!list.items.is_empty())
                    .then(|| registered.nginx_site_logs())
                    .transpose()?;
                let rendered = flyenv_hosts::render_nginx(&list, logs.as_deref(), |bin| {
                    let registry = registry
                        .get()
                        .and_then(Weak::upgrade)
                        .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                    php_site_socket(&registry, bin)
                });
                Ok(Some(flyenv_nginx::SiteConfiguration {
                    content: rendered.text,
                    warnings: rendered.warnings,
                    ports: rendered.ports,
                }))
            })),
        );
        *slot = Some(Arc::downgrade(&module));
        Ok(module)
    })?;
    #[cfg(unix)]
    let apache_instance = Arc::new(Mutex::new(None::<Weak<flyenv_apache::ApacheModule>>));
    #[cfg(unix)]
    let apache_hosts = apache_instance.clone();
    #[cfg(unix)]
    let apache_store = site_store.clone();
    #[cfg(unix)]
    let caddy_family = [
        (
            flyenv_hosts::CaddyEngine::Caddy,
            flyenv_caddy::MANIFEST,
            Arc::new(Mutex::new(None::<Weak<flyenv_caddy::CaddyModule>>)),
        ),
        (
            flyenv_hosts::CaddyEngine::FrankenPhp,
            flyenv_caddy::frankenphp::MANIFEST,
            Arc::new(Mutex::new(None)),
        ),
    ];
    #[cfg(unix)]
    let caddy_hosts = caddy_family.clone();
    #[cfg(unix)]
    let caddy_store = site_store.clone();
    let hosts_root = root.to_owned();
    let hosts_registry = shared.clone();
    #[cfg(target_os = "macos")]
    let host_slot = Arc::new(Mutex::new(None::<Weak<flyenv_hosts::HostModule>>));
    #[cfg(target_os = "macos")]
    {
        let slot = host_slot.clone();
        let modules = shared.clone();
        let hosts = move || {
            let closing = || Error::new("closing", "Sites are unavailable");
            let registry = modules.get().and_then(Weak::upgrade).ok_or_else(closing)?;
            registry.get(flyenv_hosts::MANIFEST.type_flag)?;
            lock(&slot)?
                .as_ref()
                .and_then(Weak::upgrade)
                .ok_or_else(closing)
        };
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        let terminals = terminals.clone();
        registry.register(flyenv_mkcert::MANIFEST, move || {
            let read = hosts.clone();
            let write = hosts.clone();
            let source = directory.canonicalize()?;
            let dest = source.clone();
            Ok(Arc::new(flyenv_mkcert::MkCertModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                terminals.clone(),
                Arc::new(move || {
                    Ok(read()?
                        .sites()?
                        .items
                        .iter()
                        .map(|site| mkcert::target(&source, site))
                        .collect())
                }),
                Arc::new(move |site| mkcert::enable(&dest, write()?.as_ref(), site)),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    let dns_sites = site_store.clone();
    #[cfg(any(unix, windows))]
    let tomcat_store = site_store.clone();
    registry.register(flyenv_hosts::MANIFEST, move || {
        let sites = open_sites(&site_store, &hosts_root)?;
        let nginx = nginx_instance.clone();
        #[cfg(unix)]
        let apache = apache_hosts.clone();
        #[cfg(unix)]
        let registered = sites.clone();
        #[cfg(unix)]
        let apache_directory = hosts_root.join("apache");
        #[cfg(unix)]
        let caddy = caddy_hosts.clone();
        #[cfg(unix)]
        let binding_owners = caddy_hosts.clone();
        let modules = hosts_registry.clone();
        let entitlement = site_license.clone();
        let host_module = flyenv_hosts::HostModule::new(
            sites,
            Arc::new(move |action| {
                let modules = modules
                    .get()
                    .and_then(Weak::upgrade)
                    .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                let nginx_result = (|| {
                    let _server = modules.get("nginx")?;
                    let server = lock(&nginx)?
                        .as_ref()
                        .and_then(Weak::upgrade)
                        .ok_or_else(|| Error::new("siteServer", "Nginx is unavailable"))?;
                    modules.with_service_control("nginx", || {
                        let mut applied = modules.with_restart(|| server.apply_sites())?;
                        #[cfg(unix)]
                        if let Err(e) = registered.retire_nginx_logs() {
                            applied.0.push(format!("Nginx site logs: {}", e.message));
                        }
                        Ok(applied)
                    })
                })();
                #[cfg(not(unix))]
                {
                    let _ = action;
                    return nginx_result;
                }
                #[cfg(unix)]
                {
                    let mut restarts =
                        site_restarts::SiteRestarts::new(&modules, action, nginx_result.is_err());
                    let old_apache = lock(&apache)?.as_ref().and_then(Weak::upgrade);
                    let needed = registered.list()?.items.iter().any(|row| {
                        !row.legacy_review
                            && (row.draft.apache_port.unwrap_or(0) > 0
                                || (row.draft.use_ssl
                                    && row.draft.apache_https_port.unwrap_or(0) > 0))
                    });
                    let pending =
                        registered.pending_log_removals(flyenv_hosts::SiteLogOwner::Apache);
                    let apache_result = (|| {
                        let pending = pending?;
                        if !needed && old_apache.is_none() && pending.is_empty() {
                            return Ok((Vec::new(), false));
                        }
                        if !needed
                            && old_apache.is_none()
                            && !apache_directory.is_symlink()
                            && !apache_directory.try_exists()?
                        {
                            registered.finish_log_removals(
                                flyenv_hosts::SiteLogOwner::Apache,
                                &pending,
                            )?;
                            return Ok((Vec::new(), false));
                        }
                        let _owner = modules.get("apache")?;
                        let server = lock(&apache)?
                            .as_ref()
                            .and_then(Weak::upgrade)
                            .ok_or_else(|| Error::new("siteServer", "Apache is unavailable"))?;
                        let owner = Arc::clone(&server);
                        let result = restarts.apply(
                            "apache",
                            "Apache",
                            &*server,
                            |state, unchanged| server.apply_sites(state, unchanged),
                            move |state| owner.restart_site_owner(state),
                        )?;
                        server.remove_retired_site_logs(&pending)?;
                        registered
                            .finish_log_removals(flyenv_hosts::SiteLogOwner::Apache, &pending)?;
                        Ok(result)
                    })();
                    let mut results = vec![("Nginx", nginx_result), ("Apache", apache_result)];
                    let catalog = registered.list();
                    for (engine, manifest, instance) in &caddy {
                        let result =
                            (|| {
                                let active = lock(instance)?.as_ref().and_then(Weak::upgrade);
                                let needed =
                                    catalog.as_ref().map_err(Clone::clone)?.items.iter().any(
                                        |row| {
                                            !row.legacy_review
                                                && (engine.http_port(&row.draft)
                                                    >= flyenv_hosts::MIN_WEB_PORT
                                                    || engine.https_port(&row.draft)
                                                        >= flyenv_hosts::MIN_WEB_PORT)
                                        },
                                    );
                                let pending =
                                    registered.pending_log_removals(engine.log_owner())?;
                                if !needed && active.is_none() && pending.is_empty() {
                                    return Ok((Vec::new(), false));
                                }
                                let _owner = modules.get(manifest.type_flag)?;
                                let server = lock(instance)?
                                    .as_ref()
                                    .and_then(Weak::upgrade)
                                    .ok_or_else(|| {
                                        Error::new(
                                            "siteServer",
                                            format!("{} is unavailable", engine.label()),
                                        )
                                    })?;
                                let owner = Arc::clone(&server);
                                let result = restarts.apply(
                                    manifest.type_flag,
                                    engine.label(),
                                    &*server,
                                    |state, unchanged| server.apply_sites(state, unchanged),
                                    move |state| owner.restart_site_owner(state),
                                )?;
                                server.remove_retired_site_logs(&pending)?;
                                registered.finish_log_removals(engine.log_owner(), &pending)?;
                                Ok(result)
                            })();
                        results.push((engine.label(), result));
                    }
                    let mut warnings = Vec::new();
                    let mut staged = false;
                    for (engine, result) in results {
                        match result {
                            Ok((messages, pending)) => {
                                staged |= pending;
                                warnings
                                    .extend(messages.into_iter().map(|s| format!("{engine}: {s}")));
                            }
                            Err(error) => warnings.push(format!("{engine}: {}", error.message)),
                        }
                    }
                    restarts.finish(&mut warnings);
                    Ok((warnings, staged))
                }
            }),
        )
        .with_entitlement(move || entitlement.active());
        #[cfg(unix)]
        let host_module = {
            let source = hosts_registry.clone();
            host_module.with_php_versions(move || {
                use crate::installed::ListStatus;
                // Match an exact executable in the last verified scan, even
                // when that scan used explicit directories. Neither rendering
                // nor exporting may execute a binary from a registration.
                let registry = source.get()?.upgrade()?;
                #[cfg(target_os = "macos")]
                let list = registry.cached_list("php").ok()?;
                #[cfg(not(target_os = "macos"))]
                let list =
                    php_site_installations(&registry, crate::installed::QueryMode::Cached).ok()?;
                (list.state == ListStatus::Ready).then_some(list.items)
            })
        };
        #[cfg(target_os = "macos")]
        let host_module = {
            let app_root = hosts_root.clone();
            let owners = hosts_registry.clone();
            host_module
                .with_site_services(move |first| {
                    let registry = owners
                        .get()
                        .and_then(Weak::upgrade)
                        .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                    site_services(&registry, first)
                })
                .with_legacy_backup(Arc::new(move |path| {
                    crate::legacy_site_backup::read(&app_root, path)
                }))
        };
        #[cfg(unix)]
        let host_module = host_module.with_bindings(Arc::new(move || {
            let mut bindings = Vec::new();
            for (engine, _, slot) in &binding_owners {
                let owner = lock(slot)?.as_ref().and_then(Weak::upgrade);
                if let Some(owner) = owner {
                    for binding in owner.active_site_bindings()? {
                        bindings.push(flyenv_hosts::SiteBinding {
                            engine: *engine,
                            protocol: if binding.https {
                                flyenv_hosts::SiteProtocol::Https
                            } else {
                                flyenv_hosts::SiteProtocol::Http
                            },
                            id: binding.id,
                            name: binding.name,
                            port: binding.port,
                        });
                    }
                }
            }
            Ok(bindings)
        }));
        #[cfg(windows)]
        let host_module = {
            let app_root = hosts_root.clone();
            host_module.with_legacy_backup(
                Arc::new(move |path| crate::legacy_site_backup::read(&app_root, path)),
                site_backup_selection.clone(),
            )
        };
        #[cfg(windows)]
        let host_module = host_module.with_windows_site_authorization(windows_site.clone());
        #[cfg(windows)]
        let host_module = match windows_hosts.clone() {
            Some(authorize) => host_module.with_windows_authorization(authorize),
            None => host_module,
        };
        #[cfg(target_os = "macos")]
        if start_sites {
            host_module.synchronize_at_startup();
        }
        let host_module = Arc::new(host_module);
        #[cfg(target_os = "macos")]
        {
            *lock(&host_slot)? = Some(Arc::downgrade(&host_module));
        }
        Ok(host_module)
    })?;
    let directory = root.to_owned();
    #[cfg(target_os = "macos")]
    let php_terminals = Arc::clone(&terminals);
    #[cfg(target_os = "macos")]
    let python_terminals = Arc::clone(&terminals);
    #[cfg(target_os = "macos")]
    let scaffold_check: flyenv_core::language_projects::VerifySelection = {
        let registry = Arc::clone(&shared);
        Arc::new(move |id, bin| {
            registry
                .get()
                .and_then(Weak::upgrade)
                .ok_or_else(|| Error::new("closing", "Module registry is closing"))?
                .command_item(id, bin)
                .map(|_| ())
        })
    };
    #[cfg(target_os = "macos")]
    let node_check = Arc::clone(&scaffold_check);
    #[cfg(target_os = "macos")]
    let python_check = Arc::clone(&scaffold_check);
    let go_terminals = Arc::clone(&terminals);
    let sdkman_terminals = Arc::clone(&terminals);
    #[cfg(target_os = "macos")]
    let git_terminals = Arc::clone(&terminals);
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let terminals = terminals.clone();
        registry.register(flyenv_n8n::MANIFEST, move || {
            Ok(Arc::new(flyenv_n8n::N8n::new(
                &directory,
                cache.clone(),
                terminals.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    let ai_search = Arc::new(flyenv_ai_cli::SearchPath::default());
    #[cfg(target_os = "macos")]
    for client in flyenv_ai_cli::CLIENTS {
        let search = ai_search.clone();
        let directory = root.to_owned();
        let cache = cache.clone();
        let terminals = terminals.clone();
        registry.register(client.manifest(), move || {
            Ok(Arc::new(flyenv_ai_cli::AiCli::new(
                client,
                search.clone(),
                &directory,
                cache.clone(),
                terminals.clone(),
            )))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let terminals = terminals.clone();
        registry.register(flyenv_podman::MANIFEST, move || {
            Ok(Arc::new(flyenv_podman::Podman::new(
                &directory,
                cache.clone(),
                terminals.clone(),
            )))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let ai_search = ai_search.clone();
        let cache = cache.clone();
        let terminals = terminals.clone();
        registry.register(flyenv_ai_cli::openclaw::MANIFEST, move || {
            Ok(Arc::new(flyenv_ai_cli::openclaw::OpenClaw::new(
                &directory,
                ai_search.clone(),
                cache.clone(),
                terminals.clone(),
            )))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let terminals = terminals.clone();
        registry.register(flyenv_ai_cli::hermes::MANIFEST, move || {
            Ok(Arc::new(flyenv_ai_cli::hermes::Hermes::new(
                &directory,
                ai_search.clone(),
                cache.clone(),
                terminals.clone(),
            )))
        })?;
    }
    #[cfg(windows)]
    let node_shell = project_shell.clone();
    let node_entitlement = Arc::clone(&project_entitlement);
    let node_cache = Arc::clone(&cache);
    let node_environment = Arc::clone(&environment);
    registry.register_with_scan_environment(
        flyenv_node::MANIFEST,
        flyenv_node::SCAN_ENVIRONMENT,
        move || {
            let module = flyenv_node::NodeModule::with_discovery(
                &directory,
                Arc::clone(&node_cache),
                Arc::clone(&node_environment),
                Arc::clone(&terminals),
                Arc::clone(&node_entitlement),
            )?;
            #[cfg(target_os = "macos")]
            let module = module.with_scaffold_verifier(Arc::clone(&node_check));
            #[cfg(windows)]
            let module = module.with_windows_shell(node_shell.clone());
            Ok(Arc::new(module))
        },
    )?;
    #[cfg(unix)]
    {
        let apache_root = root.to_owned();
        let apache_cache = Arc::clone(&cache);
        let apache_env = Arc::clone(&environment);
        let site_registry = shared.clone();
        registry.register(flyenv_apache::MANIFEST, move || {
            let root = apache_root.clone();
            let sites = apache_store.clone();
            let source_registry = site_registry.clone();
            let module = Arc::new(
                flyenv_apache::ApacheModule::new(
                    &apache_root,
                    Arc::clone(&apache_cache),
                    Arc::clone(&apache_env),
                )?
                .with_sites(Arc::new(move |logs| {
                    let path = flyenv_hosts::registry_path(&root)?;
                    if !path.is_symlink() && !path.try_exists()? {
                        return Ok(Default::default());
                    }
                    let list = open_sites(&sites, &root)?
                        .for_web_server(flyenv_hosts::VhostEngine::Apache, |_| false)?;
                    let rendered = flyenv_hosts::render_apache(&list, logs, |bin| {
                        let registry = source_registry
                            .get()
                            .and_then(Weak::upgrade)
                            .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                        php_site_socket(&registry, bin)
                    })?;
                    Ok(flyenv_apache::SiteConfiguration {
                        content: rendered.content,
                        listeners: rendered.listeners,
                        ids: rendered.ids,
                        certificates: rendered.certificates,
                        fastcgi: rendered.fastcgi,
                        proxy_http: rendered.proxy_http,
                        proxy_tls: rendered.proxy_tls,
                        warnings: rendered.warnings,
                    })
                })),
            );
            *lock(&apache_instance)? = Some(Arc::downgrade(&module));
            Ok(module)
        })?;
        for (engine, manifest, instance) in caddy_family {
            let root = root.to_owned();
            let cache = cache.clone();
            let environment = environment.clone();
            let store = caddy_store.clone();
            let modules = shared.clone();
            registry.register(manifest, move || {
                let native = match engine {
                    flyenv_hosts::CaddyEngine::Caddy => {
                        let owners = modules.clone();
                        let sites = store.clone();
                        let data = root.clone();
                        flyenv_caddy::CaddyModule::new(&root, cache.clone(), environment.clone())?
                            .with_first_site_check(Arc::new(move |revision| {
                                let registry =
                                    owners.get().and_then(Weak::upgrade).ok_or_else(|| {
                                        Error::new("closing", "Module registry is closing")
                                    })?;
                                if !site_services(&registry, true)?.first_site_ready {
                                    return Ok(false);
                                }
                                open_sites(&sites, &data)?.only_site_at(revision)
                            }))
                    }
                    flyenv_hosts::CaddyEngine::FrankenPhp => {
                        let directory = root.clone();
                        flyenv_caddy::frankenphp::new(&root, cache.clone(), environment.clone())?
                            .with_language(move || {
                                crate::settings::get(&directory)
                                    .is_ok_and(|settings| settings.is_chinese())
                            })
                    }
                };
                let root = root.clone();
                let store = store.clone();
                let modules = modules.clone();
                let native = Arc::new(native.with_sites(Arc::new(move |logs, imported| {
                    let path = flyenv_hosts::registry_path(&root)?;
                    if !path.is_symlink() && !path.try_exists()? {
                        return Ok(flyenv_caddy::SiteConfiguration::default());
                    }
                    let sites = open_sites(&store, &root)?
                        .for_web_server(engine.vhost_engine(), |id| imported.contains(id))?;
                    let rendered = flyenv_hosts::render_caddy(&sites, engine, logs, |bin| {
                        let registry = modules
                            .get()
                            .and_then(Weak::upgrade)
                            .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                        php_site_socket(&registry, bin)
                    })?;
                    Ok(flyenv_caddy::SiteConfiguration {
                        content: rendered.content,
                        http_bindings: rendered.http_bindings,
                        tls: rendered.tls,
                        warnings: rendered.warnings,
                    })
                })));
                *lock(&instance)? = Some(Arc::downgrade(&native));
                Ok(native)
            })?;
        }
        let pg_registry = shared.clone();
        let pg_root = root.to_owned();
        let pg_cache = cache.clone();
        let pg_env = environment.clone();
        let pg_terminals = terminal.terminals.clone();
        registry.register(flyenv_postgresql::MANIFEST, move || {
            let registry = pg_registry.clone();
            Ok(Arc::new(
                flyenv_postgresql::PostgresModule::new(&pg_root, pg_cache.clone(), pg_env.clone())?
                    .with_terminals(pg_terminals.clone())
                    .with_pgadmin_python(Arc::new(move || {
                        let registry = registry
                            .get()
                            .and_then(Weak::upgrade)
                            .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                        resolve_pgadmin_python(&registry)
                    })),
            ))
        })?;
        let php_root = root.to_owned();
        let php_cache = Arc::clone(&cache);
        let php_env = Arc::clone(&environment);
        #[cfg(target_os = "macos")]
        let php_entitlement = Arc::clone(&project_entitlement);
        #[cfg(target_os = "macos")]
        let composer_registry = Arc::clone(&shared);
        registry.register(flyenv_php::MANIFEST, move || {
            let module = flyenv_php::PhpModule::with_entitlement(
                &php_root,
                Arc::clone(&php_cache),
                Arc::clone(&php_env),
                #[cfg(target_os = "macos")]
                Arc::clone(&php_entitlement),
            )?;
            #[cfg(target_os = "macos")]
            let module = {
                let registry = Arc::clone(&composer_registry);
                let nginx = php_nginx.clone();
                let profile = php_root.clone();
                module
                    .with_nginx_include(move |socket| {
                        let server = lock(&nginx)?;
                        match server.as_ref().and_then(Weak::upgrade) {
                            Some(server) => server.publish_php_include(socket),
                            None => NginxModule::publish_php_include_in_profile(&profile, socket),
                        }
                    })
                    .with_creation(Arc::clone(&php_terminals), move |bin| {
                        let registry = registry
                            .get()
                            .and_then(Weak::upgrade)
                            .ok_or_else(|| Error::new("closing", "Module registry is closing"))?;
                        registry.command_item("composer", bin).map(|_| ())
                    })
            };
            Ok(Arc::new(module))
        })?;
    }
    #[cfg(unix)]
    for family in [
        flyenv_mysql_family::Family::Mysql,
        flyenv_mysql_family::Family::Mariadb,
    ] {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(family.manifest(), move || {
            Ok(Arc::new(flyenv_mysql_family::SqlModule::new(
                family,
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(any(unix, windows))]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_tomcat::MANIFEST, move || {
            let sites = tomcat_store.clone();
            let root = directory.clone();
            let module = flyenv_tomcat::TomcatModule::new(
                &directory,
                Arc::clone(&cache),
                Arc::clone(&environment),
            )?;
            let module = module.with_sites(Arc::new(tomcat::TomcatSites {
                root,
                sites,
                license: tomcat_license.clone(),
                #[cfg(windows)]
                trust: tomcat_trust.clone(),
            }));
            #[cfg(windows)]
            return Ok(module.with_file_access(tomcat_files.clone()));
            #[cfg(unix)]
            Ok(Arc::new(module))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_elasticsearch::MANIFEST, move || {
            Ok(Arc::new(flyenv_elasticsearch::ElasticsearchModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_meilisearch::MANIFEST, move || {
            Ok(Arc::new(flyenv_meilisearch::MeilisearchModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_memcached::MANIFEST, move || {
            Ok(Arc::new(flyenv_memcached::MemcachedModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_rabbitmq::MANIFEST, move || {
            Ok(Arc::new(flyenv_rabbitmq::RabbitMQModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_typesense::MANIFEST, move || {
            Ok(Arc::new(flyenv_typesense::TypesenseModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_clickhouse::MANIFEST, move || {
            Ok(Arc::new(flyenv_clickhouse::ClickHouseModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        let java_registry = shared.clone();
        let query_java = Arc::new(move |mode| {
            let registry = java_registry
                .get()
                .and_then(Weak::upgrade)
                .ok_or_else(|| Error::new("closing", "Java installation registry is closing"))?;
            let java = registry.get("java")?;
            let dirs = java
                .preferences()
                .map(|provider| provider.get_preferences())
                .transpose()?
                .map(|preferences| preferences.dirs)
                .unwrap_or_default();
            let list = registry.installed(
                "java",
                &dirs,
                mode,
                &Default::default(),
                registry.observe_environment(),
            )?;
            if let Some(error) = list.error {
                return Err(error);
            }
            Ok(list.items.to_vec())
        });
        let kafka_java = query_java.clone();
        plugins.configure_plugin_services(
            cache.clone(),
            environment.clone(),
            Arc::new(move |query| {
                kafka_java(match query {
                    flyenv_kafka::JavaQuery::Load => crate::installed::QueryMode::Load,
                    flyenv_kafka::JavaQuery::Refresh => crate::installed::QueryMode::Refresh,
                })
            }),
        )?;
        let java = Arc::new(move |query| {
            query_java(match query {
                flyenv_neo4j::JavaQuery::Load => crate::installed::QueryMode::Load,
                flyenv_neo4j::JavaQuery::Refresh => crate::installed::QueryMode::Refresh,
            })
        });
        registry.register(flyenv_neo4j::MANIFEST, move || {
            Ok(Arc::new(flyenv_neo4j::Neo4jModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                java.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_cliproxyapi::MANIFEST, move || {
            let settings_dir = directory.clone();
            Ok(Arc::new(flyenv_cliproxyapi::CliProxyApiModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                Arc::new(move || {
                    crate::settings::get(&settings_dir)
                        .map(|settings| settings.is_chinese())
                        .map_err(|e| Error::new("settings", e))
                }),
            )?))
        })?;
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_numa::MANIFEST, move || {
            Ok(Arc::new(flyenv_numa::NumaModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                crate::settings::get(&directory)
                    .map_err(|e| Error::new("settings", e))?
                    .is_chinese(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        let model_terminals = Arc::clone(&terminal.terminals);
        registry.register(flyenv_ollama::MANIFEST, move || {
            Ok(Arc::new(flyenv_ollama::OllamaModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                model_terminals.clone(),
            )?))
        })?;
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_pure_ftpd::MANIFEST, move || {
            Ok(Arc::new(flyenv_pure_ftpd::PureFtpd::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        let ftp_root = root.to_owned();
        registry.register(flyenv_ftp_srv::MANIFEST, move || {
            Ok(Arc::new(flyenv_ftp_srv::FtpSrv::new(&ftp_root)?))
        })?;
        let provider = Arc::new(Mutex::new(None));
        let shared_client = provider.clone();
        registry.register(flyenv_cloudflared::MANIFEST, move || {
            let client = Arc::new(flyenv_cloudflared::CloudflaredModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?);
            *lock(&provider)? = Some(Arc::downgrade(&client));
            Ok(client)
        })?;
        let directory = root.to_owned();
        let coordinator = terminal.packages.clone();
        let manager = terminal.terminals.clone();
        registry.register(flyenv_cloudflare_tunnel::MANIFEST, move || {
            let coordinator = coordinator.clone();
            let manager = manager.clone();
            let license = tunnel_license.clone();
            let provider = shared_client.clone();
            let client: flyenv_cloudflare_tunnel::Client = Arc::new(move |path| {
                let module = lock(&provider)?
                    .as_ref()
                    .and_then(Weak::upgrade)
                    .ok_or_else(|| {
                        Error::new("selection", "Refresh Cloudflared installations first")
                    })?;
                let reserved = coordinator.reserve_client(&manager, path)?;
                let lease = module.lease(path)?;
                Ok(Box::new(move || {
                    let _reservation = &reserved;
                    lease.validate()
                }))
            });
            Ok(Arc::new(flyenv_cloudflare_tunnel::Tunnels::new(
                &directory,
                client,
                Arc::new(move || license.active()),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_zincsearch::MANIFEST, move || {
            Ok(Arc::new(flyenv_zincsearch::ZincSearchModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_rustfs::MANIFEST, move || {
            Ok(Arc::new(flyenv_rustfs::RustFsModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let dns_directory = directory.clone();
        registry.register(flyenv_dns::MANIFEST, move || {
            let root = dns_directory.clone();
            let chinese = crate::settings::get(&root)
                .map_err(|e| Error::new("settings", e))?
                .is_chinese();
            let store = dns_sites.clone();
            let snapshot = Mutex::new(None);
            let names: flyenv_dns::Sites = Arc::new(move || {
                let mut cache = lock(&snapshot)?;
                let source = flyenv_hosts::registry_path(&root)?;
                let hosts = source
                    .parent()
                    .ok_or_else(|| Error::new("path", "Missing site directory"))?;
                if !source.is_symlink() && !source.try_exists()? {
                    *cache = None;
                    return Ok(Arc::default());
                }
                let checked = flyenv_core::files::checked_private_file(&source, hosts)?;
                let stamp = flyenv_platform::version_cache::Fingerprint::read(&checked)?;
                if let Some((id, names)) = &*cache
                    && id == &stamp
                {
                    return Ok(Arc::clone(names));
                }
                let list = open_sites(&store, &root)?.list()?;
                let names = Arc::new(
                    list.items
                        .iter()
                        .filter(|row| !row.legacy_review)
                        .flat_map(|row| row.draft.names())
                        .map(|s| s.trim_end_matches('.').to_ascii_lowercase())
                        .collect(),
                );
                *cache = Some((stamp, Arc::clone(&names)));
                Ok(names)
            });
            Ok(Arc::new(flyenv_dns::Dns::new(
                &dns_directory,
                chinese,
                names,
            )?))
        })?;
        registry.register(flyenv_http_serve::MANIFEST, move || {
            Ok(Arc::new(flyenv_http_serve::HttpServe::new(&directory)?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let discovery = Arc::clone(&environment);
        let packages = Arc::clone(&terminal.packages);
        registry.register(flyenv_git::MANIFEST, move || {
            Ok(Arc::new(flyenv_git::GitModule::new(
                Arc::clone(&discovery),
                Arc::clone(&git_terminals),
                Arc::clone(&packages),
            )))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        use flyenv_temporal::{CLI_MANIFEST, Cli, SERVER_MANIFEST, Server, TemporalModule};
        let directory = root.to_owned();
        let server_cache = cache.clone();
        let server_environment = environment.clone();
        registry.register(SERVER_MANIFEST, move || {
            Ok(Arc::new(TemporalModule::<Server>::new(
                &directory,
                server_cache.clone(),
                server_environment.clone(),
            )?))
        })?;
        let directory = root.to_owned();
        let cli_cache = cache.clone();
        let cli_environment = environment.clone();
        registry.register(CLI_MANIFEST, move || {
            Ok(Arc::new(TemporalModule::<Cli>::new(
                &directory,
                cli_cache.clone(),
                cli_environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_consul::MANIFEST, move || {
            Ok(Arc::new(flyenv_consul::ConsulModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_qdrant::MANIFEST, move || {
            Ok(Arc::new(flyenv_qdrant::QdrantModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_rnacos::MANIFEST, move || {
            Ok(Arc::new(flyenv_rnacos::RnacosModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_etcd::MANIFEST, move || {
            Ok(Arc::new(flyenv_etcd::EtcdModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_minio::MANIFEST, move || {
            Ok(Arc::new(flyenv_minio::MinioModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(unix)]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_mailpit::MANIFEST, move || {
            Ok(Arc::new(flyenv_mailpit::MailpitModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        use flyenv_js_runtime::{JsRuntimeModule, Runtime, bun, deno};
        for (runtime, manifest) in [
            (Runtime::Bun, bun::MANIFEST),
            (Runtime::Deno, deno::MANIFEST),
        ] {
            let directory = root.to_owned();
            let cache = cache.clone();
            let environment = environment.clone();
            let js_entitlement = Arc::clone(&project_entitlement);
            registry.register(manifest, move || {
                Ok(Arc::new(JsRuntimeModule::new(
                    runtime,
                    &directory,
                    cache.clone(),
                    environment.clone(),
                    Arc::clone(&js_entitlement),
                )?))
            })?;
        }
    }
    #[cfg(target_os = "macos")]
    {
        use flyenv_interpreters::{
            InterpreterModule, Runtime, dotnet, erlang, flutter, perl, roadrunner, ruby, rust,
            swoole_cli, zig,
        };
        for (runtime, manifest) in [
            (Runtime::Ruby, ruby::MANIFEST),
            (Runtime::Perl, perl::MANIFEST),
            (Runtime::Erlang, erlang::MANIFEST),
            (Runtime::RoadRunner, roadrunner::MANIFEST),
            (Runtime::SwooleCli, swoole_cli::MANIFEST),
            (Runtime::Flutter, flutter::MANIFEST),
            (Runtime::Zig, zig::MANIFEST),
            (Runtime::DotNet, dotnet::MANIFEST),
            (Runtime::Rust, rust::MANIFEST),
        ] {
            let directory = root.to_owned();
            let cache = cache.clone();
            let environment = environment.clone();
            let entitlement = Arc::clone(&project_entitlement);
            let rustup_terminals = Arc::clone(&terminal.terminals);
            registry.register(manifest, move || {
                Ok(Arc::new(
                    InterpreterModule::new(
                        runtime,
                        &directory,
                        cache.clone(),
                        environment.clone(),
                        Arc::clone(&entitlement),
                    )?
                    .with_rustup_terminals(rustup_terminals.clone()),
                ))
            })?;
        }
    }
    #[cfg(windows)]
    let python_shell = project_shell.clone();
    let python_entitlement = Arc::clone(&project_entitlement);
    let python_root = root.to_owned();
    let python_cache = cache.clone();
    let python_env = environment.clone();
    registry.register(flyenv_python::MANIFEST, move || {
        let module = flyenv_python::PythonModule::new(
            &python_root,
            python_cache.clone(),
            python_env.clone(),
            Arc::clone(&python_entitlement),
            #[cfg(target_os = "macos")]
            Arc::clone(&python_terminals),
        )?;
        #[cfg(target_os = "macos")]
        let module = module.with_scaffold_verifier(Arc::clone(&python_check));
        #[cfg(windows)]
        let module = module.with_windows_shell(python_shell.clone());
        Ok(Arc::new(module))
    })?;
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        #[cfg(windows)]
        let go_shell = project_shell.clone();
        let go_entitlement = Arc::clone(&project_entitlement);
        registry.register(flyenv_golang::MANIFEST, move || {
            let module = flyenv_golang::GoModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                go_terminals.clone(),
                Arc::clone(&go_entitlement),
            )?;
            #[cfg(target_os = "macos")]
            let module = module.with_scaffold_verifier(Arc::clone(&scaffold_check));
            #[cfg(windows)]
            let module = module.with_windows_shell(go_shell.clone());
            Ok(Arc::new(module))
        })?;
    }
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_java::MANIFEST, move || {
            let module = flyenv_java::JavaModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
                Arc::clone(&project_entitlement),
            )?;
            #[cfg(windows)]
            let module = module.with_windows_shell(project_shell.clone());
            Ok(Arc::new(module))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_gradle::MANIFEST, move || {
            Ok(Arc::new(flyenv_gradle::GradleModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    #[cfg(target_os = "macos")]
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_composer::MANIFEST, move || {
            Ok(Arc::new(flyenv_composer::ComposerModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    {
        let directory = root.to_owned();
        let cache = cache.clone();
        let environment = environment.clone();
        registry.register(flyenv_maven::MANIFEST, move || {
            Ok(Arc::new(flyenv_maven::MavenModule::new(
                &directory,
                cache.clone(),
                environment.clone(),
            )?))
        })?;
    }
    {
        let cache = cache.clone();
        #[cfg(target_os = "macos")]
        let packages = terminal.packages.clone();
        registry.register(flyenv_sdkman::MANIFEST, move || {
            Ok(Arc::new(flyenv_sdkman::SdkmanModule::new(
                cache.clone(),
                sdkman_terminals.clone(),
                #[cfg(target_os = "macos")]
                packages.clone(),
            )))
        })?;
    }
    let mongo_root = root.to_owned();
    let mongo_cache = Arc::clone(&cache);
    let mongo_env = Arc::clone(&environment);
    let mongo_registry = shared.clone();
    registry.register(flyenv_mongodb::MANIFEST, move || {
        let registry = mongo_registry.clone();
        Ok(Arc::new(
            flyenv_mongodb::MongoModule::new(&mongo_root, mongo_cache.clone(), mongo_env.clone())?
                .with_dbgate_node(Arc::new(move || {
                    let registry = registry
                        .get()
                        .and_then(std::sync::Weak::upgrade)
                        .ok_or_else(|| {
                            flyenv_shared::Error::new("closing", "Module registry is closing")
                        })?;
                    resolve_selected_node(&registry)
                })),
        ))
    })?;
    let validation =
        std::env::var_os("FLYENV_ARCH_REDIS").as_deref() == Some(std::ffi::OsStr::new("1"));
    let directory = root.to_owned();
    registry.register(flyenv_redis::MANIFEST, move || {
        let create = if validation {
            flyenv_redis::RedisModule::with_discovery
        } else {
            flyenv_redis::RedisModule::with_major_discovery
        };
        let redis = create(&directory, Arc::clone(&cache), Arc::clone(&environment))?;
        let node_registry = node_registry.clone();
        Ok(Arc::new(redis.with_commander_node(Arc::new(move || {
            let registry = node_registry
                .get()
                .and_then(std::sync::Weak::upgrade)
                .ok_or_else(|| {
                    flyenv_shared::Error::new("closing", "Module registry is closing")
                })?;
            resolve_selected_node(&registry)
        }))))
    })?;
    #[cfg(target_os = "macos")]
    mcp::register(&mut registry, root, shared.clone(), &terminal, plugins)?;
    let registry = Arc::new(registry);
    let _ = shared.set(Arc::downgrade(&registry));
    Ok((registry, terminal))
}

/// Old package requests omit the owning module.
pub(crate) fn terminal_owner(id: &str) -> &str {
    if id.is_empty() {
        MANIFEST.type_flag
    } else {
        id
    }
}

pub fn legacy_transfer_route() -> String {
    format!("{}.downloadStatus", MANIFEST.type_flag)
}

#[cfg(unix)]
fn select_pgadmin_python<'a>(
    rows: impl Iterator<Item = (&'a Path, &'a str, bool)>,
) -> Option<&'a Path> {
    // Apple's developer-tools shim refuses venv --copies. Keep it only as
    // a last resort for reopening a deployment that is already on disk.
    rows.enumerate()
        .filter_map(|(index, (bin, version, preferred))| {
            let version = flyenv_postgresql::pgadmin_python_version(version)?;
            let shim = cfg!(target_os = "macos") && bin == Path::new("/usr/bin/python3");
            // Preserve the first preferred match, then highest unpreferred version.
            let fallback = (!preferred).then_some(version);
            Some(((!shim, preferred, fallback, std::cmp::Reverse(index)), bin))
        })
        .max_by_key(|(priority, _)| *priority)
        .map(|(_, bin)| bin)
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn pgadmin_prefers_copy_capable_python_over_system_shim() {
    let system = Path::new("/usr/bin/python3");
    let preferred = Path::new("/fixture/3.12/python3");
    let newer = Path::new("/fixture/3.13/python3");
    let rows = [
        (system, "3.9.6", true),
        (newer, "3.13.3", false),
        (preferred, "3.12.12", true),
        (Path::new("/fixture/3.14/python3"), "3.14", true),
    ];
    assert_eq!(select_pgadmin_python(rows.into_iter()), Some(preferred));
    assert_eq!(
        select_pgadmin_python(rows[..2].iter().copied()),
        Some(newer)
    );
    assert_eq!(
        select_pgadmin_python(rows[..1].iter().copied()),
        Some(system)
    );
}

#[cfg(unix)]
fn resolve_pgadmin_python(registry: &ModuleRegistry) -> Result<flyenv_postgresql::PythonBinding> {
    use crate::installed::{InstalledQuery, ListStatus, ListTarget, QueryMode};
    let module = registry.get("python")?;
    let prefs = module
        .preferences()
        .ok_or_else(|| Error::new("python", "Python discovery unavailable"))?;
    let before = prefs.get_preferences()?;
    let mut lists = InstalledQuery {
        mode: QueryMode::Refresh,
        targets: vec![ListTarget {
            module: "python".into(),
            dirs: before.dirs.clone(),
        }],
    }
    .run(registry)?;
    let list = lists
        .pop()
        .ok_or_else(|| Error::new("python", "Python scan did not complete"))?;
    if list.state != ListStatus::Ready {
        return Err(list
            .error
            .unwrap_or_else(|| Error::new("python", "Python scan failed")));
    }
    if prefs.get_preferences()?.dirs != before.dirs {
        return Err(Error::new("superseded", "Python scan directories changed"));
    }
    let bin = select_pgadmin_python(
        list.items
            .iter()
            .map(|row| (row.bin.as_path(), row.version.as_str(), row.in_environment)),
    )
    .map(Path::to_path_buf)
    .ok_or_else(|| {
        Error::new(
            "python",
            "Install a verified Python 3.9–3.13 to open pgAdmin",
        )
    })?;
    let current = bin.clone();
    let identity = flyenv_platform::version_cache::Fingerprint::read(&bin)?;
    Ok(flyenv_postgresql::PythonBinding {
        bin,
        confirm: Box::new(move || {
            let now = module
                .preferences()
                .ok_or_else(|| Error::new("python", "Python discovery unavailable"))?
                .get_preferences()?;
            if now.dirs != before.dirs
                || flyenv_platform::version_cache::Fingerprint::read(&current)? != identity
            {
                return Err(Error::new(
                    "superseded",
                    "Python installation or scan directories changed",
                ));
            }
            Ok(())
        }),
    })
}

fn resolve_selected_node(
    registry: &ModuleRegistry,
) -> Result<flyenv_core::node_package::NodeBinding> {
    use crate::installed::{InstalledQuery, ListStatus, ListTarget, QueryMode};
    use flyenv_shared::Error;
    let node = registry.get("node")?;
    let prefs = node
        .preferences()
        .ok_or_else(|| Error::new("nodeSelection", "Node preferences unavailable"))?;
    let before = prefs.get_preferences()?;
    let query = InstalledQuery {
        mode: QueryMode::Refresh,
        targets: vec![ListTarget {
            module: "node".into(),
            dirs: before.dirs.clone(),
        }],
    };
    let mut rows = query.run(registry)?;
    let row = rows
        .pop()
        .ok_or_else(|| Error::new("nodeSelection", "Node discovery returned no list"))?;
    if row.state != ListStatus::Ready {
        return Err(row
            .error
            .unwrap_or_else(|| Error::new("nodeScan", "Node discovery has not completed")));
    }
    let bin = flyenv_node::confirmed_selection(&before, &prefs.get_preferences()?, &row.items)?;
    let selected = bin.clone();
    let identity = flyenv_platform::version_cache::Fingerprint::read(&bin)?;
    Ok(flyenv_core::node_package::NodeBinding {
        bin,
        confirm: Box::new(move || {
            let current = node
                .preferences()
                .ok_or_else(|| Error::new("nodeSelection", "Node preferences unavailable"))?
                .get_preferences()?;
            if before.dirs != current.dirs
                || before.selected != current.selected
                || flyenv_platform::version_cache::Fingerprint::read(&selected)? != identity
            {
                return Err(Error::new(
                    "superseded",
                    "Selected Node installation changed",
                ));
            }
            Ok(())
        }),
    })
}

fn open_sites(slot: &Mutex<Option<Arc<Sites>>>, root: &Path) -> Result<Arc<Sites>> {
    let mut owner = lock(slot)?;
    if let Some(sites) = &*owner {
        return Ok(sites.clone());
    }
    let sites = Arc::new(Sites::open(root)?);
    *owner = Some(sites.clone());
    Ok(sites)
}

#[cfg(unix)]
fn php_site_installations(
    registry: &ModuleRegistry,
    mode: crate::installed::QueryMode,
) -> Result<crate::installed::InstalledList> {
    use crate::installed::{InstalledQuery, ListTarget};
    let module = registry.get("php")?;
    let prefs = module
        .preferences()
        .ok_or_else(|| Error::new("selection", "PHP-FPM preferences are unavailable"))?;
    InstalledQuery {
        mode,
        targets: vec![ListTarget {
            module: "php".into(),
            dirs: prefs.get_preferences()?.dirs,
        }],
    }
    .run(registry)?
    .pop()
    .ok_or_else(|| Error::new("selection", "PHP-FPM list is unavailable"))
}

#[cfg(unix)]
fn php_site_socket(
    registry: &ModuleRegistry,
    runtime: flyenv_hosts::SitePhp<'_>,
) -> Result<PathBuf> {
    use crate::installed::QueryMode;
    let module = registry.get("php")?;
    let operations = module.operations();
    let target = operations
        .iter()
        .find(|op| op.name == "documentTarget")
        .ok_or_else(|| Error::new("selection", "PHP-FPM configuration is unavailable"))?;
    let candidates = |mode| php_site_installations(registry, mode);
    let bin = match runtime {
        flyenv_hosts::SitePhp::Bin(bin) => bin.to_owned(),
        flyenv_hosts::SitePhp::LegacyMinor(code) => {
            let list = candidates(QueryMode::Cached)?;
            if list.state != crate::installed::ListStatus::Ready {
                return Err(Error::new(
                    "selection",
                    format!("Refresh the PHP-FPM list to resolve legacy PHP {code}."),
                ));
            }
            let mut matches = list.items.iter().filter(|install| {
                let mut parts = install.version.split('.');
                parts
                    .next()
                    .zip(parts.next())
                    .is_some_and(|(major, minor)| format!("{major}{minor}").parse() == Ok(code))
            });
            let first = matches.next().ok_or_else(|| Error::new("selection",
                format!("No verified PHP-FPM installation matches legacy PHP {code}. Choose an installation.")))?;
            if matches.next().is_some() {
                return Err(Error::new(
                    "selection",
                    format!(
                        "Multiple verified PHP-FPM installations match legacy PHP {code}. Choose an installation."
                    ),
                ));
            }
            first.bin.clone()
        }
    };
    let request = serde_json::json!({ "bin": bin }).to_string();
    let read = || target.invoke(&request);
    let output = match read() {
        Ok(value) => value,
        Err(error)
            if error.code == "selection" && matches!(runtime, flyenv_hosts::SitePhp::Bin(_)) =>
        {
            candidates(QueryMode::Load)?;
            read()?
        }
        Err(error) => return Err(error),
    };
    let target: serde_json::Value =
        serde_json::from_str(&output).map_err(|error| Error::new("siteServer", error))?;
    target["socket"]
        .as_str()
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| Error::new("siteServer", "PHP-FPM did not provide a socket identity"))
}

#[cfg(not(unix))]
fn php_site_socket(_: &ModuleRegistry, _: flyenv_hosts::SitePhp<'_>) -> Result<PathBuf> {
    Err(Error::new("platform", "PHP-FPM site sockets require Unix"))
}
