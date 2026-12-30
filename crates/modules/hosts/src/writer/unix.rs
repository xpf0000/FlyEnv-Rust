use super::{
    Action, Applied, Confirmation, Prepare, Sites, Status, conflict,
    transport::{Apply, Endpoint, Session, TIMEOUT},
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
enum CleanupPhase {
    Clear,
    Unconfirmed {
        retry_after: Instant,
        device: u64,
        inode: u64,
        error: Error,
    },
    RefreshDns,
}
struct Cleanup {
    phase: CleanupPhase,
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
fn file_conflict(action: Action, message: &'static str) -> Error {
    // Match the two unix_hosts.go diagnostics even if the local snapshot
    // rejects the edit before dispatch. Block operations keep their own text.
    if action == Action::Replace {
        Error::new("hostsChanged", message)
    } else {
        conflict()
    }
}
const CONTENT_CHANGED: &str = "hosts changed; reload before saving";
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
        .min(TIMEOUT);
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
            path: None,
        })
    }
    pub(crate) fn preview(&self, sites: &Sites) -> Result<crate::system_hosts::Preview> {
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        let path = &self.endpoint.target;
        let content = match self.endpoint.editor_peer(sites.application_root())? {
            Some(pid) => crate::system_hosts::signed_snapshot(pid)?.content,
            // Keep ordinary preview for a different enrollment or a dedicated
            // legacy writer. Never retry a failed signed read as a local read.
            None => crate::system_hosts::read(path)?,
        };
        Ok(crate::system_hosts::preview_from(sites, path, content))
    }

    pub(crate) fn prepare(&self, sites: &Sites, args: Prepare) -> Result<Confirmation> {
        let mut state = lock(&self.state)?;
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        let session = self
            .endpoint
            .open_for(sites.application_root(), args.action)?;
        let source = session.snapshot(&self.endpoint.target, args.action)?;
        let current = source.content;
        if args.digest != digest(&current) {
            return Err(file_conflict(args.action, CONTENT_CHANGED));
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
        let plan = state.pending.take().ok_or_else(expired)?;
        self.apply_plan(sites, &mut state, plan)
    }

    /// Do not consume or replace the user's pending manual confirmation.
    /// This request owns only the registered block, never arbitrary file text.
    #[cfg(target_os = "macos")]
    pub(crate) fn after_install(
        &self,
        sites: &Sites,
        write: bool,
        previous: Option<&str>,
    ) -> Result<()> {
        let mut state = lock(&self.state)?;
        if self.closing.load(Ordering::Acquire) {
            return Err(closed());
        }
        let owned = state
            .cleanup
            .as_ref()
            .map(|item| digest(&crate::system_hosts::managed_block(&item.entries)));
        if !write && previous.is_none() && owned.is_none() {
            return Ok(());
        }
        let session = self.endpoint.open(sites.application_root())?;
        let source = snapshot(&self.endpoint.target)?;
        let entries = write.then(|| sites.hosts_entries()).transpose()?;
        let lines = entries.as_deref().unwrap_or_default();
        let current = &source.content;
        let next = reconcile(current, lines)?;
        let expected =
            (!lines.is_empty()).then(|| digest(&crate::system_hosts::managed_block(lines)));
        if reconcile(current, "")? != *current
            && !previous
                .into_iter()
                .chain(owned.as_deref())
                .chain(expected.as_deref())
                .any(|hash| crate::system_hosts::matches_block(current, hash))
        {
            return Err(conflict());
        }
        let plan = Plan {
            id: random_id()?,
            expires: Instant::now() + VALIDITY,
            dev: source.dev,
            ino: source.ino,
            action: if write { Action::Sync } else { Action::Clear },
            digest: digest(current),
            result_digest: digest(&next),
            entries,
            replacement: None,
            changed: *current != next,
            session,
        };
        let result = self.apply_plan(sites, &mut state, plan)?;
        if let Some(warning) = result.warning {
            eprintln!("{warning}");
        }
        Ok(())
    }

    fn apply_plan(&self, sites: &Sites, state: &mut State, mut plan: Plan) -> Result<Applied> {
        if Instant::now() >= plan.expires {
            return Err(expired());
        }
        if plan.action == Action::Sync && plan.entries.as_deref() != Some(&sites.hosts_entries()?) {
            return Err(conflict());
        }
        let current = plan.session.snapshot(&self.endpoint.target, plan.action)?;
        if digest(&current.content) != plan.digest {
            return Err(file_conflict(plan.action, CONTENT_CHANGED));
        }
        if current.dev != plan.dev || current.ino != plan.ino {
            return Err(file_conflict(
                plan.action,
                "hosts file was replaced; reload before saving",
            ));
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
        let mut result = receipt(changed, &self.endpoint, sites.application_root());
        if let Err(error) = sites.dns.manual_commit(
            plan.action,
            plan.entries.as_deref(),
            plan.replacement.as_deref(),
        ) {
            result.warning = Some(
                format!("{}\n{}", result.warning.unwrap_or_default(), error.message)
                    .trim()
                    .to_owned(),
            );
        }
        match plan.action {
            Action::Sync => {
                state.cleanup = plan
                    .entries
                    .filter(|e| !e.is_empty())
                    .map(|entries| Cleanup {
                        phase: CleanupPhase::Clear,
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
    pub(crate) fn drain(&self) -> Result<()> {
        self.closing.store(true, Ordering::Release);
        // Commits retain the state lock until the final receipt.
        lock(&self.state)?.pending = None;
        Ok(())
    }
    pub(crate) fn shutdown(&self) -> Result<()> {
        self.drain()?;
        let mut state = lock(&self.state)?;
        if let Some(cleanup) = &mut state.cleanup {
            cleanup.finish(&self.endpoint)?;
            state.cleanup = None;
        }
        Ok(())
    }
}

impl Cleanup {
    fn finish(&mut self, endpoint: &Endpoint) -> Result<()> {
        if matches!(self.phase, CleanupPhase::RefreshDns) {
            return self.refresh_dns(endpoint);
        }
        let source = snapshot(&endpoint.target)?;
        let current = source.content;
        let cleared = reconcile(&current, "")?;
        if cleared == current {
            if matches!(self.phase, CleanupPhase::Unconfirmed { .. }) {
                // A lost reply can hide an already published clear.
                self.phase = CleanupPhase::RefreshDns;
                return self.refresh_dns(endpoint);
            }
            return Ok(());
        }
        if reconcile(&current, &self.entries)? != current {
            return Err(conflict());
        }
        if let CleanupPhase::Unconfirmed {
            retry_after,
            device,
            inode,
            error,
        } = &self.phase
        {
            if (source.dev, source.ino) != (*device, *inode) {
                return Err(conflict());
            }
            if Instant::now() < *retry_after {
                return Err(error.clone());
            }
            // Never reuse a possibly misaligned stream or send the old ticket again.
            let session = endpoint.open(&self.root).map_err(|_| error.clone())?;
            if !session.same_peer(&self.session) {
                return Err(error.clone());
            }
            self.session = session;
        }
        let limit = Instant::now() + TIMEOUT;
        let outcome = self.session.apply(&Apply {
            operation: Action::Clear,
            request_id: &random_id()?,
            expires_at: deadline(limit)?,
            device: source.dev,
            inode: source.ino,
            digest: &digest(&current),
            result_digest: &digest(&cleared),
            entries: None,
            content: None,
        });
        let (error, retry_after) = match outcome {
            Ok(true) => {
                self.phase = CleanupPhase::RefreshDns;
                return self.refresh_dns(endpoint);
            }
            Ok(false) => (
                Error::new(
                    "hostsUnknown",
                    "The helper reported an unexpected cleanup result. Check the hosts file.",
                ),
                Instant::now(),
            ),
            Err(error) if error.code == "hostsUnknown" => (error, limit),
            Err(error) => return Err(error),
        };
        self.phase = CleanupPhase::Unconfirmed {
            retry_after,
            device: source.dev,
            inode: source.ino,
            error: error.clone(),
        };
        Err(error)
    }
    fn refresh_dns(&self, endpoint: &Endpoint) -> Result<()> {
        if let Some(warning) = receipt(true, endpoint, &self.root).warning {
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
    Applied {
        changed,
        warning,
        saved: None,
    }
}

#[cfg(test)]
mod tests;
