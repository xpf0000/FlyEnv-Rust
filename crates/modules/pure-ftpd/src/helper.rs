//! Pure-FTPd's only privileged boundary. A new, authenticated round trip is
//! opened per action. No background discovery, installation, or automatic retry.
//! See FlyEnv c39c72d AppHelperCheck.ts, Helper.ts, helper-go/darwin.go.
#[cfg(test)]
mod tests;
mod wire;

use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::path::Path;
use wire::{Action, Endpoint, Input};

pub(super) trait Helper: Send + Sync {
    fn start(&self, bin: &Path, config: &str, users: &str) -> Result<u32>;
    fn stop(&self) -> Result<Option<u32>>;
    fn refresh(&self, users: &str) -> Result<()>;
}

pub(super) struct System;

fn unavailable(mut error: Error) -> Error {
    error.message = if cfg!(target_os = "macos") {
        "Pure-FTPd requires the authorized FlyEnv macOS Helper for this account."
    } else {
        "Pure-FTPd requires the authorized FlyEnv Linux Helper for this account."
    }
    .into();
    error
}

fn uncertain() -> Error {
    Error::new(
        "helperUncertain",
        "The Helper did not confirm the result. Check the managed FTP service before retrying.",
    )
}

fn pid(value: &Value) -> Result<u32> {
    value
        .as_u64()
        .filter(|&p| p <= i32::MAX as u64)
        .map(|p| p as u32)
        .ok_or_else(uncertain)
}

impl Helper for System {
    fn start(&self, bin: &Path, config: &str, users: &str) -> Result<u32> {
        Endpoint::system().start(bin, config, users)
    }
    fn stop(&self) -> Result<Option<u32>> {
        Endpoint::system().stop()
    }
    fn refresh(&self, users: &str) -> Result<()> {
        Endpoint::system().refresh(users)
    }
}

impl Helper for Endpoint {
    fn start(&self, bin: &Path, config: &str, users: &str) -> Result<u32> {
        let path = bin
            .to_str()
            .filter(|s| {
                bin.is_absolute()
                    && bin.file_name().is_some_and(|n| n == "pure-ftpd")
                    && !s.contains('\0')
                    && !bin
                        .components()
                        .any(|c| c == std::path::Component::ParentDir)
            })
            .ok_or_else(|| Error::new("selection", "Select a verified Pure-FTPd installation"))?;
        let data = self.execute(
            Action::Start,
            &[Input {
                bin: Some(path),
                config: Some(config),
                users,
            }],
        )?;
        match pid(&data)? {
            0 => Err(uncertain()),
            p => Ok(p),
        }
    }

    fn stop(&self) -> Result<Option<u32>> {
        let data = self.execute(Action::Stop, &[])?;
        let p = pid(&data)?;
        Ok((p != 0).then_some(p))
    }

    fn refresh(&self, users: &str) -> Result<()> {
        let data = self.execute(
            Action::Refresh,
            &[Input {
                bin: None,
                config: None,
                users,
            }],
        )?;
        if data != true {
            return Err(uncertain());
        }
        Ok(())
    }
}
