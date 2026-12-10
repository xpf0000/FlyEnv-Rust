use flyenv_module_api::module::{ModuleManifest, SoftwareModule};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

type Module = Arc<dyn SoftwareModule>;
type Factory = Box<dyn Fn() -> Result<Module> + Send + Sync>;

struct Entry {
    lists: crate::installed::ListCache,
    manifest: ModuleManifest,
    create: Factory,
    instance: Mutex<Option<Module>>,
}

#[derive(Default)]
pub struct ModuleRegistry(BTreeMap<&'static str, Entry>);

fn identifier(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_alphabetic())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
impl ModuleRegistry {
    pub fn register(
        &mut self,
        manifest: ModuleManifest,
        create: impl Fn() -> Result<Module> + Send + Sync + 'static,
    ) -> Result<()> {
        if self.0.contains_key(manifest.type_flag) {
            return Err(Error::new("duplicate_module", manifest.type_flag));
        }
        let id = manifest.type_flag;
        if !identifier(id)
            || matches!(id, "terminal" | "settings" | "application")
            || id.ends_with("Preferences")
        {
            return Err(Error::new("manifest", id));
        }
        for (index, cap) in manifest.capabilities.iter().enumerate() {
            if !matches!(
                *cap,
                "installations" | "service" | "check" | "versions" | "config" | "logs" | "terminal"
            ) || manifest.capabilities[..index].contains(cap)
            {
                return Err(Error::new("manifest", cap));
            }
        }
        self.0.insert(
            manifest.type_flag,
            Entry {
                lists: Default::default(),
                manifest,
                create: Box::new(create),
                instance: Mutex::default(),
            },
        );
        Ok(())
    }

    pub fn manifests(&self) -> Vec<ModuleManifest> {
        self.0.values().map(|entry| entry.manifest).collect()
    }

    pub fn get(&self, id: &str) -> Result<Module> {
        let entry = self
            .0
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        let mut slot = lock(&entry.instance)?;
        if let Some(module) = slot.as_ref() {
            return Ok(module.clone());
        }
        let module = (entry.create)()?;
        let actual = module.manifest();
        if actual.type_flag != id || actual.capabilities != entry.manifest.capabilities {
            return Err(Error::new("manifest", id));
        }
        for (cap, present) in [
            ("installations", module.installations().is_some()),
            ("check", module.check_provider().is_some()),
            ("service", module.service().is_some()),
            ("versions", module.versions().is_some()),
            ("config", module.config().is_some()),
            ("logs", module.logs().is_some()),
        ] {
            if actual.capabilities.contains(&cap) != present {
                return Err(Error::new("manifest", cap));
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for operation in module.operations() {
            if !identifier(operation.name) || !names.insert(operation.name) {
                return Err(Error::new("manifest", operation.name));
            }
        }
        *slot = Some(module.clone());
        Ok(module)
    }

    pub(crate) fn invalidate_lists(&self) -> Result<()> {
        for entry in self.0.values() {
            entry.lists.invalidate()?;
        }
        Ok(())
    }

    pub(crate) fn preferences_saved(&self, id: &str, dirs: &[std::path::PathBuf]) -> Result<()> {
        if let Some(entry) = self.0.get(id) {
            entry.lists.preferences_saved(dirs)?;
        }
        Ok(())
    }

    pub(crate) fn installed(
        &self,
        id: &str,
        dirs: &[std::path::PathBuf],
        mode: crate::installed::QueryMode,
    ) -> Result<crate::installed::InstalledList> {
        let entry = self
            .0
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        if !entry.manifest.capabilities.contains(&"installations") {
            return Err(Error::new("unsupported_capability", "scan"));
        }
        let revision = || -> Result<u64> {
            Ok(lock(&entry.instance)?
                .as_ref()
                .and_then(|m| m.installations())
                .map_or(0, |p| p.installation_revision()))
        };
        let before = revision()?;
        entry.lists.query(
            id,
            mode,
            crate::installed::ScanInputs::new(dirs, before),
            || {
                let module = self.get(id)?;
                let rows = module
                    .installations()
                    .ok_or_else(|| Error::new("unsupported_capability", "scan"))?
                    .scan(dirs)?;
                if revision()? != before {
                    return Err(Error::new(
                        "superseded",
                        "Installation changed during query",
                    ));
                }
                Ok(rows)
            },
        )
    }

    pub fn shutdown(&self) -> Result<()> {
        let mut first_error = None;
        for entry in self.0.values() {
            let module = lock(&entry.instance)?.clone();
            if let Some(module) = module
                && let Err(error) = module.shutdown()
            {
                first_error.get_or_insert(error);
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}
