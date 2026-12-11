use crate::{SiteDraft, SiteList, Sites};
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Result, lock};
use serde::Deserialize;
use std::sync::{Arc, Mutex};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "hosts",
    capabilities: &[],
};

type Apply = Arc<dyn Fn() -> Result<(Vec<String>, bool)> + Send + Sync>;

pub struct HostModule {
    sites: Arc<Sites>,
    apply: Apply,
    mutation: Mutex<()>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    revision: String,
    id: Option<String>,
    site: SiteDraft,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    revision: String,
    id: String,
}

impl HostModule {
    pub fn new(sites: Arc<Sites>, apply: Apply) -> Self {
        Self {
            sites,
            apply,
            mutation: Mutex::default(),
        }
    }

    fn apply(&self, mut result: SiteList) -> SiteList {
        let feedback = match (self.apply)() {
            Ok((warnings, staged)) => {
                result.staged = staged;
                warnings.join("\n")
            }
            Err(error) => error.message,
        };
        result.apply_error = (!feedback.is_empty()).then_some(feedback);
        result
    }
}

impl SoftwareModule for HostModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("systemHostsPreview", |_: Empty| {
                crate::system_hosts::preview(&self.sites)
            }),
            ModuleOperation::new("sites", |_: Empty| self.sites.list_with_cleanup_status()),
            ModuleOperation::new("saveSite", |args: Save| {
                let _edit = lock(&self.mutation)?;
                let saved = self
                    .sites
                    .save(&args.revision, args.id.as_deref(), args.site)?;
                Ok(self.apply(saved))
            }),
            ModuleOperation::new("removeSite", |args: Remove| {
                let _edit = lock(&self.mutation)?;
                let saved = self.sites.remove(&args.revision, &args.id)?;
                Ok(self.apply(saved))
            }),
            ModuleOperation::new("applySites", |_: Empty| {
                let _edit = lock(&self.mutation)?;
                Ok(self.apply(self.sites.list()?))
            }),
        ]
    }
}
