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
    #[serde(default, rename = "hasSites")]
    pub has_sites: bool,
    pub warning: Option<String>,
    #[serde(
        default,
        rename = "certificateError",
        skip_serializing_if = "Option::is_none"
    )]
    pub certificate_error: Option<String>,
    #[serde(
        default,
        rename = "certificateNeedsHelper",
        skip_serializing_if = "Option::is_none"
    )]
    pub certificate_needs_helper: Option<bool>,
    #[serde(
        default,
        rename = "certificateRequest",
        skip_serializing_if = "Option::is_none"
    )]
    pub certificate_request: Option<String>,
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
    #[serde(default, rename = "trustCertificate")]
    pub trust_certificate: bool,
    #[serde(default, rename = "trustRepairs")]
    pub trust_repairs: bool,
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
    fn deploy(
        &self,
        check: &mut dyn FnMut(&[Site], bool) -> Result<()>,
    ) -> Result<Option<(String, u64)>>;
    fn trust_issued(&self, revision: &str, id: u64) -> Result<Option<String>>;
    fn save(
        &self,
        change: Change,
        check: &mut dyn FnMut(&[Site]) -> Result<()>,
    ) -> Result<(Catalog, bool, Option<u64>)>;
}

/// The first newly repaired registration identifies the shared CA. A second
/// start, a rollback to an earlier plan or a stale status cannot rearm it.
pub(crate) struct Repair {
    revision: String,
    id: u64,
    generation: Option<u64>,
}
impl Repair {
    pub(crate) fn new(revision: String, id: u64) -> Self {
        Self {
            revision,
            id,
            generation: None,
        }
    }
    pub(crate) fn bind_once(&mut self, generation: u64) {
        self.generation.get_or_insert(generation);
    }
    fn take(slot: &mut Option<Self>, generation: u64) -> Option<Self> {
        slot.take_if(|intent| intent.generation == Some(generation))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Deployment {
    generation: u64,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Confirmation {
    #[serde(skip_serializing_if = "Option::is_none")]
    certificate_request: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    certificate_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    certificate_needs_helper: Option<bool>,
}
impl Confirmation {
    fn outcome(result: Result<Option<String>>) -> Self {
        let mut value = Self::default();
        match result {
            Ok(ticket) => value.certificate_request = ticket,
            Err(error) => {
                #[cfg(target_os = "linux")]
                if error.code == "helperUnavailable" {
                    value.certificate_needs_helper = Some(true);
                }
                value.certificate_error = Some(error.message);
            }
        }
        value
    }
}
impl Change {
    /// The host registry checks the license and the historical #700 port
    /// predicate before validating the edited roots and issuing certificates.
    pub fn validate_edited_site(&self, others: &[&str]) -> Result<()> {
        self.site.validate(Some(others))
    }

    fn trust_target(&self) -> Option<u64> {
        (self.trust_certificate
            && self.site.use_ssl
            && self.site.auto_ssl
            && !matches!(self.action, Action::Del))
        .then_some(self.site.id)
    }
}

impl Catalog {
    fn confirm_trust(
        &mut self,
        issued: bool,
        target: Option<u64>,
        trust: impl FnOnce(&str, u64) -> Result<Option<String>>,
    ) {
        if !issued {
            return;
        }
        let Some(id) = target else { return };
        let result = Confirmation::outcome(trust(&self.revision, id));
        self.certificate_request = result.certificate_request;
        self.certificate_needs_helper = result.certificate_needs_helper;
        self.certificate_error = result.certificate_error;
    }
}

impl TomcatModule {
    pub(crate) fn registry(&self) -> Result<&dyn Registry> {
        self.sites
            .as_deref()
            .ok_or_else(|| invalid("Site registry unavailable"))
    }
    fn trust_deployment(&self, args: Deployment) -> Result<Confirmation> {
        let repaired = {
            let _operation = lock(&self.operation)?;
            let status = self.status()?;
            if status.state != Phase::Running || status.generation != args.generation {
                return Ok(Confirmation::default());
            }
            let Some(launch) = lock(&self.active)?.clone() else {
                return Ok(Confirmation::default());
            };
            let mut pending = lock(&launch.repair)?;
            Repair::take(&mut pending, args.generation)
        };
        let Some(repair) = repaired else {
            return Ok(Confirmation::default());
        };
        Ok(Confirmation::outcome(
            self.registry()?.trust_issued(&repair.revision, repair.id),
        ))
    }

    pub(super) fn save_site(&self, change: Change) -> Result<Catalog> {
        let trust = change.trust_target();
        let trust_repairs = change.trust_repairs;
        let ((mut saved, issued, repaired), bin, live, retired) = {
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
        // The deployment has committed. Release both Tomcat locks before any
        // OS prompt, then revalidate this row under the site registry lock.
        let target = if issued && trust.is_some() {
            trust
        } else if trust_repairs {
            repaired
        } else {
            None
        };
        saved.confirm_trust(issued || repaired.is_some(), target, |revision, id| {
            self.registry()?.trust_issued(revision, id)
        });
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
        ModuleOperation::new("trustDeployment", move |args: Deployment| {
            module.trust_deployment(args)
        }),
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
            #[cfg(target_os = "linux")]
            let command = std::process::Command::new("/usr/bin/xdg-open");
            #[cfg(windows)]
            {
                use std::process::Stdio;
                let system = flyenv_platform::windows_helper::system_directory()?;
                let directory = system
                    .parent()
                    .ok_or_else(|| invalid("Missing Explorer directory"))?;
                let mut process = std::process::Command::new(directory.join("explorer.exe"))
                    .current_dir(directory)
                    .arg(flyenv_platform::discovery::windows::external_path(
                        &site.root.to_string_lossy(),
                    ))
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?;
                std::thread::spawn(move || {
                    let _ = process.wait();
                });
            }
            #[cfg(unix)]
            {
                #[cfg(not(target_os = "linux"))]
                let command = {
                    let mut open = std::process::Command::new("/usr/bin/open");
                    open.arg("-R");
                    open
                };
                let mut command = command;
                let output = flyenv_platform::command::command_output(
                    command.arg(&site.root),
                    std::time::Duration::from_secs(10),
                )?;
                if !output.status.success() {
                    return Err(invalid(if cfg!(target_os = "linux") {
                        "Could not open the application directory"
                    } else {
                        "Finder could not reveal the application directory"
                    }));
                }
            }
            Ok(true)
        }),
        ModuleOperation::new("sites", move |_: Empty| module.registry()?.read()),
        ModuleOperation::new("saveSite", move |args: Change| module.save_site(args)),
    ]
}

#[test]
fn system_trust_only_for_explicit_new_automatic_leaves_and_after_commit() {
    for (action, request, ssl, automatic, issued, allowed) in [
        (Action::Add, false, true, true, true, false),
        (Action::Edit, true, true, true, false, false),
        (Action::Del, true, true, true, true, false),
        (Action::Edit, true, true, false, true, false),
        (Action::Edit, true, false, true, true, false),
        (Action::Add, true, true, true, true, true),
        (Action::Edit, true, true, true, true, true),
    ] {
        let change = Change {
            revision: "old".to_string(),
            action,
            site: Site {
                id: 42,
                use_ssl: ssl,
                auto_ssl: automatic,
                ..Default::default()
            },
            trust_certificate: request,
            trust_repairs: false,
        };
        let mut saved = Catalog {
            revision: "committed".to_owned(),
            items: vec![change.site.clone()],
            other_names: vec![],
            has_sites: true,
            warning: Some("DNS failed".to_owned()),
            certificate_error: None,
            certificate_needs_helper: None,
            certificate_request: None,
            restart: None,
        };
        let mut calls = vec![];
        saved.confirm_trust(issued, change.trust_target(), |revision, id| {
            calls.push((revision.to_owned(), id));
            Err(Error::new("helper", "not trusted"))
        });
        assert_eq!(calls.len(), usize::from(allowed));
        if allowed {
            assert_eq!(calls[0], ("committed".to_owned(), 42))
        }
        assert_eq!(
            saved.certificate_error.as_deref(),
            allowed.then_some("not trusted")
        );
        assert_eq!(saved.warning.as_deref(), Some("DNS failed"));
        assert_eq!(saved.items[0].id, 42);
        assert!(saved.certificate_request.is_none());
        saved.certificate_error = None;
        saved.confirm_trust(issued, change.trust_target(), |revision, id| {
            assert_eq!((revision, id), ("committed", 42));
            Ok(Some("one-time-ticket".to_owned()))
        });
        assert_eq!(
            saved.certificate_request.as_deref(),
            allowed.then_some("one-time-ticket")
        );
    }
}

#[test]
fn repair_cannot_be_claimed_before_readiness_by_another_generation_or_twice() {
    let mut slot = Some(Repair::new("committed".to_string(), 80));
    assert!(Repair::take(&mut slot, 19).is_none());
    slot.as_mut().unwrap().bind_once(19);
    slot.as_mut().unwrap().bind_once(20);
    assert!(Repair::take(&mut slot, 20).is_none());
    let result = Repair::take(&mut slot, 19).unwrap();
    assert_eq!((result.revision.as_str(), result.id), ("committed", 80));
    assert!(Repair::take(&mut slot, 19).is_none());
}
