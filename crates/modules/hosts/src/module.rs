use crate::{CaddyEngine, SiteDraft, SiteList, Sites};
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_module_api::service::{Phase, ServiceStatus};
use flyenv_shared::{Result, lock};
use serde::Deserialize;
use std::sync::{Arc, Mutex};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "hosts",
    capabilities: &[],
};

/// A committed Site edit requests a restart even when the vhost bytes did not
/// change. Retrying an apply or writing a document only reconciles the files.
#[derive(Default)]
pub struct SiteApply {
    registration: bool,
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    trust_certificate: bool,
    running: Vec<SiteOwner>,
    retained: Vec<SiteOwner>,
}

#[derive(PartialEq, Eq)]
struct SiteOwner {
    engine: &'static str,
    bin: Option<std::path::PathBuf>,
    generation: u64,
}

impl SiteApply {
    fn registration() -> Self {
        Self {
            registration: true,
            ..Self::default()
        }
    }

    /// Called before validating the engine's plan. An exact undo may skip
    /// a redundant restart only for the same still-running instance.
    pub fn restart_if_unchanged(&mut self, engine: &'static str, state: &ServiceStatus) -> bool {
        if !self.registration || state.state != Phase::Running {
            return false;
        }
        let owner = SiteOwner {
            engine,
            bin: state.bin.clone(),
            generation: state.generation,
        };
        let restart = !self.retained.contains(&owner);
        self.running.push(owner);
        restart
    }
}

type Apply = Arc<dyn Fn(&mut SiteApply) -> Result<(Vec<String>, bool)> + Send + Sync>;

struct FailedEdit {
    before: String,
    after: String,
    running: Vec<SiteOwner>,
}

#[derive(serde::Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SiteProtocol {
    Http,
    Https,
}

#[derive(serde::Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SiteBinding {
    pub protocol: SiteProtocol,
    pub engine: CaddyEngine,
    pub id: String,
    pub name: String,
    pub port: u16,
}

type Bindings = Arc<dyn Fn() -> Result<Vec<SiteBinding>> + Send + Sync>;

type PhpVersions =
    Arc<dyn Fn() -> Option<Arc<[flyenv_module_api::service::Installation]>> + Send + Sync>;

#[cfg(unix)]
#[derive(serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SiteServices {
    pub first_site_ready: bool,
    pub tomcat_running: bool,
}

pub struct HostModule {
    php_versions: PhpVersions,
    entitled: Arc<dyn Fn() -> Result<bool> + Send + Sync>,
    bindings: Bindings,
    sites: Arc<Sites>,
    apply: Apply,
    mutation: Mutex<Option<FailedEdit>>,
    writer: crate::writer::Writer,
    #[cfg(windows)]
    trust: Arc<crate::WindowsSiteTrust>,
    #[cfg(windows)]
    backup_selection: Arc<crate::SiteBackupSelection>,
    #[cfg(any(target_os = "macos", windows))]
    legacy: Option<crate::store::legacy::Import>,
    #[cfg(target_os = "macos")]
    site_services: Arc<dyn Fn(bool) -> Result<SiteServices> + Send + Sync>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HostsView {
    #[serde(default)]
    manual: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    revision: String,
    id: Option<String>,
    site: SiteDraft,
    #[serde(default)]
    park: bool,
    #[serde(rename = "rewriteStamp")]
    rewrite_stamp: Option<String>,
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    #[serde(default, rename = "trustCertificate")]
    trust_certificate: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    revision: String,
    id: String,
}

#[cfg(target_os = "macos")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteRevision {
    revision: String,
}

impl HostModule {
    #[cfg(windows)]
    pub fn with_windows_authorization(
        mut self,
        authorize: crate::WindowsHostsAuthorization,
    ) -> Self {
        self.writer.authorize(authorize);
        self
    }

    #[cfg(windows)]
    pub fn with_windows_site_authorization(mut self, trust: Arc<crate::WindowsSiteTrust>) -> Self {
        self.trust = trust;
        self
    }

    pub fn new(sites: Arc<Sites>, apply: Apply) -> Self {
        Self::with_writer(sites, apply, crate::writer::Writer::new())
    }

    // Only cold startup reconciles the pre-existing macOS resolver state.
    // A lazily created module must never publish before its first request.
    #[cfg(target_os = "macos")]
    pub fn synchronize_at_startup(&self) {
        let _ = self.sites.dns.startup(&self.sites);
    }

