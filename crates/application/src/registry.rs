use flyenv_module_api::module::{ModuleManifest, SoftwareModule};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

type Module = Arc<dyn SoftwareModule>;
type Factory = Box<dyn Fn() -> Result<Module> + Send + Sync>;

struct Entry {
    manifest: ModuleManifest,
    create: Factory,
    instance: Mutex<Option<Module>>,
}

#[derive(Default)]
pub struct ModuleRegistry(BTreeMap<&'static str, Entry>);

impl ModuleRegistry {
    pub fn register(
        &mut self,
        manifest: ModuleManifest,
        create: impl Fn() -> Result<Module> + Send + Sync + 'static,
    ) -> Result<()> {
        if self.0.contains_key(manifest.type_flag) {
            return Err(Error::new("duplicate_module", manifest.type_flag));
        }
        self.0.insert(
            manifest.type_flag,
            Entry {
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
        *slot = Some(module.clone());
        Ok(module)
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
