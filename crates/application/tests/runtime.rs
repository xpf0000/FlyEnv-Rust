use flyenv_application::{AppContext, registry::ModuleRegistry};
use flyenv_module_api::module::{ModuleManifest, SoftwareModule};
use flyenv_shared::{Error, Result};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const TOOL: ModuleManifest = ModuleManifest {
    type_flag: "tool",
    capabilities: &[],
};

struct Tool(Arc<AtomicUsize>);
impl SoftwareModule for Tool {
    fn manifest(&self) -> ModuleManifest {
        TOOL
    }
    fn shutdown(&self) -> Result<()> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            Err(Error::new("busy", "Finish the tool operation"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn concurrent_clients_share_one_instance_and_shutdown_can_be_retried() {
    let data = tempfile::tempdir().unwrap();
    let opens = Arc::new(AtomicUsize::default());
    let stops = Arc::new(AtomicUsize::default());
    let mut modules = ModuleRegistry::default();
    let count = opens.clone();
    let stopped = stops.clone();
    modules
        .register(TOOL, move || {
            count.fetch_add(1, Ordering::SeqCst);
            Ok(Arc::new(Tool(stopped.clone())))
        })
        .unwrap();
    assert!(modules.register(TOOL, || unreachable!()).is_err());
    let app = Arc::new(AppContext::with_registry(data.path().into(), modules));
    let callers: Vec<_> = (0..8)
        .map(|_| {
            let app = app.clone();
            std::thread::spawn(move || app.request("tool.status", "{}").unwrap_err().code)
        })
        .collect();
    for caller in callers {
        assert_eq!(caller.join().unwrap(), "unsupported_capability");
    }
    assert_eq!(opens.load(Ordering::SeqCst), 1);
    assert_eq!(
        app.request("missing.status", "{}").unwrap_err().code,
        "unknown_module"
    );
    assert_eq!(
        app.request("application.shutdown", "{").unwrap_err().code,
        "json"
    );
    assert!(app.request("application.shutdown", "{}").is_err());
    assert!(app.request("settings.get", "{}").is_ok());
    app.shutdown().unwrap();
    app.shutdown().unwrap();
    assert_eq!(stops.load(Ordering::SeqCst), 2);
    assert_eq!(
        app.request("settings.get", "{}").unwrap_err().code,
        "closed"
    );
}

#[test]
fn module_open_failure_is_local_and_a_failed_factory_can_retry() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("nginx")).unwrap();
    std::fs::write(dir.path().join("nginx/foreign"), b"user file").unwrap();
    let app = AppContext::open(dir.path().into()).unwrap();
    assert_eq!(
        app.request("nginx.status", "{}").unwrap_err().code,
        "ownership"
    );
    assert!(app.request("settings.get", "{}").is_ok());
    std::fs::remove_file(dir.path().join("nginx/foreign")).unwrap();
    assert!(app.request("nginx.status", "null").is_ok());
    assert_eq!(
        app.request("nginx.start", "{}").unwrap_err().code,
        "argument"
    );
    assert_eq!(app.request("nginx.status", "{").unwrap_err().code, "json");
    assert_eq!(
        app.request("nginx.noSuchOperation", "{}").unwrap_err().code,
        "method"
    );
    let manifest = app.request("application.modules", "{}").unwrap();
    assert!(manifest.contains("nginx") && manifest.contains("service"));
}
