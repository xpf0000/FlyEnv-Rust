//! Official service adapters use the standard providers behind a per-install
//! gate. Neither a metadata-only package nor a caller-provided module ID may
//! register an extension on the built-in registry.
use super::{Catalog, Report, disk::Scope, state};
use crate::registry::ModuleRegistry;
use flyenv_kafka::{JavaInstallations, KafkaModule};
use flyenv_ntp_server::NtpModule;
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize as WriterCount, Ordering as Order};
use std::{
    path::Path,
    sync::{Arc, LazyLock, OnceLock, RwLock},
};

const OPENSEARCH: &str = flyenv_opensearch::MANIFEST.type_flag;
static OPENSEARCH_PACKAGE: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("opensearch.json")));
const FRPC: &str = flyenv_frp::frpc::MANIFEST.type_flag;
const FRPS: &str = flyenv_frp::frps::MANIFEST.type_flag;
static FRPC_PACKAGE: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("frpc.json")));
static FRPS_PACKAGE: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("frps.json")));
const LLAMA: &str = flyenv_llama_cpp::MANIFEST.type_flag;
static LLAMA_PACKAGE: LazyLock<serde_json::Result<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../plugins/llama-cpp/official.json"))
});
const NTP: &str = flyenv_ntp_server::MANIFEST.type_flag;
const KAFKA: &str = flyenv_kafka::MANIFEST.type_flag;
static NTP_PACKAGE: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("ntp-server.json")));
static KAFKA_PACKAGE: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("kafka.json")));
/// Static schema lookup only. No plugin services, install slots, approvals
/// or registries are opened by the browser-data converter.
pub(crate) fn desktop_preference(flag: &str, capability: &str) -> bool {
    if !matches!(capability, "config" | "installations") {
        return false;
    }
    [
        flyenv_kafka::MANIFEST,
        flyenv_ntp_server::MANIFEST,
        flyenv_opensearch::MANIFEST,
        flyenv_frp::frpc::MANIFEST,
        flyenv_frp::frps::MANIFEST,
        flyenv_llama_cpp::MANIFEST,
    ]
    .iter()
    .any(|m| m.type_flag == flag && m.capabilities.contains(&capability))
}
fn unavailable() -> Error {
    Error::new(
        "plugin_unavailable",
        "The installed service adapter is unavailable",
    )
}

#[derive(Clone)]
struct ServiceDependencies {
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    java: JavaInstallations,
}

#[derive(Default)]
pub(super) struct Services {
    frpc: Slot,
    frps: Slot,
    ntp: Slot,
    kafka: Slot,
    opensearch: Slot,
    llama: Slot,
    dependencies: OnceLock<ServiceDependencies>,
}

#[derive(Default)]
pub(super) struct Slot(RwLock<OnceLock<Result<ModuleRegistry>>>, Arc<WriterCount>);

// Long-running plugin requests hold a reader until their last process is
// registered. Signal withdrawal before queuing a writer behind those readers.
struct Withdrawal<'a>(&'a WriterCount);
impl Drop for Withdrawal<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Order::AcqRel);
    }
}

impl Slot {
    fn withdrawing(&self) -> Withdrawal<'_> {
        self.1.fetch_add(1, Order::AcqRel);
        Withdrawal(&self.1)
    }
    // Close admission before retiring this installation. If shutdown or the
    // disk transaction fails, the current registry remains reachable for retry.
    pub(super) fn replacing(&self, change: impl FnOnce() -> Result<bool>) -> Result<bool> {
        let _withdrawal = self.withdrawing();
        let mut slot = self.0.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get() {
            registry.shutdown()?;
        }
        let result = change()?;
        slot.take();
        Ok(result)
    }

    fn shutdown(&self) -> Result<()> {
        let _withdrawal = self.withdrawing();
        let slot = self.0.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get() {
            registry.shutdown()?;
        }
        Ok(())
    }
}

impl Services {
    pub(super) fn slot(&self, id: &str) -> Option<&Slot> {
        match id {
            FRPC => Some(&self.frpc),
            FRPS => Some(&self.frps),
            NTP => Some(&self.ntp),
            OPENSEARCH => Some(&self.opensearch),
            LLAMA => Some(&self.llama),
            KAFKA => Some(&self.kafka),
            _ => None,
        }
    }

