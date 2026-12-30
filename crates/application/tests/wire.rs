//! Canonical samples come from production Serde DTOs and the real registered routes.
#[cfg(target_os = "macos")]
#[path = "wire/ai_cli.rs"]
mod ai_cli;
#[cfg(target_os = "macos")]
#[path = "wire/legacy_preferences.rs"]
mod legacy_preferences;
#[cfg(target_os = "macos")]
#[path = "wire/mcp.rs"]
mod mcp;
#[cfg(target_os = "macos")]
#[path = "wire/n8n.rs"]
mod n8n;
#[cfg(target_os = "macos")]
#[path = "wire/podman.rs"]
mod podman;

#[cfg(target_os = "macos")]
#[path = "wire/brew.rs"]
mod brew;
#[path = "wire/consul.rs"]
mod consul;
#[path = "wire/cron.rs"]
mod cron;
#[path = "wire/elasticsearch.rs"]
mod elasticsearch;
#[path = "wire/groups.rs"]
mod groups;
#[path = "wire/hosts.rs"]
mod hosts;
#[path = "wire/http_serve.rs"]
mod http_serve;
#[path = "wire/language_projects.rs"]
mod language_projects;
#[path = "wire/meilisearch.rs"]
mod meilisearch;
#[path = "wire/memcached.rs"]
mod memcached;
#[path = "wire/minio.rs"]
mod minio;
#[path = "wire/mysql_family.rs"]
mod mysql_family;
#[path = "wire/php.rs"]
mod php;
#[path = "wire/postgresql.rs"]
mod postgresql;
#[path = "wire/qdrant.rs"]
mod qdrant;
#[path = "wire/rabbitmq.rs"]
mod rabbitmq;
#[path = "wire/rnacos.rs"]
mod rnacos;
#[path = "wire/rustfs.rs"]
mod rustfs;
#[path = "wire/tomcat.rs"]
mod tomcat;
#[path = "wire/tools.rs"]
mod tools;
use flyenv_application::AppContext;
use flyenv_module_api::{
    download::{Progress, ReleaseInfo, TransferState},
    files::{ConfigFile, LogChunk, LogCursor},
    service::{Installation, Phase, ServiceStatus},
};
use flyenv_terminal::{Opened, TerminalBatch};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn serialize_bridge_contracts() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let call = |route: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    assert_eq!(
        call("nginx.status", json!({"generation":"legacy-client"})),
        call("nginx.status", json!({}))
    );
    let manifests = call("application.modules", Value::Null);
    let cursor = LogCursor {
        id: "fixture".into(),
        kind: "error".into(),
        offset: 4096,
        anchor: "revision".into(),
    };
    let path = PathBuf::from("fixture");
    let opened = |pid| Opened {
        id: 3,
        pid,
        resumed: false,
    };
    let batch = |code: Option<u32>| TerminalBatch {
        postprocess_error: Some("copy error".into()),
        data: "hello".into(),
        next: 5,
        more: false,
        truncated: false,
        error: code.map(|_| "read error".into()),
        code,
        finished: code.is_some(),
        canceled: code.is_some(),
        signal: code.map(|_| "SIGHUP".into()),
    };
    let phase = [
        Phase::Stopped,
        Phase::Starting,
        Phase::Running,
        Phase::Stopping,
        Phase::Error,
    ];
    let transfer = [
        TransferState::Idle,
        TransferState::Downloading,
        TransferState::Verifying,
        TransferState::Installing,
        TransferState::Installed,
        TransferState::Cancelled,
        TransferState::Error,
    ];
    let mut common = BTreeMap::new();
    #[cfg(target_os = "macos")]
    brew::samples(&mut common);
    common.insert(
        "LicenseStatus",
        json!([
            call("settings.licenseStatus", json!({})),
            call(
                "settings.activateOfflineLicense",
                json!({"code":"X".repeat(4097)})
            ),
            flyenv_application::LicenseStatus::Active,
            flyenv_application::LicenseStatus::IdentityUnavailable,
        ]),
    );
    {
        use flyenv_application::{
            WindowsElevationMethod::{Helper, Uac},
            WindowsPrivilegeSnapshot,
        };
        common.insert("WindowsElevationMethod", json!([Helper, Uac]));
        common.insert(
            "WindowsPrivilegeSnapshot",
            json!([
                WindowsPrivilegeSnapshot {
                    method: None,
                    choice_version: 0,
                    revision: 0,
                    elevated: false,
                    recovery: Some("data".into()),
                    choice_id: Some("data-0-1".into())
                },
                WindowsPrivilegeSnapshot {
                    method: Some(Uac),
                    choice_version: 1,
                    revision: 1,
                    elevated: true,
                    recovery: None,
                    choice_id: None
                },
            ]),
        );
    }
    let app_preferences = [
        call("settings.get", json!({})),
        call(
            "settings.save",
            json!({"locale":"zh-CN","theme":"light","accent":"#409eff","trayStyle":"classic","autoStartService":true,"autoLaunch":false}),
        ),
        call(
            "settings.save",
            json!({"locale":"en","theme":"dark","accent":"#409eff","trayStyle":"modern","autoStartService":false,"autoLaunch":true}),
        ),
    ];
    let mirror = json!({"url":"rsync://mirror/ports.tar","key":"common.value.default"});
    let config = json!({"path":"/opt/local/etc/macports/sources.conf","content":"# local"});
    let outcomes = json!([{"path":config["path"],"status":"completed"},{"path":"macports.conf","status":"unknown"}]);
    common.insert("SourceSelection", json!([{"source":"default"}]));
    common.insert("BrewSource", json!([{"available":false,"current":""}]));
    common.insert(
        "MacPortsSelection",
        json!([{"source":"default"},{"source":"other","previousToken":"example"}]),
    );
    common.insert("MacPortsMirror", json!([mirror]));
    common.insert(
        "MacPortsSource",
        json!([{"available":true,"current":mirror["url"],"items":[mirror]}]),
    );
    common.insert("MacPortsConfig", json!([config]));
    common.insert(
        "MacPortsPreview",
        json!([{"token":"preview","files":[config]}]),
    );
    common.insert(
        "MacPortsApply",
        json!([{"token":"preview","cols":90,"rows":24,"resumeOnly":false}]),
    );
    common.insert(
        "MacPortsReceipt",
        json!([{"token":"preview","interrupted":false}]),
    );
    common.insert("MacPortsResult", json!(["completed", "failed", "unknown"]));
    common.insert("MacPortsOutcome", outcomes.clone());
    common.insert(
        "MacPortsReport",
        json!([{"completed":false,"outcomes":outcomes}]),
    );
    let read = json!({"systemLocale":"pt-BR"});
    common.insert("SettingsReadOptions", json!([read]));
    let languages = call("settings.languages", json!({}));
    common.insert("LanguageChoice", languages["builtIn"].clone());
    common.insert("Languages", json!([languages]));
    let query = json!({"locale":"fr"});
    let alias = json!({"locale":"zh_TW"});
    common.insert(
        "LanguagePack",
        json!([
            call("settings.language", query.clone()),
            call("settings.language", alias.clone())
        ]),
    );
    common.insert("LanguageQuery", json!([query, alias]));
    common.insert(
        "AppTheme",
        json!([
            app_preferences[0]["theme"],
            app_preferences[1]["theme"],
            app_preferences[2]["theme"]
        ]),
    );
    common.insert(
        "TrayStyle",
        json!([
            app_preferences[1]["trayStyle"],
            app_preferences[2]["trayStyle"]
        ]),
    );
    common.insert("AppPreferences", json!(app_preferences));
    let mut configs = Vec::new();
    for theme in ["vs-dark", "vs-light", "hc-black", "hc-light", "auto"] {
        let saved = call(
            "settings.save",
            json!({
                "locale":"en","theme":"system","accent":"#409eff",
                "appFont":"Avenir","codeFont":"Menlo",
                "editorConfig":{"theme":theme,"fontSize":16.0,"lineHeight":1.5}
            }),
        );
        configs.push(saved["editorConfig"].clone());
        common
            .get_mut("AppPreferences")
            .unwrap()
            .as_array_mut()
            .unwrap()
            .push(saved);
    }
    common.insert(
        "EditorTheme",
        json!(configs.iter().map(|c| &c["theme"]).collect::<Vec<_>>()),
    );
    common.insert("EditorConfig", json!(configs));
    #[cfg(target_os = "macos")]
    common.insert(
        "FontFamilies",
        json!([call("settings.fontFamilies", json!({}))]),
    );
    #[cfg(unix)]
    {
        let report = plugin_samples(root.path(), &call);
        #[cfg(target_os = "macos")]
        common.insert("MarketItem", call("plugins.installed", json!({})));
        common.insert("PluginItem", report["items"].clone());
        common.insert("PluginDiagnostic", report["diagnostics"].clone());
        common.insert("PluginCatalog", json!([report]));
    }
    #[cfg(target_os = "macos")]
    {
        use flyenv_application::command_env::{AliasRequest, CommandPathRequest, ProfileRequest};
        use flyenv_core::command_env::{AliasInterpreter, CommandAlias};
        let initial = call("application.commandEnvironment", json!({}));
        let mut receipt = flyenv_core::command_env::snapshot(root.path()).unwrap();
        let revision = receipt.revision.clone();
        let bin = path.clone();
        let module = "nginx".to_string();
        let id = Some("edf5b940".to_string());
        let name = Some("web".to_string());
        receipt.aliases.push(CommandAlias {
            id: id.clone().unwrap(),
            name: name.clone().unwrap(),
            bin: bin.clone(),
            path: root.path().join("command-env/alias/web"),
            interpreter: None,
        });
        let interpreter = AliasInterpreter {
            bin: root.path().join("bin/php"),
            version: "8.4.23".to_owned(),
        };
        common.insert("AliasInterpreter", json!([interpreter]));
        receipt.aliases.push(CommandAlias {
            id: "fc4b99ff".into(),
            name: "project".into(),
            bin: root.path().join("bin/composer"),
            path: root.path().join("command-env/alias/project"),
            interpreter: Some(interpreter),
        });
        receipt
            .desktop_paths
            .push(root.path().join("desktop-runtime"));
        receipt.refresh_error = Some("fixture".to_string());
        common.insert("CommandAlias", json!(receipt.aliases));
        common.insert("CommandEnvironment", json!([initial, receipt]));
        common.insert(
            "CommandPathRequest",
            json!([CommandPathRequest {
                module: module.clone(),
                bin: bin.clone(),
                enabled: true,
                revision: revision.clone(),
                confirmed: false
            }]),
        );
        common.insert(
            "AliasRequest",
            json!([
                AliasRequest {
                    module: "composer".to_owned(),
                    bin: root.path().join("bin/composer"),
                    interpreter: Some(root.path().join("sbin/php-fpm")),
                    id: None,
                    name: Some("project".into()),
                    revision: revision.clone(),
                    confirmed: true
                },
                AliasRequest {
                    interpreter: None,
                    module: module.clone(),
                    bin: bin.clone(),
                    id: None,
                    name,
                    revision: revision.clone(),
                    confirmed: false
                },
                AliasRequest {
                    interpreter: None,
                    module,
                    bin,
                    id,
                    name: None,
                    revision: revision.clone(),
                    confirmed: true
                }
            ]),
        );
        common.insert(
            "ProfileRequest",
            json!([ProfileRequest {
                revision,
                confirmed: true
            }]),
        );
    }
    use flyenv_application::installed::{InstalledQuery, ListStatus, ListTarget, QueryMode};
    common.insert(
        "QueryMode",
        json!([QueryMode::Cached, QueryMode::Load, QueryMode::Refresh]),
    );
    common.insert(
        "ListStatus",
        json!([
            ListStatus::Unscanned,
            ListStatus::Ready,
            ListStatus::Stale,
            ListStatus::Failed
        ]),
    );
    let query = InstalledQuery {
        mode: QueryMode::Cached,
        targets: ["nginx", "missing"]
            .into_iter()
            .map(|module| ListTarget {
                module: module.into(),
                dirs: vec![],
            })
            .collect(),
    };
    let results = call("application.installed", json!(query));
    assert_eq!(call("settings.visibility", json!({})), json!([]));
    let visibility = call(
        "settings.setVisibility",
        json!({"modules":["fixture"],"visible":false}),
    );
    assert_eq!(visibility, call("settings.visibility", json!({})));
    common.insert(
        "ModuleStartup",
        json!([call("settings.moduleStartup", json!({}))]),
    );
    common.insert(
        "OnboardingCompletion",
        json!([call(
            "settings.completeOnboarding",
            json!({"onboardingVersion":1})
        )]),
    );
    common.insert("VisibilityItem", visibility);
    let general = json!({"forceStart":true, "showAIRobot":false, "showTool":true,
        "autoCheck":false, "autoHide":true, "proxy":{"on":true,"fastProxy":"a","proxy":"b"}});
    let general_settings = call("settings.patch", general.clone());
    common.insert("ProxySettings", json!([general_settings["proxy"]]));
    common.insert("ProxyPatch", json!([general["proxy"]]));
    common
        .get_mut("AppPreferences")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(general_settings);
    let patch = json!({"accent":"#2468ac","autoStartService":true,"autoLaunch":false,"editorConfig":{"fontSize":14}});
    assert_eq!(
        call("settings.patch", patch.clone())["editorConfig"]["fontSize"],
        14.0
    );
    common.insert("EditorPreferencePatch", json!([patch["editorConfig"]]));
    common.insert("AppPreferencePatch", json!([patch, general]));
    let profile = call("nginxPreferences.get", Value::Null);
    let checked = json!({"expected":profile, "value":profile});
    let saved = call("nginxPreferences.saveChecked", checked.clone());
    common.insert("VersionPreferences", json!([saved]));
    common.insert("VersionPreferenceChange", json!([checked]));
    #[cfg(target_os = "macos")]
    legacy_preferences::samples(&mut common, &call);
    common.insert("ListTarget", json!(query.targets));
    common.insert("InstalledQuery", json!([query]));
    common.insert("InstalledList", results);
    common.insert(
        "InstallationIssue",
        json!([flyenv_module_api::service::InstallationIssue {
            source: "Custom".to_owned(),
            bin: path.clone(),
            install_dir: path.clone(),
            error: flyenv_shared::Error::new("version", "Unknown version")
        }]),
    );
    common.insert("Phase", json!(phase));
    common.insert("TransferState", json!(transfer));
    let advertised: std::collections::BTreeSet<_> = manifests
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["capabilities"].as_array().unwrap())
        .map(|v| v.as_str().unwrap())
        .collect();
    common.insert("Capability", json!(advertised));
    common.insert(
        "Service",
        json!([
            call("nginx.status", Value::Null),
            json!(ServiceStatus {
                state: Phase::Error,
                generation: 6,
                pid: Some(43),
                bin: Some(path.clone()),
                error: Some("fixture".into())
            })
        ]),
    );
    use flyenv_module_api::package_catalog::{
        CatalogChange, CatalogOpen, CatalogProgram, CatalogTarget, PackageCatalog, PackageRow,
        PackageSource,
    };
    common.insert(
        "PackageSource",
        json!([PackageSource::Brew, PackageSource::Port]),
    );
    use flyenv_module_api::package_catalog::{CatalogPart, CatalogQuery};
    common.insert(
        "CatalogPart",
        json!([CatalogPart::Tap, CatalogPart::Formulae]),
    );
    common.insert(
        "CatalogQuery",
        json!([
            CatalogQuery {
                source: PackageSource::Port,
                part: None
            },
            CatalogQuery {
                source: PackageSource::Brew,
                part: Some(CatalogPart::Tap)
            },
            CatalogQuery {
                source: PackageSource::Brew,
                part: Some(CatalogPart::Formulae)
            }
        ]),
    );
    common.insert(
        "CatalogChange",
        json!([
            CatalogChange::Tap,
            CatalogChange::Install,
            CatalogChange::Uninstall,
            CatalogChange::Trust
        ]),
    );
    let program = || CatalogProgram {
        path: "/opt/local/bin/port".into(),
        elevated: true,
    };
    common.insert("CatalogProgram", json!([program()]));
    let target = || CatalogTarget {
        source: PackageSource::Brew,
        action: CatalogChange::Install,
        manager_path: Some("/usr/local/bin/brew".into()),
        name: "mongodb/brew/mongodb-community".into(),
        version: "8.2.9".into(),
    };
    common.insert("CatalogTarget", json!([target()]));
    common.insert(
        "CatalogOpen",
        json!([CatalogOpen {
            module: "mongodb".into(),
            key: "catalog".into(),
            target: target(),
            confirmed: true,
            resume_only: false,
            cols: 80,
            rows: 24
        }]),
    );
    common.insert(
        "PackageManagers",
        json!([call("nginx.packageManagers", json!({}))]),
    );
    let package = |active: Option<String>| PackageRow {
        name: "fixture".into(),
        version: "2".into(),
        conflicting_formula: active.as_ref().map(|_| "other/tap/fixture".into()),
        port_install_option: active.as_ref().map(|_| "option=fixture".into()),
        installed: vec!["1".into()],
        companions: if active.is_some() {
            vec!["legacy".into()]
        } else {
            vec![]
        },
        active,
        installation_known: true,
        trust_required: false,
    };
    common.insert(
        "PackageRow",
        json!([
            package(None),
            package(Some("1".into())),
            PackageRow {
                name: "example/tap/fixture".into(),
                version: String::new(),
                installed: vec![],
                installation_known: false,
                trust_required: true,
                ..package(None)
            }
        ]),
    );
    common.insert(
        "PackageCatalog",
        json!([PackageCatalog {
            missing_tap: Some("example/tap".into()),
            rows: vec![package(None)],
            program: Some(program()),
            warnings: vec![]
        }]),
    );
    common.insert(
        "Installation",
        json!([Installation {
            components: std::collections::BTreeMap::from([("runtime".into(), "1.2.3".into())]),
            bin: path.clone(),
            version: "1".into(),
            source: "fixture".into(),
            in_path: false,
            in_environment: false,
            aliases: vec![],
            install_dir: path.clone(),
            paths: Default::default()
        }]),
    );
    common.insert(
        "VersionRemoval",
        json!([flyenv_module_api::download::VersionRemoval {
            version: "1".into(),
            confirmed: true,
            confirmation: Some("Force Delete".into()),
            removal_identity: Some("snapshot".into()),
        }]),
    );
    common.insert(
        "Version",
        json!([ReleaseInfo {
            version: "1".into(),
            url: "fixture".into(),
            installed: false,
            managed: false,
            removal_identity: Some("snapshot".into()),
        }]),
    );
    common.insert(
        "Download",
        json!([
            Progress::default(),
            Progress {
                total: Some(10),
                percent: Some(50.0),
                error: Some("fixture".into()),
                sha256: Some("hash".into()),
                warning: Some("warning".into()),
                metadata_source: Some("fixture"),
                ..Default::default()
            }
        ]),
    );
    let config: ConfigFile = serde_json::from_value(call("nginx.configRead", json!({}))).unwrap();
    common.insert("ConfigFile", json!([config]));
    common.insert("LogCursor", json!([cursor]));
    let logged = |cursor| LogChunk {
        path: path.clone(),
        text: "".into(),
        reset: false,
        exists: true,
        cursor,
    };
    common.insert("LogChunk", json!([logged(None), logged(Some(cursor))]));
    common.insert("TerminalOpened", json!([opened(None), opened(Some(42))]));
    common.insert("TerminalBatch", json!([batch(None), batch(Some(1))]));
    common.insert("ModuleManifest", manifests);
    common.insert(
        "WireError",
        json!([
            app.request("nginx.ext.logPath", "{}").unwrap_err(),
            flyenv_shared::Error::new(
                "helperUnavailable",
                "FlyEnv Helper authorization or connection unavailable"
            )
            .with_cause_code("helper_key_missing")
        ]),
    );
    let bin_prefix = call("nginx.ext.prefix", json!({}));
    let log = call("nginx.ext.logPath", json!({"kind":"access"}));
    let operations = json!({"versionProfile":{"args":{},"result":call("nginx.ext.versionProfile",json!({}))},"packageRoot":{"args":{},"result":call("nginx.ext.packageRoot",json!({}))},"prefix":{"args":{},"result":bin_prefix},"logPath":{"args":{"kind":"access"},"result":log}});
    // Check the module's actual exported table, including untested additions.
    use flyenv_module_api::module::SoftwareModule;
    let other = tempfile::tempdir().unwrap();
    let module = flyenv_nginx::NginxModule::open(other.path().into()).unwrap();
    let mut exported: Vec<_> = module.operations().into_iter().map(|op| op.name).collect();
    exported.sort();
    let declarations: Vec<_> = operations
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(exported, declarations);
    let oversized = flyenv_shared::wire::MAX_INTEGER + 1;
    assert_eq!(
        app.request("terminal.read", &json!({"id":oversized}).to_string())
            .unwrap_err()
            .code,
        "argument"
    );
    assert!(
        serde_json::to_value(Opened {
            id: oversized,
            pid: None,
            resumed: false
        })
        .is_err()
    );
    assert!(
        serde_json::from_value::<LogCursor>(
            json!({"id":"a","kind":"log","anchor":"","offset":oversized})
        )
        .is_err()
    );
    let redis_target = flyenv_redis::DocumentTarget {
        major: 7,
        kind: "server:7:/fixture/bin/redis-server".into(),
    };
    let mut redis_ops = json!({"documentTarget":{"args":{"bin":"/fixture/bin/redis-server"},"result":redis_target}});
    let redis_root = tempfile::tempdir().unwrap();
    let redis = flyenv_redis::RedisModule::with_major_discovery(
        redis_root.path(),
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            redis_root.path().into(),
        )),
        Default::default(),
    )
    .unwrap();
    let exports = redis.operations();
    assert_eq!(
        exports.iter().map(|op| op.name).collect::<Vec<_>>(),
        [
            "commanderOpen",
            "commanderStop",
            "commanderStatus",
            "documentTarget"
        ]
    );
    assert_eq!(exports[0].invoke("{}").unwrap_err().code, "redisStopped");
    assert_eq!(exports[3].invoke("{}").unwrap_err().code, "selection");
    redis_ops["commanderOpen"] = json!({"args":{},"result":flyenv_redis::CommanderOpened{url:"http://127.0.0.1:8081/sso?access_token=fixture".into()}});
    for item in &exports[1..3] {
        let result: serde_json::Value = serde_json::from_str(&item.invoke("{}").unwrap()).unwrap();
        redis_ops[item.name] = json!({"args":{},"result":result});
        assert_eq!(
            item.invoke(r#"{"url":"foreign"}"#).unwrap_err().code,
            "argument"
        );
    }
    let mongodb = flyenv_mongodb::MongoModule::new(
        redis_root.path(),
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            redis_root.path().into(),
        )),
        Default::default(),
    )
    .unwrap();
    let mongo_exports = mongodb.operations();
    assert_eq!(
        mongo_exports.iter().map(|op| op.name).collect::<Vec<_>>(),
        ["documentTarget", "dbGateOpen", "dbGateStatus", "dbGateStop"]
    );
    assert_eq!(mongo_exports[0].invoke("{}").unwrap_err().code, "selection");
    assert_eq!(
        mongo_exports[1].invoke("{}").unwrap_err().code,
        "mongoStopped"
    );
    let panel_status =
        serde_json::from_str::<Value>(&mongo_exports[2].invoke("{}").unwrap()).unwrap();
    let panel_stop =
        serde_json::from_str::<Value>(&mongo_exports[3].invoke("{}").unwrap()).unwrap();
    let mongo_ops = json!({"documentTarget":{"args":{"bin":"/fixture/bin/mongod"},"result":flyenv_mongodb::Target{series:"8.2".into(),kind:"server:8.2.9:/fixture/bin/mongod".into()}},
        "dbGateOpen":{"args":{},"result":flyenv_mongodb::DbGateOpened{url:"http://127.0.0.1:3000".into()}},
        "dbGateStatus":{"args":{},"result":panel_status},"dbGateStop":{"args":{},"result":panel_stop}});
    let site_ops = hosts::samples(&app, root.path());
    let php_ops = php::samples(&app, root.path());
    let postgres_ops = postgresql::samples(&app, root.path());
    let mysql_ops = mysql_family::samples(&app, root.path(), "mysql");
    let mariadb_ops = mysql_family::samples(&app, root.path(), "mariadb");
    let node_ops = language_projects::samples(&app, root.path(), "node");
    let python_ops = language_projects::samples(&app, root.path(), "python");
    let go_ops = language_projects::samples(&app, root.path(), "golang");
    let java_ops = language_projects::samples(&app, root.path(), "java");
    if let Some(dest) = std::env::var_os("FLYENV_WIRE_SAMPLES") {
        let mut samples = json!({"common":common,"modules":{"nginx":operations,"redis":redis_ops,"node":node_ops,"python":python_ops,"golang":go_ops,"bun":language_projects::samples(&app,root.path(),"bun"),"deno":language_projects::samples(&app,root.path(),"deno"),"ruby":language_projects::samples(&app,root.path(),"ruby"),"perl":language_projects::samples(&app,root.path(),"perl"),"erlang":language_projects::samples(&app,root.path(),"erlang"),"zig":language_projects::samples(&app,root.path(),"zig"),"dotnet":language_projects::samples(&app,root.path(),"dotnet"),"rust":language_projects::samples(&app,root.path(),"rust"),"java":java_ops,"sdkman":{"installManager":{"args":{"confirmed":true,"resumeOnly":false,"rows":24,"cols":80},"result":opened(Some(42))},"catalog":{"args":{"candidate":"java"},"result":{"available":true,"entries":[{"identifier":"8.0.472-amzn","version":"8.0.472","vendor":"Corretto","installed":true,"local":true,"current":true}]}},"open":{"args":{"candidate":"maven","identifier":"3.9.11","action":"install","confirmed":true,"resumeOnly":false,"rows":24,"cols":80},"result":opened(Some(41))}},"php":php_ops,"hosts":site_ops,"mongodb":mongo_ops,"postgresql":postgres_ops,"rabbitmq":rabbitmq::samples(&app,root.path()),"elasticsearch":elasticsearch::samples(&app, root.path()),"meilisearch":meilisearch::samples(&app, root.path()),"memcached":memcached::samples(&app, root.path()),"consul":consul::samples(&app,root.path()),"clickhouse":clickhouse_samples(&app),"temporal":temporal_samples(&app),"temporal-cli":temporal_cli_samples(&app),"neo4j":neo4j_samples(&app,root.path()),"zincsearch":zincsearch_samples(&app),"qdrant":qdrant::samples(&app,root.path()),"rnacos":rnacos::samples(&app,root.path()),"minio":minio::samples(&app,root.path()),"tomcat":tomcat::samples(&app),"mailpit":{"webUrl":{"args":{},"result":serde_json::from_str::<Option<String>>(&app.request("mailpit.ext.webUrl","{}").unwrap()).unwrap()}},"mysql":mysql_ops,"mariadb":mariadb_ops,"startup-group":groups::samples(&app),"cron":cron::samples(&app, root.path()),"tools":tools::samples(&app)}});
        assert!(
            app.request("caddy.ext.reloadChanged", r#"{"bin":"/tmp/other"}"#)
                .is_err()
        );
        let changed: bool =
            serde_json::from_str(&app.request("caddy.ext.reloadChanged", "{}").unwrap()).unwrap();
        assert!(!changed);
        let site = json!({"revision":"stale"});
        let ready: bool = serde_json::from_str(
            &app.request("caddy.ext.firstSiteReady", &site.to_string())
                .unwrap(),
        )
        .unwrap();
        assert!(!ready);
        samples["modules"]["caddy"] = json!({"reloadChanged":{"args":{},"result":changed},
            "firstSiteReady":{"args":site,"result":ready}});

        #[cfg(unix)]
        {
            let query = json!({"attempted":false});
            let initiated = |args: &Value| -> bool {
                serde_json::from_str(
                    &app.request("typesense.ext.brewInitiated", &args.to_string())
                        .unwrap(),
                )
                .unwrap()
            };
            assert!(!initiated(&query));
            assert!(initiated(&json!({"attempted":true})));
            let saved = initiated(&query);
            assert!(saved);
            assert!(
                app.request(
                    "typesense.ext.brewInitiated",
                    r#"{"attempted":false,"tap":"other/tap"}"#
                )
                .is_err()
            );
            samples["modules"]["typesense"] =
                json!({"brewInitiated":{"args":query,"result":saved}});
        }
        #[cfg(not(unix))]
        {
            samples["modules"]["typesense"] =
                json!({"brewInitiated":{"args":{"attempted":false},"result":false}});
        }
        samples["modules"]["flutter"] = language_projects::samples(&app, root.path(), "flutter");
        samples["modules"]["roadrunner"] =
            language_projects::samples(&app, root.path(), "roadrunner");
        samples["modules"]["swoole-cli"] =
            language_projects::samples(&app, root.path(), "swoole-cli");
        samples["modules"]["rustfs"] = rustfs::samples(&app, root.path());
        samples["modules"]["httpserver"] = http_serve::samples(&app, root.path());
        #[cfg(target_os = "macos")]
        {
            assert!(
                app.request("cliproxyapi.ext.webUrl", r#"{"port":5380}"#)
                    .is_err()
            );
            assert!(app.request("numa.ext.webUrl", r#"{"port":5380}"#).is_err());
            samples["modules"]["cliproxyapi"] = json!({"webUrl":{"args":{},"result":serde_json::from_str::<Option<String>>(&app.request("cliproxyapi.ext.webUrl","{}").unwrap()).unwrap()}});
            samples["modules"]["numa"] = json!({"webUrl":{"args":{},"result":serde_json::from_str::<Option<String>>(&app.request("numa.ext.webUrl","{}").unwrap()).unwrap()}});
            let target = json!({"bin":"/fixture/ollama","generation":3,"pid":123});
            let change = json!({"target":target,"action":"pull","name":"qwen3:0.6b","resumeOnly":false,"rows":24,"cols":80});
            assert!(
                app.request("ollama.ext.modelOpen", &change.to_string())
                    .is_err()
            );
            assert!(
                app.request("ollama.ext.modelLibrary", r#"{"url":"other"}"#)
                    .is_err()
            );
            assert!(
                app.request(
                    "ollama.ext.localModels",
                    &json!({"target":target}).to_string()
                )
                .is_err()
            );
            let model = json!({"name":"qwen3:0.6b","size":"523 MB"});
            samples["modules"]["ollama"] = json!({
               "modelOpen":{"args":change,"result":opened(Some(42))},
               "localModels":{"args":{"target":target},"result":[model]},
               "modelLibrary":{"args":{},"result":[{"name":"qwen3","children":[model]}]},
               "hardware":{"args":{},"result":{"ramMib":16384,"vramMib":16384}}
            });
            let state: serde_json::Value =
                serde_json::from_str(&app.request("cloudflare-tunnel.ext.state", "{}").unwrap())
                    .unwrap();
            assert_eq!(state["items"], json!([]));
            let mut tunnels = json!({"state":{"args":{},"result":state}});
            let rule = json!({"id":"","zoneId":"zone","zoneName":"example.test","subdomain":"web","localService":"localhost:8080","protocol":"http"});
            let zone_args = json!({"id":"","apiToken":"short"});
            let zones: serde_json::Value = serde_json::from_str(
                &app.request("cloudflare-tunnel.ext.zones", &zone_args.to_string())
                    .unwrap(),
            )
            .unwrap();
            tunnels["zones"] = json!({"args":zone_args,"result":zones});
            for (name, args) in [
                (
                    "add",
                    json!({"cloudflaredBin":"/missing","apiToken":"","accountId":"account","rule":rule}),
                ),
                ("control", json!({"id":"missing","action":"start"})),
                (
                    "edit",
                    json!({"id":"missing","revision":"v1","cloudflaredBin":"/missing"}),
                ),
                (
                    "changeRule",
                    json!({"id":"missing","revision":"v1","rule":rule}),
                ),
                (
                    "delete",
                    json!({"id":"missing","revision":"v1","ruleId":""}),
                ),
                ("copyToken", json!({"id":"missing","revision":"v1"})),
            ] {
                assert!(
                    app.request(&format!("cloudflare-tunnel.ext.{name}"), &args.to_string())
                        .is_err()
                );
                tunnels[name] = json!({"args":args,"result":false});
            }
            samples["modules"]["cloudflare-tunnel"] = tunnels;
            samples["modules"]["mcp"] = mcp::samples();
            samples["modules"]["podman"] = podman::samples();
            samples["modules"]["n8n"] = n8n::samples();
            for (name, values) in ai_cli::samples().as_object().unwrap() {
                samples["modules"][name] = values.clone();
            }
            let mut pure = json!({});
            for name in ["accounts", "password"] {
                let result: serde_json::Value = serde_json::from_str(
                    &app.request(&format!("pure-ftpd.ext.{name}"), "{}").unwrap(),
                )
                .unwrap();
                pure[name] = json!({"args":{},"result":result});
            }
            for (name, args) in [
                ("open", json!({"user":"missing","revision":"stale"})),
                (
                    "remove",
                    json!({"user":"missing","revision":"stale","bin":"/missing"}),
                ),
                (
                    "save",
                    json!({"bin":"/missing","item":{"user":"test","pass":"synthetic","dir":"/missing"},"editing":false,"revision":"stale"}),
                ),
            ] {
                assert!(
                    app.request(&format!("pure-ftpd.ext.{name}"), &args.to_string())
                        .is_err()
                );
                pure[name] = json!({"args":args,"result":false});
            }
            samples["modules"]["pure-ftpd"] = pure;
            let mut ftp = json!({});
            for (name, args) in [
                ("state", json!({})),
                ("running", json!({})),
                ("control", json!({"action":"stop"})),
                ("password", json!({})),
            ] {
                let result: serde_json::Value = serde_json::from_str(
                    &app.request(&format!("ftp-srv.ext.{name}"), &args.to_string())
                        .unwrap(),
                )
                .unwrap();
                ftp[name] = json!({"args":args,"result":result});
            }
            let bad_target = json!({"user":"missing","revision":"stale"});
            for (name, args) in [
                ("open", bad_target.clone()),
                ("remove", bad_target),
                (
                    "save",
                    json!({"item":{"user":"test","pass":"synthetic","dir":"/missing"},"editing":false,"revision":"stale"}),
                ),
            ] {
                assert!(
                    app.request(&format!("ftp-srv.ext.{name}"), &args.to_string())
                        .is_err()
                );
                ftp[name] = json!({"args":args,"result":false});
            }
            samples["modules"]["ftp-srv"] = ftp;
            let mut dns = json!({});
            for (name, args) in [
                ("state", json!({})),
                ("control", json!({"action":"stop"})),
                ("history", json!({})),
                ("clearHistory", json!({})),
            ] {
                let reply = app
                    .request(&format!("dns.ext.{name}"), &args.to_string())
                    .unwrap();
                let result: Value = serde_json::from_str(&reply).unwrap();
                dns[name] = json!({"args":args,"result":result});
            }
            assert!(
                app.request("dns.ext.control", r#"{"action":"start","port":9053}"#)
                    .is_err()
            );
            samples["modules"]["dns"] = dns;
            let denied =
                json!({"ticket":1,"confirmed":false,"resumeOnly":false,"cols":80,"rows":24});
            assert!(
                app.request("mkcert.ext.openTerminal", &denied.to_string())
                    .is_err()
            );
            let sites: Value =
                serde_json::from_str(&app.request("mkcert.ext.sites", "{}").unwrap()).unwrap();
            samples["modules"]["mkcert"] = json!({
                "sites":{"args":{},"result":sites},
                "caRoot":{"args":{"bin":"/mkcert"},"result":"/CA"},
                "reveal":{"args":{"kind":"caroot","bin":"/mkcert","id":""},"result":true},
                "prepare":{"args":{"mode":"generate","bin":"/mkcert","targets":[{"id":"1","revision":"v1"}]},"result":1},
                "discard":{"args":{"id":1},"result":true},
                "openTerminal":{"args":{"ticket":1,"confirmed":true,"resumeOnly":false,"cols":80,"rows":24},"result":opened(Some(44))},
                "finish":{"args":{"id":44,"cancel":false},"result":[{"id":"1","cert":"/a.crt","key":"/a.key","ok":true,"error":null}]},
                "confirm":{"args":{"id":44},"result":[]}
            });
        }
        let stopped = flyenv_module_api::download::Progress {
            state: flyenv_module_api::download::TransferState::Cancelled,
            version: "0.0.3".into(),
            ..Default::default()
        };
        for flag in ["elasticsearch", "meilisearch", "typesense", "zincsearch"] {
            let local = format!("{flag}.ext.localReleases");
            assert_eq!(app.request(&local, "{}").unwrap(), "[]");
            assert!(
                app.request(&local, r#"{"url":"file:///unlisted"}"#)
                    .is_err()
            );
            samples["modules"][flag]["localReleases"] = json!({"args":{},"result":[
                {"version":"1.24.0","url":"https://example.com/asset","installed":false,"managed":false},
                {"version":"1.24.1","url":"https://example.com/other","installed":true,"managed":true,"removalIdentity":"snapshot"}
            ]});
            let route = format!("{flag}.ext.transfers");
            let cancel = format!("{flag}.ext.cancelTransfer");
            assert_eq!(app.request(&route, "{}").unwrap(), "[]");
            assert!(app.request(&route, r#"{"unknown":true}"#).is_err());
            assert!(
                app.request(&cancel, r#"{"version":"1.0","unknown":true}"#)
                    .is_err()
            );
            assert!(app.request(&cancel, r#"{"version":"1.0"}"#).is_err());
            samples["modules"][flag]["transfers"] = json!({"args":{},"result":[stopped]});
            samples["modules"][flag]["cancelTransfer"] =
                json!({"args":{"version":"0.0.3"},"result":stopped});
        }
        let task = json!({
            "transfers":{"args":{},"result":[stopped]},
            "cancelTransfer":{"args":{"version":"0.0.3"},"result":stopped},
            "refreshCatalog":{"args":{},"result":[{"version":"0.61.0","url":"https://github.com/fatedier/frp/releases","installed":false,"managed":false}]}
        });
        let row = json!({"name":"web","type":"tcp","localIP":"127.0.0.1","localPort":8080,"remotePort":8081,"customDomains":[],"crtPath":"","keyPath":"","multiplexer":""});
        let mut shown = row.clone();
        shown["editable"] = json!(true);
        let name = json!({"zh":false,"name":"office.toml"});
        let note = json!({"zh":true,"name":"office.toml","note":"preview"});
        let mut frpc = json!({
            "listConfigs":{"args":{"zh":false},"result":[{"name":"office.toml","active":true,"note":"preview","path":"/frpc/office.toml"}]},
            "createConfig":{"args":note,"result":true},
            "setConfigNote":{"args":note,"result":true},
            "setActiveConfig":{"args":name,"result":true},
            "deleteConfig":{"args":name,"result":false},
            "getRawConfig":{"args":name,"result":{"name":"office.toml","content":"# config"}},
            "saveRawConfig":{"args":{"zh":false,"name":"office.toml","previous":"# config","content":"# updated"},"result":false},
            "getProxies":{"args":{"zh":true},"result":{"profile":"office.toml","rows":[shown]}},
            "addProxy":{"args":{"zh":false,"profile":"office.toml","proxy":row},"result":true},
            "updateProxy":{"args":{"zh":true,"name":"web","profile":"office.toml","proxy":row},"result":true},
            "removeProxy":{"args":{"zh":true,"name":"web","profile":"office.toml"},"result":true}
        });
        frpc.as_object_mut()
            .unwrap()
            .extend(task.as_object().unwrap().clone());
        samples["modules"]["opensearch"] = json!({
            "documentTarget":{"args":{"bin":"/engine"},"result":{"id":"engine","log":"example.log","caCert":"/ca.crt","caKey":"/ca.key","cachedDevMode":false}},
            "fetchDevModeState":{"args":{"bin":"/engine"},"result":true},
            "applyDevMode":{"args":{"bin":"/engine","enable":false},"result":false},
            "configureLocalTLS":{"args":{"bin":"/engine","caCert":"/ca.crt","caKey":"/ca.key"},"result":{"backup":"/backup","directory":"/generated","caCert":"/ca.crt"}},
            "openTlsDirectory":{"args":{"bin":"/engine","directory":"/generated"},"result":true},
            "prepareDashboards":{"args":{"bin":"/engine","pid":234},"result":"ready"},
            "openDashboards":{"args":{"bin":"/engine","pid":234,"generation":"ready"},"result":"http://127.0.0.1:5601"},
            "dashboardProgress":{"args":{},"result":"starting"},
            "stopDashboards":{"args":{},"result":true}
        });
        samples["modules"]["frpc"] = frpc;
        samples["modules"]["frps"] = task;
        samples["modules"]["frps"]["getDashboard"] =
            json!({"args":{},"result":"http://127.0.0.1:7500/"});
        let target = json!({"bin":"/kafka/bin/kafka-server-start.sh","javaHome":"/jdk"});
        let binding = json!({"javaHome":"/jdk","javaMajor":21});
        samples["modules"]["kafka"] = json!({
            "javaBindings":{"args":{"refresh":true},"result":{"candidates":[{"home":"/jdk","major":21,"version":"21.0.2"}],"bindings":{"/kafka/bin/kafka-server-start.sh":binding}}},
            "setJavaBinding":{"args":target,"result":binding},
            "fetchTopics":{"args":target,"result":["example"]},
            "createTopic":{"args":{"bin":target["bin"],"javaHome":"/jdk","name":"example","partitions":1},"result":true},
            "deleteTopic":{"args":{"bin":target["bin"],"javaHome":"/jdk","name":"example"},"result":true},
            "transfers":{"args":{},"result":[stopped]},
            "cancelTransfer":{"args":{"version":"0.0.3"},"result":stopped}
        });
        samples["modules"]["ntp-server"] = json!({
            "transfers":{"args":{},"result":[stopped]},
            "cancelTransfer":{"args":{"version":"0.0.3"},"result":stopped}
        });
        samples["modules"]["git"] = json!({
            "checkInstalled": {
                "args": {},
                "result": {
                    "generation": "1", "installed": true, "version": "git version 2.49.0",
                    "managers": {"brew": true, "port": false}
                }
            },
            "check": {
                "args": {"generation": "1"},
                "result": [
                    {"label":"Git Version","ok":true,"value":"git --version","message":"git version 2.49.0"},
                    {"label":"Git LFS","ok":false,"value":"git-lfs --version","message":"git-lfs: command not found"}
                ]
            },
            "openTerminal": {
                "args": {"source":"brew","confirmed":true,"resumeOnly":false,"cols":80,"rows":24},
                "result": opened(Some(43))
            }
        });
        std::fs::write(dest, serde_json::to_vec(&samples).unwrap()).unwrap();
    }
}

#[cfg(unix)]
fn plugin_samples(root: &std::path::Path, call: &impl Fn(&str, Value) -> Value) -> Value {
    use std::fs;
    for id in ["local-one", "local-two", "bad"] {
        let package = root.join("plugins").join(id);
        fs::create_dir_all(&package).unwrap();
        fs::write(package.join("entry.js"), "").unwrap();
        let manifest = json!({"id":id,"name":id,"version":"1.0.0","apiVersion":1,"module":{"typeFlag":id},"entry":{"render":"entry.js"}});
        fs::write(
            package.join("plugin.json"),
            if id == "bad" {
                "{".into()
            } else {
                manifest.to_string()
            },
        )
        .unwrap();
    }
    use sha2::{Digest, Sha256};
    let raw = fs::read_to_string(root.join("plugins/local-one/plugin.json")).unwrap();
    let token = format!(
        "{:x}",
        Sha256::digest(format!("fixture:local-one:1.0.0:{raw}"))
    );
    fs::write(root.join(".plugin-install-secret"), "fixture").unwrap();
    fs::write(root.join("plugins.json"),json!({"version":2,"plugins":{"local-one":{"activeVersion":"1.0.0","installToken":token,"enabled":false}}}).to_string()).unwrap();
    call("plugins.catalog", json!({}))
}

#[cfg(target_os = "macos")]
fn clickhouse_samples(app: &AppContext) -> Value {
    assert!(app.request("clickhouse.ext.openPanel", "{}").is_err());
    assert!(
        app.request("clickhouse.ext.openPanel", r#"{"port":3488}"#)
            .is_err()
    );
    assert!(
        app.request("clickhouse.configRead", r#"{"target":"config.xml"}"#)
            .is_ok()
    );
    assert!(
        app.request("clickhouse.configRead", r#"{"target":"../users.xml"}"#)
            .is_err()
    );
    json!({"openPanel": {"args": {}, "result": "http://127.0.0.1:3488"}})
}

#[cfg(target_os = "macos")]
fn temporal_samples(app: &AppContext) -> Value {
    assert!(app.request("temporal.ext.openPanel", "{}").is_err());
    assert!(
        app.request("temporal.ext.openPanel", r#"{"port":8233}"#)
            .is_err()
    );
    assert!(
        app.request("temporal.configRead", r#"{"target":"ui"}"#)
            .is_ok()
    );
    assert!(
        app.request("temporal.configRead", r#"{"target":"../temporal-ui.yaml"}"#)
            .is_err()
    );
    json!({"openPanel": {"args": {}, "result": "http://127.0.0.1:8233/"}})
}

#[cfg(target_os = "macos")]
fn temporal_cli_samples(app: &AppContext) -> Value {
    assert!(
        app.request("temporal-cli.ext.webUrl", r#"{"port":8233}"#)
            .is_err()
    );
    let result: Option<String> =
        serde_json::from_str(&app.request("temporal-cli.ext.webUrl", "{}").unwrap()).unwrap();
    assert!(result.is_none());
    json!({"webUrl": {"args": {}, "result": result}})
}

#[cfg(target_os = "macos")]
fn neo4j_samples(app: &AppContext, root: &std::path::Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let fixture = root.canonicalize().unwrap().join("neo4j-wire");
    let jdk = fixture.join("jdk");
    let distribution = fixture.join("community");
    let java = jdk.join("bin/java");
    let neo4j = distribution.join("bin/neo4j");
    for folder in [
        jdk.join("bin"),
        distribution.join("bin"),
        distribution.join("lib"),
    ] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(
        &java,
        "#!/bin/sh\nprintf '%s\n' 'openjdk version \"21.0.99\"' >&2\n",
    )
    .unwrap();
    fs::write(&neo4j, "#!/bin/sh\nprintf '%s\n' 'neo4j 5.26.35'\n").unwrap();
    for command in [&java, &neo4j] {
        fs::set_permissions(command, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::write(distribution.join("lib/neo4j-5.26.35.jar"), "").unwrap();
    let call = |name: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(name, &args.to_string()).unwrap()).unwrap()
    };
    call(
        "javaPreferences.save",
        json!({"dirs":[jdk],"notes":{},"selected":""}),
    );
    let found = call(
        "application.installed",
        json!({"targets":[{"module":"neo4j","dirs":[distribution]}],"mode":"refresh"}),
    );
    assert!(
        found[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(neo4j))
    );
    assert!(app.request("neo4j.ext.webUrl", r#"{"port":7474}"#).is_err());
    assert!(
        app.request(
            "neo4j.ext.setJavaBinding",
            r#"{"bin":"/external","javaHome":"/external"}"#
        )
        .is_err()
    );
    let choice = json!({"bin":neo4j,"javaHome":jdk});
    let binding = call("neo4j.ext.setJavaBinding", choice.clone());
    assert_eq!(binding, json!({"javaHome":jdk,"javaMajor":21}));
    let bindings = call("neo4j.ext.javaBindings", json!({}));
    assert_eq!(bindings["bindings"][neo4j.to_str().unwrap()], binding);
    json!({
        "javaBindings":{"args":{},"result":bindings},
        "setJavaBinding":{"args":choice,"result":binding},
        "webUrl":{"args":{},"result":call("neo4j.ext.webUrl", json!({}))}
    })
}

fn zincsearch_samples(app: &AppContext) -> Value {
    let config: Value = serde_json::from_str(
        &app.request("zincsearch.configRead", r#"{"target":"config"}"#)
            .unwrap(),
    )
    .unwrap();
    assert!(
        config["path"]
            .as_str()
            .unwrap()
            .ends_with("/zincsearch/zincsearch.env")
    );
    assert!(
        app.request("zincsearch.configRead", r#"{"target":"../../outside.env"}"#)
            .is_err()
    );
    assert!(
        app.request("zincsearch.ext.webUrl", r#"{"port":4080}"#)
            .is_err()
    );
    let url: Option<String> =
        serde_json::from_str(&app.request("zincsearch.ext.webUrl", "{}").unwrap()).unwrap();
    assert!(url.is_none());
    json!({"webUrl":{"args":{},"result":url}})
}
