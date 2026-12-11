use super::{
    Action, Applied, Confirmation, Prepare, Sites, Status, conflict,
    transport::{Apply, Endpoint, Session},
    unavailable,
};
use crate::system_hosts::{LIMIT, reconcile, snapshot};
use flyenv_shared::{Error, Result, lock};
use sha2::{Digest, Sha256};
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const VALIDITY: Duration = Duration::from_secs(90);
struct Plan {
    id: String,
    expires: Instant,
    dev: u64,
    ino: u64,
    action: Action,
    digest: String,
    result_digest: String,
    entries: Option<String>,
    replacement: Option<String>,
    changed: bool,
    session: Session,
}
struct Cleanup {
    entries: String,
    root: std::path::PathBuf,
    session: Session,
}
#[derive(Default)]
struct State {
    pending: Option<Plan>,
    cleanup: Option<Cleanup>,
}
pub(crate) struct Writer {
    endpoint: Endpoint,
    closing: AtomicBool,
    state: Mutex<State>,
}
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn random_id() -> Result<String> {
    let mut random = [0u8; 24];
    getrandom::fill(&mut random)
        .map_err(|_| Error::new("random", "Could not create confirmation"))?;
    Ok(random.iter().map(|b| format!("{b:02x}")).collect())
}
fn deadline(expiry: Instant) -> Result<u64> {
    let left = expiry
        .checked_duration_since(Instant::now())
        .ok_or_else(expired)?
        .min(Duration::from_secs(3));
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| expired())?;
    (time + left).as_millis().try_into().map_err(|_| expired())
}
fn closed() -> Error {
    Error::new("closing", "The application is closing")
}
pub(super) fn expired() -> Error {
    Error::new(
        "hostsTicket",
        "This confirmation is no longer valid. Review the change again.",
    )
}