    pub(super) fn annotate(&self, dir: &Scope, report: &mut Report) -> Result<()> {
        let records = std::cell::OnceCell::new();
        for item in &mut report.items {
            if item.module != item.id
                || item.enabled_preference == Some(false)
                || item.eligibility != "metadataVerified"
            {
                continue;
            }
            let expected = match item.id.as_str() {
                FRPC => FRPC_PACKAGE.as_ref().map_err(|_| unavailable())?,
                FRPS => FRPS_PACKAGE.as_ref().map_err(|_| unavailable())?,
                NTP => NTP_PACKAGE.as_ref().map_err(|_| unavailable())?,
                OPENSEARCH if self.dependencies.get().is_some() => {
                    OPENSEARCH_PACKAGE.as_ref().map_err(|_| unavailable())?
                }
                KAFKA if self.dependencies.get().is_some() => {
                    KAFKA_PACKAGE.as_ref().map_err(|_| unavailable())?
                }
                LLAMA if cfg!(target_arch = "aarch64") && self.dependencies.get().is_some() => {
                    LLAMA_PACKAGE.as_ref().map_err(|_| unavailable())?
                }
                _ => continue,
            };
            let state = records
                .get_or_init(|| state::load(dir))
                .as_ref()
                .map_err(Clone::clone)?;
            if state["plugins"][&item.id]["source"] != "official" {
                continue;
            }
            let raw = dir.text(
                &Path::new(&item.relative_path).join("plugin.json"),
                1024 * 1024,
            )?;
            item.executable = serde_json::from_str::<Value>(&raw).is_ok_and(|v| &v == expected);
        }
        Ok(())
    }
    fn each(&self, mut run: impl FnMut(&str, &Slot) -> Result<()>) -> Result<()> {
        let mut result = Ok(());
        // Drain clients before servers. Keep trying after the first error.
        for (id, slot) in [
            (NTP, &self.ntp),
            (KAFKA, &self.kafka),
            (OPENSEARCH, &self.opensearch),
            (LLAMA, &self.llama),
            (FRPC, &self.frpc),
            (FRPS, &self.frps),
        ] {
            result = result.and(run(id, slot));
        }
        result
    }
    fn shutdown(&self) -> Result<()> {
        self.each(|_, slot| slot.shutdown())
    }
}

fn frp_registry<const CLIENT: bool>(
    root: std::path::PathBuf,
    manifest: flyenv_module_api::module::ModuleManifest,
) -> Result<ModuleRegistry> {
    let mut registry = ModuleRegistry::default();
    registry.register(manifest, move || {
        let settings = root.clone();
        Ok(Arc::new(flyenv_frp::FrpModule::<CLIENT>::with_locale(
            &root,
            move || crate::settings::get(&settings).is_ok_and(|s| s.is_chinese()),
        )?))
    })?;
    Ok(registry)
}
impl Catalog {
    // Configured only by the full application composition. Keep the dependencies
    // in memory without opening plugin data until an authorized request.
    pub(crate) fn configure_plugin_services(
        &self,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        java: JavaInstallations,
    ) -> Result<()> {
        self.runtime
            .services
            .dependencies
            .set(ServiceDependencies {
                cache,
                environment,
                java,
            })
            .map_err(|_| Error::new("duplicate_module", KAFKA))
    }

    fn service_registry(&self, id: &str) -> Result<ModuleRegistry> {
        let root = self.runtime.root.clone();
        match id {
            FRPC => frp_registry::<true>(root, flyenv_frp::frpc::MANIFEST),
            FRPS => frp_registry::<false>(root, flyenv_frp::frps::MANIFEST),
            NTP => {
                let mut registry = ModuleRegistry::default();
                registry.register(flyenv_ntp_server::MANIFEST, move || {
                    Ok(Arc::new(NtpModule::new(&root)?))
                })?;
                Ok(registry)
            }
            OPENSEARCH => {
                let deps = self
                    .runtime
                    .services
                    .dependencies
                    .get()
                    .ok_or_else(unavailable)?
                    .clone();
                let mut registry = ModuleRegistry::with_environment(deps.environment.clone());
                let writers = self.runtime.services.opensearch.1.clone();
                registry.register(flyenv_opensearch::MANIFEST, move || {
                    let pending = writers.clone();
                    Ok(Arc::new(
                        flyenv_opensearch::OpenSearchModule::new(
                            &root,
                            deps.cache.clone(),
                            deps.environment.clone(),
                        )?
                        .with_withdrawal(move || pending.load(Order::Acquire) > 0),
                    ))
                })?;
                Ok(registry)
            }
            LLAMA if cfg!(target_arch = "aarch64") => {
                let mut registry = ModuleRegistry::default();
                let writers = self.runtime.services.llama.1.clone();
                registry.register(flyenv_llama_cpp::MANIFEST, move || {
                    let pending = writers.clone();
                    Ok(Arc::new(
                        flyenv_llama_cpp::LlamaModule::new(&root)?
                            .with_withdrawal(move || pending.load(Order::Acquire) > 0),
                    ))
                })?;
                Ok(registry)
            }
            KAFKA => {
                let deps = self
                    .runtime
                    .services
                    .dependencies
                    .get()
                    .ok_or_else(unavailable)?
                    .clone();
                let mut registry = ModuleRegistry::with_environment(deps.environment.clone());
                registry.register(flyenv_kafka::MANIFEST, move || {
                    Ok(Arc::new(KafkaModule::new(
                        &root,
                        deps.cache.clone(),
                        deps.environment.clone(),
                        deps.java.clone(),
                    )?))
                })?;
                Ok(registry)
            }
            _ => Err(unavailable()),
        }
    }

