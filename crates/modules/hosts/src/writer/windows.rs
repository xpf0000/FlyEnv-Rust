//! Windows uses ordinary file access first. Only the host-owned, fixed file
//! and a still-current snapshot can enter the Windows authorization flow.
use super::{Action, Applied, Confirmation, Prepare, Sites, Status, conflict, unavailable};
use crate::system_hosts::{
    self, LIMIT, entries_for_families, managed_block, matches_block, reconcile,
};
use flyenv_shared::{Error, Result, lock};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

mod file;
use file::Access;
pub type Authorize = Arc<dyn Fn(&str, Option<&str>, bool) -> Result<String> + Send + Sync>;

#[derive(Clone, PartialEq, Eq)]
struct Snapshot {
    id: String,
    content: String,
}
struct Plan {
    id: String,
    expires: Instant,
    action: Action,
    source: Snapshot,
    entries: Option<String>,
    next: String,
}
#[derive(Default)]
struct State {
    // Retain the exact document shown to the user. A write must independently
    // verify this identity and digest on its own handle before changing bytes.
    shown: Option<Snapshot>,
    pending: Option<Plan>,
    receipt: Option<String>,
    closing: bool,
}

pub(crate) struct Writer {
    access: Access,
    target: PathBuf,
    state: Mutex<State>,
}

fn digest(content: &str) -> String {
    format!("{:x}", Sha256::digest(content.as_bytes()))
}
fn invalid() -> Error {
    Error::new("hostsInput", "Invalid Windows hosts content or identity")
}
fn closed() -> Error {
    Error::new("closing", "Hosts writer is closing")
}
fn identifier() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| invalid())?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

impl Writer {
    #[cfg(windows)]
    pub fn new() -> Self {
        use flyenv_platform::windows_helper as platform;
        Self {
            access: Access {
                open: Box::new(platform::open_hosts),
                authorize: None,
                flush: Box::new(platform::flush_dns),
            },
            target: platform::hosts_path().unwrap_or_default(),
            state: Mutex::default(),
        }
    }
    #[cfg(windows)]
    pub fn authorize(&mut self, authorize: Authorize) {
        self.access.authorize = Some(authorize)
    }
    pub fn status(&self, _: &Sites) -> Result<Status> {
        if lock(&self.state)?.closing {
            return Err(closed());
        }
        let available = self.access.authorize.is_some() && self.target.is_absolute();
        Ok(Status {
            available,
            reason: (!available).then(|| unavailable().message),
            path: self.target.to_str().map(str::to_owned),
        })
    }
    pub fn preview(&self, sites: &Sites) -> Result<system_hosts::Preview> {
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        state.shown = None;
        let source = self.access.snapshot(false)?;
        let result = system_hosts::preview_from(sites, &self.target, source.content.clone());
        state.shown = Some(source);
        Ok(result)
    }
    pub fn prepare(&self, sites: &Sites, args: Prepare) -> Result<Confirmation> {
        if !self.status(sites)?.available {
            return Err(unavailable());
        }
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        let source = match (args.action, &state.shown) {
            (Action::Replace, Some(shown)) => self.access.shown(shown)?,
            _ => self.access.snapshot(false)?,
        };
        if digest(&source.content) != args.digest {
            return Err(conflict());
        }
        let mut entries = None;
        let next = match (args.action, args.content) {
            (Action::Sync, None) => {
                let rows = sites.hosts_entries()?;
                let result = reconcile(&source.content, &rows)?;
                entries = Some(rows);
                result
            }
            (Action::Clear, None) => reconcile(&source.content, "")?,
            (Action::Replace, Some(text)) if text.len() <= LIMIT && !text.contains('\0') => text,
            _ => return Err(invalid()),
        };
        let id = identifier()?;
        let result = Confirmation {
            id: id.clone(),
            action: args.action,
            path: self.target.display().to_string(),
            digest: args.digest,
            changed: source.content != next,
        };
        state.pending = Some(Plan {
            id,
            expires: Instant::now() + Duration::from_secs(90),
            action: args.action,
            source,
            entries,
            next,
        });
        Ok(result)
    }
    pub fn cancel(&self, id: &str) -> Result<bool> {
        let mut state = lock(&self.state)?;
        if state.pending.as_ref().is_some_and(|p| p.id == id) {
            state.pending = None;
            return Ok(true);
        }
        Ok(false)
    }
    pub fn commit(&self, sites: &Sites, id: &str) -> Result<Applied> {
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        if state.pending.as_ref().is_none_or(|p| p.id != id) {
            return Err(conflict());
        }
        let plan = state.pending.take().ok_or_else(conflict)?;
        if Instant::now() >= plan.expires {
            return Err(Error::new(
                "hostsExpired",
                "Review the current hosts preview before applying changes",
            ));
        }
        if let Some(expected) = &plan.entries
            && *expected != sites.hosts_entries()?
        {
            return Err(conflict());
        }
        let result = (|| {
            if plan.action == Action::Replace {
                // No extra read authorization between preview and save.
                // Both the ordinary handle and the protected operation check
                // the source on the handle used to write, including no-ops.
                return self.access.replace(&plan.source, &plan.next, false);
            }
            if self.access.snapshot(false)? != plan.source {
                return Err(conflict());
            }
            self.access.change(&plan.source, &plan.next, false)
        })();
        if let Err(error) = result {
            if error.code == "windowsHostsChoice" {
                // No write was dispatched. Preserve the original expiry and
                // recheck every precondition after the user selects a method.
                state.pending = Some(plan);
            }
            return Err(error);
        }
        let changed = result?;
        match plan.action {
            Action::Sync => state.receipt = receipt(plan.entries.as_deref().unwrap_or_default()),
            Action::Clear => state.receipt = None,
            Action::Replace => {}
        }
        let warning = if changed && plan.action != Action::Replace {
            (self.access.flush)().err().map(|e| e.message)
        } else {
            None
        };
        let saved = (plan.action == Action::Replace).then(|| {
            state.shown = Some(Snapshot {
                id: plan.source.id,
                content: plan.next.clone(),
            });
            system_hosts::preview_from(sites, &self.target, plan.next)
        });
        Ok(Applied {
            changed,
            warning,
            saved,
        })
    }

