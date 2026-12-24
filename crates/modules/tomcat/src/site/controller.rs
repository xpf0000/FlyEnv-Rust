use super::*;
use flyenv_module_api::service::Phase;

#[derive(Deserialize, Serialize)]
pub struct Restart {
    pub bin: PathBuf,
    pub generation: u64,
}

#[derive(Deserialize, Serialize)]
pub struct Catalog {
    pub restart: Option<Restart>,
    pub revision: String,
    pub items: Vec<Site>,
    pub warning: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Add,
    Edit,
    Del,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub revision: String,
    pub action: Action,
    pub site: Site,
}

pub trait Registry: Send + Sync {
    fn release(&self, revision: &str, site: &Site) -> Result<()>;
    fn read(&self) -> Result<Catalog>;
    fn save(&self, change: Change, check: &mut dyn FnMut(&[Site]) -> Result<()>)
    -> Result<Catalog>;
}

impl TomcatModule {
    pub(super) fn registry(&self) -> Result<&dyn Registry> {
        self.sites
            .as_deref()
            .ok_or_else(|| invalid("Site registry unavailable"))
    }
    pub(super) fn save_site(&self, change: Change) -> Result<Catalog> {
        let (mut saved, bin, live, retired) = {
            let _operation = lock(&self.operation)?;
            let _files = lock(&self.files)?;
            let status = self.status()?;
            let live = status.state == Phase::Running;
            let bin = if live {
                status
                    .bin
                    .ok_or_else(|| invalid("Missing running Tomcat"))?
            } else {
                PathBuf::from(self.get_preferences()?.selected)
            };
            let install = self.distribution(&bin)?;
            let base = self.base(&install)?;
            if !matches!(change.action, Action::Del) {
                change.site.validate(true)?;
            }
            let identity = base::Identity::capture(&base)?;
            let active = lock(&self.active)?.clone();
            let mut changes = Publication::default();
            let mut check = |rows: &[Site]| {
                let stage = tempfile::tempdir_in(&self.owner.path)?;
                self.snapshot_config(&base, stage.path())?;
                changes = prepare(
                    &base,
                    stage.path(),
                    &self.owner.path.join("site-logs"),
                    rows,
                )?;
                identity.verify()?;
                changes.apply(&base)
            };
            let retired = if matches!(change.action, Action::Del) {
                let old = self.registry()?.read()?;
                if old.revision != change.revision {
                    return Err(invalid("Sites changed. Reload before saving."));
                }
                old.items
                    .into_iter()
                    .find(|site| site.id == change.site.id && site.auto_ssl)
            } else {
                None
            };
            let saved = self.registry()?.save(change, &mut check).map_err(|error| {
                if let Err(rollback) = changes.rollback(&base) {
                    return Error::new(
                        "tomcatRollback",
                        format!("{}; {}", error.message, rollback.message),
                    );
                }
                error
            })?;
            let retired = if let (Some(launch), Some(source)) = (active, self.sites.clone()) {
                if let Some(site) = retired {
                    lock(&launch.retired)?.push(RetiredLeaf { source, site });
                }
                None
            } else {
                retired
            };
            (saved, bin, live.then_some(status.generation), retired)
        };
        // The Hosts preview owns confirmation. Only its successful sync
        // may continue with this exact running generation.
        saved.restart = live.map(|generation| Restart { bin, generation });
        if saved.warning.is_none()
            && let Some(site) = retired
            && let Err(error) = self.registry()?.release(&saved.revision, &site)
        {
            saved.warning = Some(error.message);
        }
        Ok(saved)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

pub(crate) fn operations(module: &TomcatModule) -> Vec<ModuleOperation<'_>> {
    vec![
        ModuleOperation::new("appBaseContexts", candidates::list),
        ModuleOperation::new("sites", move |_: Empty| module.registry()?.read()),
        ModuleOperation::new("saveSite", move |args: Change| module.save_site(args)),
    ]
}