    // Even when the state file cannot be decoded, the user may stop an
    // already-owned process. Never activate an adapter through this path.
    pub(crate) fn stop_owned<T>(
        &self,
        id: &str,
        stop: impl FnOnce(&ModuleRegistry) -> Result<T>,
    ) -> Option<Result<T>> {
        let gate = self.runtime.services.slot(id)?.0.read().ok()?;
        let registry = gate.get()?.as_ref().ok()?;
        registry.loaded(id)?;
        Some(stop(registry))
    }
    pub(crate) fn shutdown_services(&self) -> Result<()> {
        self.runtime.services.shutdown()
    }

    pub(super) fn reconcile_services(
        &self,
        builtins: &ModuleRegistry,
        report: &Report,
    ) -> Result<()> {
        let services = &self.runtime.services;
        services.each(|id, slot| self.reconcile_service(builtins, report, id, slot))
    }

    // An external removal or invalid manifest must not orphan a live service.
    // Recheck under the writer gate so an old scan cannot retire a new install.
    fn reconcile_service(
        &self,
        builtins: &ModuleRegistry,
        report: &Report,
        id: &str,
        gate: &Slot,
    ) -> Result<()> {
        if authorized(report, id) || gate.0.read().map_err(|_| unavailable())?.get().is_none() {
            return Ok(());
        }
        let _withdrawal = gate.withdrawing();
        let mut slot = gate.0.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get()
            && !authorized(&self.inspect_report(builtins)?, id)
        {
            registry.shutdown()?;
            slot.take();
        }
        Ok(())
    }
    pub(super) fn service_request<T>(
        &self,
        builtins: &ModuleRegistry,
        id: &str,
        gate: &Slot,
        run: impl FnOnce(&ModuleRegistry) -> Result<T>,
    ) -> Result<T> {
        let slot = gate.0.read().map_err(|_| unavailable())?;
        let report = self.inspect_report(builtins)?;
        if !authorized(&report, id) {
            drop(slot);
            self.reconcile_service(builtins, &report, id, gate)?;
            return Err(unavailable());
        }
        let selected = slot.get_or_init(|| self.service_registry(id));
        run(selected.as_ref().map_err(Clone::clone)?)
    }
}

