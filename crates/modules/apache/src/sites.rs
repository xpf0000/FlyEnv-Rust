//! The Site owner supplies registered vhosts. Apache owns listener adoption, private
//! logs, validation and application to its current generation.
use super::*;
use flyenv_core::files;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_shared::Error;
use sha2::{Digest, Sha256};

#[derive(Default)]
pub struct SiteConfiguration {
    pub content: String,
    pub listeners: BTreeMap<u16, bool>,
    pub ids: Vec<String>,
    pub certificates: Vec<(String, PathBuf, PathBuf)>,
    pub fastcgi: bool,
    pub proxy_http: bool,
    pub proxy_tls: bool,
    pub warnings: Vec<String>,
}
pub type SiteSource = Arc<dyn Fn(&Path) -> Result<SiteConfiguration> + Send + Sync>;

pub(super) struct Plan {
    pub sites: SiteConfiguration,
    pub signature: String,
    pub credentials: Vec<(String, Vec<u8>, Vec<u8>)>,
}
impl ApacheModule {
    pub fn with_sites(mut self, source: SiteSource) -> Self {
        self.sites = Some(source);
        self
    }
    pub(super) fn registered_sites(&self) -> Result<Plan> {
        let logs = self.owner.create_subdirectory(Path::new("common/logs"))?;
        let plan = match &self.sites {
            Some(source) => source(&logs)?,
            None => SiteConfiguration::default(),
        };
        for id in &plan.ids {
            for suffix in ["access_log", "error_log"] {
                let log = logs.join(format!("{id}-{suffix}"));
                if log.try_exists()? || log.is_symlink() {
                    files::checked_private_file(&log, &logs)?;
                }
            }
        }
        let mut credentials = Vec::new();
        let mut digest = Sha256::new();
        digest.update(plan.content.as_bytes());
        for (id, cert, key) in &plan.certificates {
            let files::SiteCredentials { chain, key } =
                files::SiteCredentials::read(&self.owner.path, cert, key, "Apache")?;
            digest.update(Sha256::digest(&chain));
            credentials.push((id.clone(), chain, key));
        }
        Ok(Plan {
            sites: plan,
            credentials,
            signature: format!("{:x}", digest.finalize()),
        })
    }
    pub fn remove_retired_site_logs(&self, ids: &std::collections::BTreeSet<String>) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        // Serialize against generation preparation, attach, stop and rollback.
        let _operation = lock(&self.operation)?;
        let _ = self.status()?;
        if lock(&self.runtime)?
            .as_ref()
            .is_some_and(|runtime| runtime.site_ids.iter().any(|id| ids.contains(id)))
        {
            return Err(Error::new(
                "inUse",
                "Apache still owns a removed site's logs; retry after applying its configuration",
            ));
        }
        let mut names = Vec::new();
        for id in ids {
            if id.is_empty()
                || id.len() > 64
                || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err(Error::new("sites", "Invalid Apache log owner ID"));
            }
            for suffix in ["access_log", "error_log"] {
                names.push(format!("{id}-{suffix}"));
            }
        }
        files::remove_private_files(&self.owner.path, Path::new("common/logs"), &names)
    }

    pub fn apply_sites(
        &self,
        state: ServiceStatus,
        unchanged: impl FnOnce(ServiceStatus),
    ) -> Result<(Vec<String>, bool)> {
        let plan = self.registered_sites()?;
        if state.state == Phase::Running {
            if lock(&self.runtime)?
                .as_ref()
                .is_some_and(|r| r.site_signature == plan.signature)
            {
                unchanged(state);
            } else {
                self.restart_site_owner(state)?;
            }
            Ok((plan.sites.warnings, false))
        } else {
            Ok((plan.sites.warnings, !plan.sites.listeners.is_empty()))
        }
    }

    pub fn restart_site_owner(&self, state: ServiceStatus) -> Result<()> {
        let bin = state
            .bin
            .ok_or_else(|| Error::new("service", "Missing Apache owner identity"))?;
        self.control_bound(
            ServiceAction::RestartSaved {
                generation: state.generation,
            },
            Some(&bin),
            true,
        )?;
        Ok(())
    }
}
