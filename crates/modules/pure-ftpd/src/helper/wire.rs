use super::{unavailable, uncertain};
use flyenv_shared::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use zeroize::Zeroizing;

const LIMIT: usize = 1024 * 1024;
pub(super) struct Endpoint(flyenv_platform::helper::Endpoint);
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Action {
    Start,
    Stop,
    Refresh,
}

impl Action {
    fn function(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Refresh => "refreshUsers",
        }
    }
}

// Declaration order matches encoding/json's object-key sorting.
#[derive(Serialize)]
pub(super) struct Input<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) bin: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) config: Option<&'a str>,
    pub(super) users: &'a str,
}

fn invalid() -> Error {
    Error::new(
        "helperInput",
        "Invalid or oversized Pure-FTPd Helper request",
    )
}

impl Endpoint {
    pub(super) fn system() -> Self {
        Self(flyenv_platform::helper::Endpoint::system())
    }
    #[cfg(test)]
    pub(super) fn fixture(directory: &std::path::Path) -> Self {
        Self(flyenv_platform::helper::Endpoint::fixture(directory))
    }
    pub(super) fn execute(&self, action: Action, args: &[Input<'_>]) -> Result<Value> {
        if let Some(input) = args.first() {
            if input.users.len() > LIMIT || input.config.is_some_and(|c| c.len() > LIMIT) {
                return Err(invalid());
            }
            let snapshot = Input {
                bin: None,
                config: input.config,
                users: input.users,
            };
            let json = Zeroizing::new(serde_json::to_vec(&snapshot).map_err(|_| invalid())?);
            if json.len() > LIMIT - 8192 {
                return Err(invalid());
            }
        }
        #[cfg(target_os = "linux")]
        let versions = &[50, 51, flyenv_platform::helper::maintenance::VERSION];
        #[cfg(not(target_os = "linux"))]
        let versions = &[50, 51];
        let pid = self.0.business_peer(versions).map_err(|e| {
            if e.code == "helperUnavailable" {
                unavailable(e)
            } else {
                e
            }
        })?;
        let err = match self.0.call("ftp", action.function(), args, Some(pid)) {
            Ok((_, value)) => return Ok(value),
            Err(err) => err,
        };
        if err.code == "helperInput" {
            return Err(invalid());
        }
        if err.code == "helperUnavailable" {
            return Err(unavailable(err));
        }
        if err.code != "helperRejected" {
            return Err(uncertain());
        }
        match err.message {
            // Both darwin_ftp.go conflicts precede creation of a new job.
            msg if action == Action::Start
                && (msg == "FTP is already managed; stop before starting"
                    || msg.starts_with("FTP job already exists;")
                    || msg == "FTP service is already active or changing state"
                    || msg == "FTP systemd unit belongs to another service") =>
            {
                Err(Error::new(
                    "helperConflict",
                    "A managed FTP job already exists. Check it before starting another.",
                ))
            }
            // v50 unix_ftp.go and darwinFTPBinary reject these inputs before
            // beginDarwinFTPJob writes its intent. Never adopt a later job.
            msg if action == Action::Start
                && (matches!(
                    msg.as_str(),
                    "expected bounded FTP configuration"
                        | "invalid FTP configuration line"
                        | "invalid FTP users"
                        | "invalid or duplicate FTP account"
                        | "expected pure-ftpd executable"
                        | "expected pure-pw executable"
                        | "unexpected FTP executable target"
                        | "FTP executable must be bounded regular executable"
                        | "FTP executable must be a bounded regular executable file"
                        | "FTP root launcher requires an ELF binary, not a script"
                        | "FTP requires executable Mach-O"
                        | "FTP requires executable Mach-O, not script"
                ) || msg.starts_with("duplicate FTP option: ")
                    || msg.starts_with("unsupported or invalid root FTP option: ")) =>
            {
                Err(invalid())
            }
            _ => Err(Error::new(
                "helperRejected",
                "The Helper rejected the FTP operation or could not finish it. Check the managed FTP service.",
            )),
        }
    }
}
