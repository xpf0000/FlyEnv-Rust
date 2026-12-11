//! Single-use confirmations and the Host module's admitted writes share one owner.
use crate::Sites;
use flyenv_shared::Error;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
use flyenv_shared::Result;
use serde::{Deserialize, Serialize};

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod transport;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod unix;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) use unix::Writer;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Action {
    Sync,
    Clear,
    Replace,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prepare {
    action: Action,
    digest: String,
    content: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ticket {
    pub(super) id: String,
}
#[derive(Serialize)]
pub(super) struct Status {
    available: bool,
    reason: Option<String>,
}
#[derive(Serialize)]
pub(super) struct Confirmation {
    id: String,
    action: Action,
    path: String,
    digest: String,
    changed: bool,
}
#[derive(Serialize)]
pub(super) struct Applied {
    changed: bool,
    warning: Option<String>,
}

fn unavailable() -> Error {
    Error::new(
        "hostsWriterUnavailable",
        "The Hosts helper has no verified enrollment for this application. System hosts are read-only.",
    )
}
fn conflict() -> Error {
    Error::new(
        "hostsChanged",
        "The hosts file or site entries changed. Refresh and review the new preview.",
    )
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) struct Writer;
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
impl Writer {
    pub(super) fn new() -> Self {
        Self
    }
    pub(super) fn status(&self, _: &Sites) -> Result<Status> {
        Ok(Status {
            available: false,
            reason: Some(unavailable().message),
        })
    }
    pub(super) fn prepare(&self, _: &Sites, _: Prepare) -> Result<Confirmation> {
        Err(unavailable())
    }
    pub(super) fn commit(&self, _: &Sites, _: &str) -> Result<Applied> {
        Err(unavailable())
    }
    pub(super) fn cancel(&self, _: &str) -> Result<bool> {
        Ok(false)
    }
    pub(super) fn shutdown(&self) -> Result<()> {
        Ok(())
    }
}