impl Writer {
    pub(crate) fn new() -> Self {
        Self {
            endpoint: Endpoint::system(),
            closing: Default::default(),
            state: Mutex::default(),
        }
    }
    pub(crate) fn status(&self, sites: &Sites) -> Result<Status> {
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        let ready = self.endpoint.open(sites.application_root()).is_ok();
        Ok(Status {
            available: ready,
            reason: (!ready).then(|| unavailable().message),
        })
    }
    pub(crate) fn prepare(&self, sites: &Sites, args: Prepare) -> Result<Confirmation> {
        let mut state = lock(&self.state)?;
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        let session = self.endpoint.open(sites.application_root())?;
        let source = snapshot(&self.endpoint.target)?;
        let current = source.content;
        if args.digest != digest(&current) {
            return Err(conflict());
        }
        let mut entries = None;
        let next = match (args.action, args.content.as_deref()) {
            (Action::Sync, None) => {
                let rows = sites.hosts_entries()?;
                let next = reconcile(&current, &rows)?;
                entries = Some(rows);
                next
            }
            (Action::Clear, None) => reconcile(&current, "")?,
            (Action::Replace, Some(text)) if text.len() <= LIMIT && !text.contains('\0') => {
                text.to_owned()
            }
            _ => {
                return Err(Error::new(
                    "hostsInput",
                    "Invalid content for this hosts operation",
                ));
            }
        };
        let id = random_id()?;
        let changed = current != next;
        let result = Confirmation {
            id: id.clone(),
            action: args.action,
            path: self.endpoint.target.display().to_string(),
            digest: args.digest.clone(),
            changed,
        };
        state.pending = Some(Plan {
            id,
            expires: Instant::now() + VALIDITY,
            dev: source.dev,
            ino: source.ino,
            action: args.action,
            digest: args.digest,
            result_digest: digest(&next),
            entries,
            replacement: args.content,
            changed,
            session,
        });
        Ok(result)
    }
    pub(crate) fn cancel(&self, id: &str) -> Result<bool> {
        let mut state = lock(&self.state)?;
        if state.pending.as_ref().is_some_and(|p| p.id == id) {
            state.pending = None;
            return Ok(true);
        }
        Ok(false)
    }
    pub(crate) fn commit(&self, sites: &Sites, id: &str) -> Result<Applied> {
        let mut state = lock(&self.state)?;
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        if state.pending.as_ref().is_none_or(|p| p.id != id) {
            return Err(expired());
        }
        // Consume before any potentially observable dispatch, including on I/O failure.
        let mut plan = state.pending.take().ok_or_else(expired)?;
        if Instant::now() >= plan.expires {
            return Err(expired());
        }
        if plan.action == Action::Sync && plan.entries.as_deref() != Some(&sites.hosts_entries()?) {
            return Err(conflict());
        }
        let current = snapshot(&self.endpoint.target)?;
        if current.dev != plan.dev
            || current.ino != plan.ino
            || digest(&current.content) != plan.digest
        {
            return Err(conflict());
        }
        if Instant::now() >= plan.expires {
            return Err(expired());
        }
        let outcome = plan.session.apply(&Apply {
            operation: plan.action,
            request_id: &plan.id,
            expires_at: deadline(plan.expires)?,
            device: plan.dev,
            inode: plan.ino,
            digest: &plan.digest,
            result_digest: &plan.result_digest,
            entries: plan.entries.as_deref(),
            content: plan.replacement.as_deref(),
        });
        if outcome.as_ref().is_err_and(|e| e.code == "hostsUnknown") {
            state.cleanup = None;
        }
        let changed = outcome?;
        if changed != plan.changed {
            state.cleanup = None;
            return Err(Error::new(
                "hostsUnknown",
                "The helper reported an unexpected result. Refresh the hosts file.",
            ));
        }
        let result = receipt(changed, &self.endpoint, sites.application_root());
        match plan.action {
            Action::Sync => {
                state.cleanup = plan
                    .entries
                    .filter(|e| !e.is_empty())
                    .map(|entries| Cleanup {
                        entries,
                        session: plan.session,
                        root: sites.application_root().into(),
                    })
            }
            Action::Clear => state.cleanup = None,
            Action::Replace => {
                if let Some(cleanup) = &state.cleanup {
                    let text = plan.replacement.as_deref().unwrap_or_default();
                    if !matches!(reconcile(text,&cleanup.entries),Ok(value) if value == text) {
                        state.cleanup = None;
                    }
                }
            }
        }
        Ok(result)
    }
    pub(crate) fn shutdown(&self) -> Result<()> {
        self.closing.store(true, Ordering::Release);
        let mut state = lock(&self.state)?;

        state.pending = None;
        let Some(mut cleanup) = state.cleanup.take() else {
            return Ok(());
        };
        let source = snapshot(&self.endpoint.target)?;
        let current = source.content;
        let cleared = reconcile(&current, "")?;
        if cleared == current {
            return Ok(());
        }
        if reconcile(&current, &cleanup.entries)? != current {
            return Err(conflict());
        }
        let changed = cleanup.session.apply(&Apply {
            operation: Action::Clear,
            request_id: &random_id()?,
            expires_at: deadline(Instant::now() + VALIDITY)?,
            device: source.dev,
            inode: source.ino,
            digest: &digest(&current),
            result_digest: &digest(&cleared),
            entries: None,
            content: None,
        })?;
        if let Some(warning) = receipt(changed, &self.endpoint, &cleanup.root).warning {
            return Err(Error::new("dnsRefresh", warning));
        }
        Ok(())
    }
}
fn receipt(changed: bool, _endpoint: &Endpoint, _root: &std::path::Path) -> Applied {
    #[cfg(target_os = "macos")]
    let warning = (changed
        && _endpoint
            .open(_root)
            .and_then(|mut dns| dns.refresh_dns())
            .is_err())
    .then(|| "The hosts file was saved, but DNS refresh could not be confirmed.".into());
    #[cfg(not(target_os = "macos"))]
    let warning = None;
    Applied { changed, warning }
}

#[cfg(test)]
mod tests;