    // macOS has already attempted publication on cold open. An empty profile
    // has no receipt and must not acquire a site directory lease to ask for it.
    #[cfg(target_os = "macos")]
    pub fn startup_receipt(owner: Option<&Self>) -> ModuleOperation<'_> {
        ModuleOperation::new("syncSiteHosts", move |_: Empty| {
            let Some(owner) = owner else { return Ok(true) };
            let _edit = lock(&owner.mutation)?;
            owner.sites.dns.take_startup_result()
        })
    }

    pub(super) fn with_writer(
        sites: Arc<Sites>,
        apply: Apply,
        writer: crate::writer::Writer,
    ) -> Self {
        Self {
            php_versions: Arc::new(|| None),
            entitled: Arc::new(|| Ok(false)),
            bindings: Arc::new(|| Ok(Vec::new())),
            sites,
            apply,
            mutation: Mutex::default(),
            writer,
            #[cfg(windows)]
            trust: Default::default(),
            #[cfg(windows)]
            backup_selection: Arc::default(),
            #[cfg(any(target_os = "macos", windows))]
            legacy: None,
            #[cfg(target_os = "macos")]
            site_services: Arc::new(|_| Ok(SiteServices::default())),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn with_site_services(
        mut self,
        check: impl Fn(bool) -> Result<SiteServices> + Send + Sync + 'static,
    ) -> Self {
        self.site_services = Arc::new(check);
        self
    }

    pub fn with_entitlement(
        mut self,
        entitled: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) -> Self {
        self.entitled = Arc::new(entitled);
        self
    }

    pub fn with_php_versions(
        mut self,
        read: impl Fn() -> Option<Arc<[flyenv_module_api::service::Installation]>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.php_versions = Arc::new(read);
        self
    }

    pub fn with_bindings(mut self, bindings: Bindings) -> Self {
        self.bindings = bindings;
        self
    }

    #[cfg(any(target_os = "macos", windows))]
    pub fn with_legacy_backup(
        mut self,
        read: crate::ReadLegacySiteBackup,
        #[cfg(windows)] selection: Arc<crate::SiteBackupSelection>,
    ) -> Self {
        #[cfg(windows)]
        {
            self.backup_selection = selection;
        }
        self.legacy = Some(crate::store::legacy::Import::new(read));
        self
    }

    fn active_bindings(&self) -> Result<Vec<SiteBinding>> {
        let _edit = lock(&self.mutation)?;
        let list = self.sites.list()?;
        let mut bindings = (self.bindings)()?;
        bindings.retain(|binding| {
            list.items.iter().any(|site| {
                !site.legacy_review
                    && site.id == binding.id
                    && site.draft.name == binding.name
                    && match binding.protocol {
                        SiteProtocol::Http => binding.engine.http_port(&site.draft) == binding.port,
                        SiteProtocol::Https => {
                            binding.engine.https_port(&site.draft) == binding.port
                        }
                    }
            })
        });
        Ok(bindings)
    }

    pub fn sites(&self) -> Result<SiteList> {
        let mut list = self.sites.list()?;
        list.items.retain(|site| !site.legacy_review);
        Ok(list)
    }

    pub fn save_site(
        &self,
        revision: &str,
        id: Option<&str>,
        draft: SiteDraft,
    ) -> Result<SiteList> {
        self.save_registration(revision, id, draft, false, None, SiteApply::default())
    }

    fn save_registration(
        &self,
        revision: &str,
        id: Option<&str>,
        mut draft: SiteDraft,
        park: bool,
        rewrite_stamp: Option<&str>,
        mut action: SiteApply,
    ) -> Result<SiteList> {
        let mut failed = lock(&self.mutation)?;
        if let Some(bin) = &draft.php_bin
            && let Some(versions) = (self.php_versions)()
            && let Some(selection) = versions.iter().find(|item| item.bin == *bin)
        {
            draft
                .details
                .get_or_insert_with(Default::default)
                .php_version_full = Some(selection.version.clone());
        }
        let saved = self.sites.save_from_editor(
            revision,
            id,
            draft,
            || (self.entitled)(),
            park,
            rewrite_stamp,
        )?;
        // This is an independent result of the UI save, not a Web apply error.
        // If an older Helper was replaced, the existing refresh below reconciles
        // its new PID and restores DNS using the same user settings.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let saved = {
            let mut saved = saved;
            if action.trust_certificate
                && let Some(id) = saved.automatic_leaf.as_deref()
                && let Err(err) = crate::certificates::trust::ensure(
                    &self.sites,
                    &saved.revision,
                    id,
                    crate::certificates::LeafProfile::Web,
                )
            {
                #[cfg(target_os = "linux")]
                if err.code == "helperUnavailable" {
                    saved.certificate_needs_helper = Some(true);
                }
                saved.certificate_error = Some(err.message);
            }
            saved
        };
        #[cfg(windows)]
        let saved = {
            let mut saved = saved;
            if let Err(error) =
                self.trust
                    .prepare(&self.sites, &mut saved, action.trust_certificate)
            {
                saved.certificate_error = Some(error.message);
            }
            saved
        };
        // An exact undo after a failed apply can restore the plan that is
        // still serving. Consume the receipt once, under the registration lock.
        if let Some(edit) = failed.as_mut()
            && edit.after == revision
            && edit.before == saved.revision
        {
            action.retained = std::mem::take(&mut edit.running);
        }
        let result = self.apply(saved, &mut action);
        if !action.registration || result.apply_error.is_none() {
            *failed = None;
        } else if result.revision != revision {
            // Re-saving the same rejected edit preserves the initial receipt.
            *failed = Some(FailedEdit {
                before: revision.to_owned(),
                after: result.revision.clone(),
                running: action.running,
            });
        }
        Ok(result)
    }

    fn apply(&self, mut result: SiteList, action: &mut SiteApply) -> SiteList {
        let feedback = match (self.apply)(action) {
            Ok((warnings, staged)) => {
                result.staged = staged;
                warnings.join("\n")
            }
            Err(error) => error.message,
        };
        // The UI reads the network outcome separately via siteDnsStatus.
        // A failed resolver must not prompt the user to restart web servers.
        #[cfg(not(any(target_os = "linux", windows)))]
        let _ = self.sites.dns.refresh(&self.sites);
        if !feedback.is_empty() {
            result.apply_error = Some(match result.apply_error {
                Some(message) => format!("{message}\n{feedback}"),
                None => feedback,
            });
        }
        #[cfg(any(unix, windows))]
        self.sites.release_applied_leaf(&mut result);
        result
    }
}

