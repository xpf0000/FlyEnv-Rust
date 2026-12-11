//! Exercise the real request boundary with observable provider calls.
use flyenv_application::{AppContext, registry::ModuleRegistry};
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    service::Installation,
};
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
};

#[derive(Default)]
struct Scanner {
    calls: AtomicUsize,
    revision: AtomicU64,
}
impl InstallationProvider for Scanner {
    fn installation_revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if dirs.first().is_some_and(|dir| dir.ends_with("failure")) {
            return Err(Error::new("query", "fixture failure"));
        }
        Ok(dirs
            .iter()
            .map(|dir| Installation {
                components: Default::default(),
                bin: dir.join("bin"),
                install_dir: dir.clone(),
                version: "1.2".into(),
                in_path: false,
                in_environment: false,
                aliases: vec![],
                source: "fixture".into(),
                paths: Default::default(),
            })
            .collect())
    }
}
const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "fixture",
    capabilities: &["installations"],
};
impl SoftwareModule for Scanner {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
}

#[test]
fn cache_modes_bulk_failure_revision_and_legacy_route_share_one_owner() {
    let root = tempfile::tempdir().unwrap();
    let mut modules = ModuleRegistry::default();
    let scanner = Arc::new(Scanner::default());
    let created = Arc::new(AtomicUsize::new(0));
    let instance = scanner.clone();
    let count = created.clone();
    modules
        .register(MANIFEST, move || {
            count.fetch_add(1, Ordering::Relaxed);
            Ok(instance.clone())
        })
        .unwrap();
    let app = AppContext::with_registry(root.path().into(), modules);
    let query = |mode: &str, dirs: &[&str]| -> Vec<Value> {
        serde_json::from_str(&app.request("application.installed", &json!({"mode":mode,"targets":[{"module":"fixture","dirs":dirs},{"module":"absent","dirs":[]}]}).to_string()).unwrap()).unwrap()
    };
    assert_eq!(query("cached", &[])[0]["state"], "unscanned");
    assert_eq!(created.load(Ordering::Relaxed), 0);
    let first = query("load", &[]);
    assert_eq!(first[0]["state"], "ready");
    assert_eq!(first[0]["items"], json!([]));
    assert_eq!(first[1]["error"]["code"], "unknown_module");
    query("load", &[]);
    assert_eq!(scanner.calls.load(Ordering::Relaxed), 1);
    let force = query("refresh", &["old"]);
    assert_eq!(
        force[0]["items"][0]["bin"],
        PathBuf::from("old").join("bin").to_str().unwrap()
    );
    assert_eq!(query("cached", &[])[0]["state"], "stale");
    assert_eq!(query("cached", &["old"])[0]["state"], "ready");
    let failure = query("load", &["failure"]);
    assert_eq!(failure[0]["state"], "failed");
    assert_eq!(failure[0]["items"], force[0]["items"]);
    assert_eq!(scanner.calls.load(Ordering::Relaxed), 3);
    let rows: Value =
        serde_json::from_str(&app.request("fixture.scan", r#"{"dirs":["next"]}"#).unwrap())
            .unwrap();
    assert_eq!(query("cached", &["next"])[0]["items"], rows);
    scanner.revision.fetch_add(1, Ordering::Release);
    assert_eq!(query("cached", &["next"])[0]["state"], "stale");
    assert_eq!(query("load", &["next"])[0]["state"], "ready");
    app.request("application.invalidateInstallations", "{}")
        .unwrap();
    assert_eq!(query("cached", &["next"])[0]["state"], "stale");
    assert_eq!(scanner.calls.load(Ordering::Relaxed), 5);
}
