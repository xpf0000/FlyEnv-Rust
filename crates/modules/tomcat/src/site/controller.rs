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
    #[serde(default, rename = "otherNames")]
    pub other_names: Vec<String>,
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Position {
    pub id: u64,
    pub revision: String,
    pub is_top: bool,
    pub index: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    id: u64,
    revision: String,
}

pub trait Registry: Send + Sync {
    fn position(&self, args: Position) -> Result<Catalog>;
    fn release(&self, revision: &str, site: &Site) -> Result<()>;
    fn read(&self) -> Result<Catalog>;
    fn save(&self, change: Change, check: &mut dyn FnMut(&[Site]) -> Result<()>)
    -> Result<Catalog>;
}

impl TomcatModule {
    pub(crate) fn registry(&self) -> Result<&dyn Registry> {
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
        ModuleOperation::new("siteQr", move |args: qr::Request| qr::render(module, args)),
        ModuleOperation::new("positionSite", move |args: Position| {
            module.registry()?.position(args)
        }),
        ModuleOperation::new("revealSite", move |args: Target| {
            let catalog = module.registry()?.read()?;
            let site = catalog
                .items
                .iter()
                .find(|s| s.id == args.id && catalog.revision == args.revision)
                .ok_or_else(|| invalid("Tomcat site changed"))?;
            if !site.root.is_absolute() || !site.root.is_dir() {
                return Err(invalid("Expected a Tomcat application directory"));
            }
            let output = flyenv_platform::command::command_output(
                std::process::Command::new("/usr/bin/open")
                    .arg("-R")
                    .arg(&site.root),
                std::time::Duration::from_secs(10),
            )?;
            if !output.status.success() {
                return Err(invalid("Finder could not reveal the application directory"));
            }
            Ok(true)
        }),
        ModuleOperation::new("sites", move |_: Empty| module.registry()?.read()),
        ModuleOperation::new("saveSite", move |args: Change| module.save_site(args)),
    ]
}
