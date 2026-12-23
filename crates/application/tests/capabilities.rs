use flyenv_application::{AppContext, registry::ModuleRegistry};
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    service::Installation,
};
use flyenv_shared::Result;
use std::{path::PathBuf, sync::Arc};

const SCANNER: ModuleManifest = ModuleManifest {
    type_flag: "runtime-a",
    capabilities: &["installations"],
};

struct Runtime;
impl InstallationProvider for Runtime {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        Ok(dirs
            .iter()
            .map(|dir| Installation {
                components: Default::default(),
                bin: dir.join("rt"),
                version: "1.2".into(),
                source: "fixture".into(),
                in_path: false,
                in_environment: false,
                aliases: vec![],
                install_dir: dir.clone(),
                paths: Default::default(),
            })
            .collect())
    }
}
impl SoftwareModule for Runtime {
    fn manifest(&self) -> ModuleManifest {
        SCANNER
    }
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Project {
            id: String,
        }
        vec![flyenv_module_api::module::ModuleOperation::new(
            "projectStatus",
            |project: Project| match project.id.as_str() {
                "website" => Ok("running"),
                "job" => Ok("stopped"),
                _ => Err(flyenv_shared::Error::new("unknown_project", project.id)),
            },
        )]
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
}

#[test]
fn discovery_requires_no_service_or_config_check() {
    let mut modules = ModuleRegistry::default();
    modules.register(SCANNER, || Ok(Arc::new(Runtime))).unwrap();
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::with_registry(root.path().into(), modules);
    let rows: serde_json::Value = serde_json::from_str(
        &app.request("runtime-a.scan", r#"{"dirs":["fixture"]}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(rows[0]["version"], "1.2");
    for (project, expected) in [("website", "running"), ("job", "stopped")] {
        let body = serde_json::json!({"id": project}).to_string();
        let state = app.request("runtime-a.ext.projectStatus", &body).unwrap();
        assert_eq!(serde_json::from_str::<String>(&state).unwrap(), expected);
    }
    for operation in [
        "status",
        "start",
        "startVersion",
        "restart",
        "restartSaved",
        "stop",
        "stopVersion",
        "check",
    ] {
        let route = format!("runtime-a.{operation}");
        assert_eq!(
            app.request(&route, "{}").unwrap_err().code,
            "unsupported_capability",
            "{route}"
        );
    }
}

#[test]
fn module_owned_readonly_operations_have_closed_input_and_route_names() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let prefix: PathBuf =
        serde_json::from_str(&app.request("nginx.ext.prefix", "{}").unwrap()).unwrap();
    let log: PathBuf = serde_json::from_str(
        &app.request("nginx.ext.logPath", r#"{"kind":"access"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(log, prefix.join("logs/access.log"));
    for (route, args, code) in [
        ("nginx.ext.versionProfile", r#"{"path":"/"}"#, "argument"),
        ("nginx.ext.logPath", "{}", "argument"),
        ("nginx.ext.logPath", r#"{"kind":"../secrets"}"#, "argument"),
        ("nginx.ext.prefix", r#"{"path":"/"}"#, "argument"),
        ("nginx.ext.status", "{}", "method"),
        ("unknown.ext.prefix", "{}", "unknown_module"),
    ] {
        assert_eq!(app.request(route, args).unwrap_err().code, code);
    }
    app.shutdown().unwrap();
    assert_eq!(
        app.request("nginx.ext.prefix", "{}").unwrap_err().code,
        "closed"
    );
}

#[test]
fn invalid_capabilities_and_reserved_module_ids_are_rejected() {
    for (id, caps) in [
        ("terminal", &[][..]),
        ("test", &["logs", "logs"]),
        ("test", &["typo"]),
        ("nested.id", &[]),
    ] {
        let mut registry = ModuleRegistry::default();
        assert!(
            registry
                .register(
                    ModuleManifest {
                        type_flag: id,
                        capabilities: caps
                    },
                    || unreachable!()
                )
                .is_err()
        );
    }
}

#[test]
fn independent_tool_cannot_shadow_an_existing_standard_route() {
    use flyenv_module_api::module::ModuleOperation;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Inspect {
        value: u32,
    }

    struct Tool;
    const TOOL: ModuleManifest = ModuleManifest {
        type_flag: "inspector",
        capabilities: &[],
    };
    impl SoftwareModule for Tool {
        fn manifest(&self) -> ModuleManifest {
            TOOL
        }
        fn operations(&self) -> Vec<ModuleOperation<'_>> {
            vec![ModuleOperation::new("status", |arg: Inspect| Ok(arg.value))]
        }
    }
    let root = tempfile::tempdir().unwrap();
    let mut modules = ModuleRegistry::default();
    modules.register(TOOL, || Ok(Arc::new(Tool))).unwrap();
    let app = AppContext::with_registry(root.path().into(), modules);
    assert_eq!(
        app.request("inspector.ext.status", r#"{"value":7}"#)
            .unwrap(),
        "7"
    );
    for op in ["scan", "status"] {
        assert_eq!(
            app.request(&format!("inspector.{op}"), "{}")
                .unwrap_err()
                .code,
            "unsupported_capability"
        );
    }
    assert_eq!(
        app.request("inspector.ext.status", r#"{"value":"7"}"#)
            .unwrap_err()
            .code,
        "argument"
    );
    app.shutdown().unwrap();
    assert_eq!(
        app.request("inspector.ext.status", r#"{"value":7}"#)
            .unwrap_err()
            .code,
        "closed"
    );
}

#[test]
fn a_factory_must_supply_each_advertised_provider() {
    struct Missing;
    impl SoftwareModule for Missing {
        fn manifest(&self) -> ModuleManifest {
            SCANNER
        }
    }
    let mut registry = ModuleRegistry::default();
    registry
        .register(SCANNER, || Ok(Arc::new(Missing)))
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::with_registry(root.path().into(), registry);
    assert_eq!(
        app.request("runtime-a.scan", "{}").unwrap_err().code,
        "manifest"
    );
}
