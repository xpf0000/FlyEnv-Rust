//! Apply changed plans independently. Restart the remaining active owners once
//! all plans have been accepted, so a rejected edit leaves those owners serving.
use crate::registry::ModuleRegistry;
use flyenv_hosts::SiteApply;
use flyenv_module_api::{module::ServiceProvider, service::ServiceStatus};
use flyenv_shared::Result;

struct Unchanged {
    id: &'static str,
    label: &'static str,
    restart: Box<dyn FnOnce() -> Result<()>>,
}

pub(super) struct SiteRestarts<'a> {
    modules: &'a ModuleRegistry,
    action: &'a mut SiteApply,
    unchanged: Vec<Unchanged>,
    rejected: bool,
}

impl<'a> SiteRestarts<'a> {
    pub(super) fn new(
        modules: &'a ModuleRegistry,
        action: &'a mut SiteApply,
        rejected: bool,
    ) -> Self {
        Self {
            modules,
            action,
            unchanged: Vec::new(),
            rejected,
        }
    }

    pub(super) fn apply(
        &mut self,
        id: &'static str,
        label: &'static str,
        server: &dyn ServiceProvider,
        apply: impl FnOnce(ServiceStatus, &mut dyn FnMut(ServiceStatus)) -> Result<(Vec<String>, bool)>,
        restart: impl FnOnce(ServiceStatus) -> Result<()> + 'static,
    ) -> Result<(Vec<String>, bool)> {
        self.modules
            .with_service_control(id, || {
                self.modules.with_restart(|| {
                    let state = server.status()?;
                    let requested = self.action.restart_if_unchanged(id, &state);
                    let mut unchanged = None;
                    let result = apply(state, &mut |owner| unchanged = Some(owner))?;
                    if requested && let Some(owner) = unchanged {
                        self.unchanged.push(Unchanged {
                            id,
                            label,
                            restart: Box::new(move || restart(owner)),
                        });
                    }
                    Ok(result)
                })
            })
            .inspect_err(|_| self.rejected = true)
    }

    pub(super) fn finish(self, warnings: &mut Vec<String>) {
        // A log-retirement warning does not veto an accepted change.
        if self.rejected {
            return;
        }
        for owner in self.unchanged {
            let result = self
                .modules
                .with_service_control(owner.id, || self.modules.with_restart(owner.restart));
            // The existing plan is current. A concurrent manual action takes
            // precedence without leaving a stale retry on the Site page.
            if let Err(error) = result
                && !matches!(error.code, "busy" | "superseded")
            {
                warnings.push(format!("{}: {}", owner.label, error.message));
            }
        }
    }
}