    #[cfg(test)]
    fn sync(&self, sites: &Sites) -> Result<bool> {
        let (write, ipv6) = crate::split_dns::hosts_preferences(sites.application_root())?;
        self.sync_with(sites, write, ipv6)
    }

    pub(crate) fn sync_with(&self, sites: &Sites, write: bool, ipv6: bool) -> Result<bool> {
        if !self.status(sites)?.available {
            return Ok(false);
        }
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        let rows = sites.registration_rows()?;
        let preview = || {
            if let Err(error) = sites.save_mappings(&rows, ipv6) {
                eprintln!("Could not update app.hosts.txt ({})", error.code);
            }
        };
        let lines = if write {
            preview();
            entries_for_families(&rows, ipv6)?
        } else {
            String::new()
        };
        let changed = self.publish(&mut state, &lines, false)?;
        if !write {
            preview();
        }
        Ok(changed)
    }

    fn publish(&self, state: &mut State, lines: &str, closing: bool) -> Result<bool> {
        if state.receipt.is_none() && lines.is_empty() {
            return Ok(false);
        }
        let source = self.access.snapshot(closing)?;
        let next = reconcile(&source.content, lines)?;
        let wanted = receipt(lines);
        if (source.content.contains("#X-HOSTS-BEGIN#") || source.content.contains("#X-HOSTS-END#"))
            && !state
                .receipt
                .iter()
                .chain(wanted.iter())
                .any(|id| matches_block(&source.content, id))
        {
            return Err(conflict());
        }
        let changed = self.access.change(&source, &next, closing)?;
        state.receipt = wanted;
        if changed && let Err(error) = (self.access.flush)() {
            eprintln!("Could not launch DNS refresh ({})", error.code);
        }
        Ok(changed)
    }
    pub fn shutdown(&self) -> Result<()> {
        let mut state = lock(&self.state)?;
        if state.closing {
            return Ok(());
        }
        state.closing = true;
        state.shown = None;
        state.pending = None;
        self.publish(&mut state, "", true).map(drop)
    }
}
fn receipt(lines: &str) -> Option<String> {
    (!lines.is_empty()).then(|| digest(&managed_block(lines)))
}
#[cfg(test)]
mod tests;
