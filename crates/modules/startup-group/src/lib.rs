//! Persist the ordered startup-group definitions. Service providers own all child processes.
use flyenv_core::files;
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "startup-group",
    capabilities: &[],
};

#[derive(Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Member {
    ServiceVersion {
        id: String,
        module: String,
        version_bin: String,
        version_path: String,
    },
    LanguageProject {
        id: String,
        module: String,
        project_id: String,
        project_path: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Draft {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    continue_on_failure: Option<bool>,
    items: Vec<Member>,
}
fn new_id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| Error::new("random", e))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}
impl Draft {
    fn validate(&mut self) -> Result<()> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() {
            return Err(Error::new("argument", "A group name is required"));
        }
        self.description = self
            .description
            .take()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        let mut services = BTreeSet::new();
        for item in &mut self.items {
            let (id, module, kind, identity) = match item {
                Member::ServiceVersion {
                    id,
                    module,
                    version_bin,
                    version_path,
                } => {
                    if version_bin.is_empty()
                        || (module != "php-fpm" && !services.insert(module.clone()))
                    {
                        return Err(Error::new("argument", "Choose one version per service"));
                    }
                    (id, module, "service", version_path)
                }
                Member::LanguageProject {
                    id,
                    module,
                    project_id,
                    project_path,
                } => {
                    if project_path.is_empty() {
                        return Err(Error::new("argument", "Missing project path"));
                    }
                    (id, module, "project", project_id)
                }
            };
            if id.is_empty() {
                *id = new_id()?;
            }
            if module.is_empty()
                || identity.is_empty()
                || !ids.insert(id.clone())
                || !keys.insert((module.clone(), kind, identity.clone()))
            {
                return Err(Error::new("argument", "Invalid or duplicate group member"));
            }
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Group {
    id: String,
    created_at: u64,
    updated_at: u64,
    #[serde(flatten)]
    draft: Draft,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    groups: Vec<Group>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_startup_group_id: Option<String>,
}
/// Validate the converted browser data with the real storage schema before
/// marking it complete. This never invokes a service or resolves a member.
pub fn validate_desktop_groups(value: &serde_json::Value) -> Result<()> {
    serde_json::from_value::<Config>(value.clone())
        .map(|_| ())
        .map_err(|e| Error::new("groups", e))
}

impl Config {
    fn normalize_default(&mut self) {
        if let Some(id) = &self.default_startup_group_id
            && !self
                .groups
                .iter()
                .any(|g| &g.id == id && !g.draft.items.is_empty())
        {
            self.default_startup_group_id = None;
        }
    }
}
#[derive(Serialize)]
struct Snapshot {
    revision: String,
    #[serde(flatten)]
    config: Config,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    revision: String,
    id: Option<String>,
    draft: Draft,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    revision: String,
    id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefaultTarget {
    revision: String,
    id: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    revision: String,
    ids: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

pub struct StartupGroups {
    owner: ManagedDirectory,
    access: Mutex<()>,
    active_license: Box<dyn Fn() -> Result<bool> + Send + Sync>,
}
impl StartupGroups {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            access: Mutex::new(()),
            active_license: Box::new(|| Ok(false)),
        })
    }
    pub fn with_entitlement(
        mut self,
        active: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) -> Self {
        self.active_license = Box::new(active);
        self
    }

    fn path(&self) -> Result<PathBuf> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let path = root.join("flyenv-startup-groups.json");
        if !path.is_symlink() && !path.try_exists()? {
            files::DeferredDefaults::check(&path)?;
            let mut out = tempfile::NamedTempFile::new_in(root)?;
            out.write_all(br#"{"groups":[]}"#)?;
            out.as_file().sync_all()?;
            out.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        files::checked_private_file(&path, root)
    }
    fn read(&self, path: &Path) -> Result<Snapshot> {
        let doc = files::read_config(path, &self.owner.path)?;
        let mut config: Config =
            serde_json::from_str(&doc.text).map_err(|e| Error::new("groups", e))?;
        config.normalize_default();
        Ok(Snapshot {
            revision: doc.revision,
            config,
        })
    }
    fn edit(
        &self,
        revision: &str,
        mutate: impl FnOnce(&mut Config) -> Result<bool>,
    ) -> Result<Snapshot> {
        let _guard = lock(&self.access)?;
        let path = self.path()?;
        let mut snapshot = self.read(&path)?;
        if revision != snapshot.revision {
            return Err(Error::new(
                "conflict",
                "Startup groups changed; reload before saving",
            ));
        }
        if mutate(&mut snapshot.config)? {
            snapshot.config.normalize_default();
            let text = serde_json::to_string_pretty(&snapshot.config)
                .map_err(|e| Error::new("groups", e))?;
            snapshot.revision =
                files::save_config(&path, &self.owner.path, &text, revision)?.revision;
        }
        Ok(snapshot)
    }
    fn save(&self, mut args: Save) -> Result<Snapshot> {
        self.edit(&args.revision, |config| {
            args.draft.validate()?;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| Error::new("clock", e))?
                .as_millis() as u64;
            if let Some(id) = args.id {
                let group = config
                    .groups
                    .iter_mut()
                    .find(|g| g.id == id)
                    .ok_or_else(|| Error::new("missing", "Startup group not found"))?;
                group.draft = args.draft;
                group.updated_at = now;
            } else {
                if !config.groups.is_empty() && !(self.active_license)()? {
                    return Err(Error::new(
                        "license",
                        "An active license is required to create a second startup group",
                    ));
                }
                config.groups.push(Group {
                    id: new_id()?,
                    created_at: now,
                    updated_at: now,
                    draft: args.draft,
                });
            }
            Ok(true)
        })
    }
}
impl SoftwareModule for StartupGroups {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("groups", |_: Empty| {
                let _guard = lock(&self.access)?;
                self.read(&self.path()?)
            }),
            ModuleOperation::new("saveGroup", |args| self.save(args)),
            ModuleOperation::new("removeGroup", |args: Target| {
                self.edit(&args.revision, |config| {
                    let index = config
                        .groups
                        .iter()
                        .position(|g| g.id == args.id)
                        .ok_or_else(|| Error::new("missing", "Startup group not found"))?;
                    config.groups.remove(index);
                    Ok(true)
                })
            }),
            ModuleOperation::new("setDefault", |args: DefaultTarget| {
                self.edit(&args.revision, |config| {
                    if let Some(id) = &args.id
                        && !config
                            .groups
                            .iter()
                            .any(|g| &g.id == id && !g.draft.items.is_empty())
                    {
                        return Err(Error::new("argument", "Choose a nonempty startup group"));
                    }
                    let changed = args.id != config.default_startup_group_id;
                    config.default_startup_group_id = args.id;
                    Ok(changed)
                })
            }),
            ModuleOperation::new("reorder", |args: Order| {
                self.edit(&args.revision, |config| {
                    if config.groups.iter().map(|g| &g.id).eq(args.ids.iter()) {
                        return Ok(false);
                    }
                    let mut groups: BTreeMap<_, _> =
                        config.groups.drain(..).map(|g| (g.id.clone(), g)).collect();
                    for id in args.ids {
                        config.groups.push(groups.remove(&id).ok_or_else(|| {
                            Error::new("argument", "Invalid startup group order")
                        })?);
                    }
                    if !groups.is_empty() {
                        return Err(Error::new("argument", "Incomplete startup group order"));
                    }
                    Ok(true)
                })
            }),
        ]
    }
}