impl SoftwareModule for HostModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn shutdown(&self) -> Result<()> {
        let _edit = lock(&self.mutation)?;
        // The latest automatic registration can supersede an earlier manual sync.
        // Drain pending commits, retire the Helper-owned block, then let manual
        // cleanup account for any remaining block matching its own snapshot.
        #[cfg(target_os = "macos")]
        self.writer.drain()?;
        let network = self.sites.dns.shutdown(&self.sites);
        let writer = self.writer.shutdown();
        #[cfg(windows)]
        if let Err(error) = writer {
            // Exit cleanup is best effort. Never ask for a new choice or
            // hold the application open after a denied or uncertain write.
            eprintln!("Windows hosts cleanup did not finish ({})", error.code);
            return network;
        }
        network.and(writer)
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            #[cfg(any(target_os = "macos", windows))]
            ModuleOperation::new("previewLegacySites", |args| {
                #[cfg(windows)]
                let args = self.backup_selection.take(args)?;
                self.legacy
                    .as_ref()
                    .ok_or_else(legacy_unavailable)?
                    .preview(&self.sites, args)
            }),
            #[cfg(any(target_os = "macos", windows))]
            ModuleOperation::new("cancelLegacySites", |args| {
                self.legacy
                    .as_ref()
                    .ok_or_else(legacy_unavailable)?
                    .cancel(args)
            }),
            #[cfg(any(target_os = "macos", windows))]
            ModuleOperation::new("applyLegacySites", |args| {
                let _edit = lock(&self.mutation)?;
                let list = self
                    .legacy
                    .as_ref()
                    .ok_or_else(legacy_unavailable)?
                    .apply(&self.sites, args)?;
                // Registration is already committed. As for saveSite, network
                // feedback belongs to siteDnsStatus, not the Web retry action.
                #[cfg(target_os = "macos")]
                let _ = self.sites.dns.refresh(&self.sites);
                Ok(list)
            }),
            ModuleOperation::new("systemHostsPreview", |view: HostsView| {
                #[cfg(windows)]
                {
                    let _ = view.manual;
                    let _edit = lock(&self.mutation)?;
                    self.writer.preview(&self.sites)
                }
                #[cfg(not(windows))]
                {
                    #[cfg(any(target_os = "macos", target_os = "linux"))]
                    if view.manual {
                        return self.writer.preview(&self.sites);
                    }
                    crate::system_hosts::preview(&self.sites)
                }
            }),
            ModuleOperation::new("systemHostsWriterStatus", |_: Empty| {
                self.writer.status(&self.sites)
            }),
            ModuleOperation::new("prepareSystemHosts", |args| {
                #[cfg(windows)]
                let _edit = lock(&self.mutation)?;
                self.writer.prepare(&self.sites, args)
            }),
            ModuleOperation::new("commitSystemHosts", |args: crate::writer::Ticket| {
                let _edit = lock(&self.mutation)?;
                self.writer.commit(&self.sites, &args.id)
            }),
            ModuleOperation::new("cancelSystemHosts", |args: crate::writer::Ticket| {
                self.writer.cancel(&args.id)
            }),
            ModuleOperation::new("installSiteHelper", |args| {
                let _edit = lock(&self.mutation)?;
                self.sites.dns.install(&self.sites, args)
            }),
            #[cfg(any(target_os = "macos", windows))]
            ModuleOperation::new("siteQr", |args| crate::links::qr(&self.sites, args)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("openSiteTemplates", |target| {
                crate::links::open_templates(&self.sites, target)
            }),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("siteRewriteFiles", |watch| self.sites.rewrite_files(watch)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("siteRewriteTemplate", |selection| {
                self.sites.read_rewrite_template(selection)
            }),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("revealSite", |args| crate::links::reveal(&self.sites, args)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("siteServices", |args: SiteRevision| {
                (self.site_services)(self.sites.only_site_at(&args.revision)?)
            }),
            #[cfg(target_os = "macos")]
            Self::startup_receipt(Some(self)),
            #[cfg(any(target_os = "linux", windows))]
            ModuleOperation::new("syncSiteHosts", |_: Empty| {
                let _edit = lock(&self.mutation)?;
                self.sites.dns.sync_hosts(&self.sites, &self.writer)
            }),
            ModuleOperation::new("syncAfterHelper", |_: Empty| {
                let _edit = lock(&self.mutation)?;
                // Completion is independent of installation. Do not route its
                // failure back into a new request for administrator privileges.
                #[cfg(windows)]
                let result = self.sites.dns.sync_hosts(&self.sites, &self.writer);
                #[cfg(not(windows))]
                let result = self.sites.dns.after_helper(
                    &self.sites,
                    #[cfg(target_os = "macos")]
                    &self.writer,
                );
                result.map_err(|mut e| {
                    if e.code == "helperUnavailable" {
                        e.code = "siteNetwork";
                    }
                    e
                })
            }),
            ModuleOperation::new("siteDnsStatus", |_: Empty| {
                let _edit = lock(&self.mutation)?;
                self.sites.dns.status(&self.sites)
            }),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("revealSiteResolver", |args| {
                let file = {
                    let _edit = lock(&self.mutation)?;
                    self.sites.dns.resolver_file(&self.sites, args)?
                };
                crate::links::show_in_finder(file)
            }),
            ModuleOperation::new("configureSiteDns", |args| {
                let _edit = lock(&self.mutation)?;
                #[cfg(any(target_os = "linux", windows))]
                return self
                    .sites
                    .dns
                    .configure_hosts(&self.sites, args, &self.writer);
                #[cfg(not(any(target_os = "linux", windows)))]
                self.sites.dns.configure(&self.sites, args)
            }),
            #[cfg(windows)]
            ModuleOperation::new("trustSiteCertificate", |request| {
                let _edit = lock(&self.mutation)?;
                self.trust.finish(&self.sites, request)
            }),
            ModuleOperation::new("siteCertificateAuthority", |_: Empty| {
                self.sites.site_authority()
            }),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            ModuleOperation::new("revealSiteAuthority", |_: Empty| {
                let Some(authority) = self.sites.site_authority()? else {
                    return Ok(false);
                };
                #[cfg(target_os = "macos")]
                return crate::links::show_in_finder(authority.certificate);
                #[cfg(any(target_os = "linux", windows))]
                crate::reveal::show(&authority.certificate)
            }),
            ModuleOperation::new("siteCertificateTrust", |_: Empty| {
                self.sites.site_certificate_trust()
            }),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("siteCertificateStatus", |_: Empty| {
                self.sites.site_certificate_status()
            }),
            ModuleOperation::new("siteBindings", |_: Empty| self.active_bindings()),
            ModuleOperation::new("siteUrl", |expected: SiteBinding| {
                Ok(self
                    .active_bindings()?
                    .into_iter()
                    .find(|active| active == &expected)
                    .map(|active| match active.protocol {
                        SiteProtocol::Http => format!("http://{}:{}", active.name, active.port),
                        SiteProtocol::Https => format!("https://{}:{}", active.name, active.port),
                    }))
            }),
            ModuleOperation::new("sites", |_: Empty| self.sites.list_with_cleanup_status()),
            ModuleOperation::new("readSiteVhost", |args| self.sites.read_vhost(args)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("revealSiteVhost", |args| {
                crate::links::show_in_finder(self.sites.reveal_vhost(args)?)
            }),
            ModuleOperation::new("saveSiteVhost", |args: crate::store::vhost::Save| {
                let mut failed = lock(&self.mutation)?;
                let site = args.target.site.is_some();
                let mut reply = self.sites.save_vhost(args)?;
                if site {
                    match (self.apply)(&mut SiteApply::default()) {
                        Ok((warnings, staged)) => {
                            reply.staged = staged;
                            if !warnings.is_empty() {
                                reply.apply_error = Some(warnings.join("\n"));
                            } else {
                                *failed = None;
                            }
                        }
                        Err(e) => reply.apply_error = Some(e.message),
                    }
                }
                Ok(reply)
            }),
            ModuleOperation::new("siteProject", |args| self.sites.site_project(args)),
            ModuleOperation::new("siteLogKind", |_: Empty| self.sites.log_kind()),
            ModuleOperation::new("siteLog", |args| self.sites.site_log(args)),
            ModuleOperation::new("positionSite", |args| {
                let _edit = lock(&self.mutation)?;
                self.sites.position_site(args)
            }),
            ModuleOperation::new("copySiteMappings", |_: Empty| self.sites.copy_mappings()),
            ModuleOperation::new("exportSites", |_: Empty| {
                self.sites.export_sites(&*self.php_versions)
            }),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            ModuleOperation::new("revealSiteMappings", |_: Empty| {
                let file = self.sites.mappings_file()?;
                #[cfg(target_os = "macos")]
                return crate::links::show_in_finder(file);
                #[cfg(any(target_os = "linux", windows))]
                crate::reveal::show(&file)
            }),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            ModuleOperation::new("revealSystemHosts", |_: Empty| {
                #[cfg(target_os = "macos")]
                return crate::links::show_in_finder(std::path::PathBuf::from(
                    "/private/etc/hosts",
                ));
                #[cfg(target_os = "linux")]
                return crate::reveal::show(std::path::Path::new("/etc/hosts"));
                #[cfg(windows)]
                crate::reveal::show(&flyenv_platform::windows_helper::hosts_path()?)
            }),
            ModuleOperation::new("saveSite", |args: Save| {
                self.save_registration(
                    &args.revision,
                    args.id.as_deref(),
                    args.site,
                    args.park,
                    args.rewrite_stamp.as_deref(),
                    SiteApply {
                        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
                        trust_certificate: args.trust_certificate,
                        ..SiteApply::registration()
                    },
                )
            }),
            ModuleOperation::new("removeSite", |args: Remove| {
                let mut failed = lock(&self.mutation)?;
                let saved = self.sites.remove(&args.revision, &args.id)?;
                *failed = None;
                Ok(self.apply(saved, &mut SiteApply::registration()))
            }),
            ModuleOperation::new("applySites", |_: Empty| {
                let mut failed = lock(&self.mutation)?;
                let result = self.apply(self.sites.list()?, &mut SiteApply::default());
                if result.apply_error.is_none() {
                    *failed = None;
                }
                Ok(result)
            }),
        ]
    }
}

#[cfg(any(target_os = "macos", windows))]
fn legacy_unavailable() -> flyenv_shared::Error {
    flyenv_shared::Error::new(
        "unsupported_capability",
        "Original site backups are unavailable",
    )
}