fn authorized(report: &Report, id: &str) -> bool {
    report
        .items
        .iter()
        .any(|row| row.id == id && row.executable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_module_api::module::{ModuleManifest, SoftwareModule};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Probe {
        id: &'static str,
        calls: Arc<AtomicUsize>,
        fail: bool,
    }
    impl SoftwareModule for Probe {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest {
                type_flag: self.id,
                capabilities: &[],
            }
        }
        fn shutdown(&self) -> Result<()> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.fail {
                Err(Error::new("stopping", self.id))
            } else {
                Ok(())
            }
        }
    }

    fn install(services: &Services, id: &'static str, fail: bool) -> Result<Arc<AtomicUsize>> {
        let calls = Arc::new(AtomicUsize::new(0));
        let module = Arc::new(Probe {
            id,
            fail,
            calls: calls.clone(),
        });
        let mut registry = ModuleRegistry::default();
        registry.register(module.manifest(), move || Ok(module.clone()))?;
        registry.get(id)?;
        let gate = services.slot(id).unwrap().0.read().unwrap();
        assert!(gate.set(Ok(registry)).is_ok());
        Ok(calls)
    }

    #[test]
    fn stale_desktop_actions_do_not_stop_a_service_when_the_catalog_cannot_be_verified()
    -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let profile = tmp.path().join("profile");
        let run = tmp.path().join("run");
        std::fs::create_dir(&run)?;
        let catalog = Catalog::test_desktop(&profile, &run);
        let calls = install(&catalog.runtime.services, OPENSEARCH, false)?;
        let registry = ModuleRegistry::default();
        let license = crate::licensing::Authority::new(&profile);
        let records = run.join("plugins.json");
        for raw in [
            "{invalid",
            r#"{"version":2,"plugins":{"opensearch":{"activeVersion":"0.1.1","installToken":"unavailable"}}}"#,
            r#"{"version":2,"plugins":{}}"#,
        ] {
            std::fs::write(&records, raw)?;
            for (action, input) in [
                ("toggle", r#"{"id":"opensearch","enabled":false}"#),
                ("uninstall", r#"{"id":"opensearch"}"#),
            ] {
                assert!(catalog.change(&registry, &license, action, input).is_err());
                assert_eq!(calls.load(Ordering::SeqCst), 0);
                assert_eq!(std::fs::read_to_string(&records)?, raw);
            }
        }
        crate::plugins::changes::tests::publish(
            &catalog, OPENSEARCH, "0.1.1", OPENSEARCH, "entry",
        )?;
        let request = r#"{"id":"opensearch","enabled":false}"#;
        assert!(catalog.change(&registry, &license, "toggle", request)?);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let saved: Value = serde_json::from_slice(&std::fs::read(records)?).unwrap();
        assert_eq!(saved["plugins"][OPENSEARCH]["enabled"], false);
        Ok(())
    }

    #[test]
    fn withdrawal_visible_before_waiting_for_active_request_and_cleared_on_failure() {
        let gate = Slot::default();
        let active = gate.0.read().unwrap();
        std::thread::scope(|scope| {
            let result = scope.spawn(|| gate.replacing(|| Err(unavailable())));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while gate.1.load(Order::Acquire) == 0 {
                assert!(std::time::Instant::now() < deadline);
                std::thread::yield_now();
            }
            drop(active);
            assert!(result.join().unwrap().is_err());
            assert_eq!(gate.1.load(Order::Acquire), 0);
        });
    }
    #[test]
    fn shutdown_attempts_both_services_and_failed_replacement_keeps_its_owner() -> Result<()> {
        let services = Services::default();
        let ntp = install(&services, NTP, true)?;
        let kafka = install(&services, KAFKA, false)?;
        assert!(
            services
                .ntp
                .replacing(|| panic!("must not commit"))
                .is_err()
        );
        assert!(services.ntp.0.read().unwrap().get().is_some());
        assert_eq!(services.shutdown().unwrap_err().message, NTP);
        assert_eq!(ntp.load(Ordering::SeqCst), 2);
        assert_eq!(kafka.load(Ordering::SeqCst), 1);
        let _request = services.ntp.0.read().unwrap();
        assert!(services.kafka.replacing(|| Err(unavailable())).is_err());
        assert!(services.kafka.0.read().unwrap().get().is_some());
        services.kafka.replacing(|| Ok(true))?;
        assert!(services.kafka.0.read().unwrap().get().is_none());
        Ok(())
    }

    #[test]
    fn kafka_requires_composition_and_neither_factory_opens_data_until_authorized() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let catalog = Catalog::new(temp.path());
        assert!(catalog.service_registry(KAFKA).is_err());
        let ntp = catalog.service_registry(NTP)?;
        assert!(ntp.loaded(NTP).is_none());
        catalog.configure_plugin_services(
            Arc::new(VersionCache::new(temp.path().to_owned())),
            Arc::default(),
            Arc::new(|_| panic!("Java must remain lazy")),
        )?;
        let kafka = catalog.service_registry(KAFKA)?;
        assert!(kafka.loaded(KAFKA).is_none());
        let result = catalog.with_registry(&ModuleRegistry::default(), KAFKA, |_| -> Result<()> {
            panic!("missing install")
        });
        assert_eq!(result.unwrap_err().code, "plugin_unavailable");
        assert!(!temp.path().join(KAFKA).exists());
        assert!(!temp.path().join(NTP).exists());
        Ok(())
    }
}
