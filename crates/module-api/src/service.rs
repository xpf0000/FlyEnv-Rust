use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ServiceStatus {
    pub state: Phase,
    /// Changes for every owned launch or explicit lifecycle intent.
    pub generation: u64,
    pub pid: Option<u32>,
    pub bin: Option<PathBuf>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceAction {
    Start,
    /// Use the verified installation bound to a named group, independent of page selection.
    StartVersion,
    Stop,
    Restart,
    RestartSaved {
        generation: u64,
    },
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub components: BTreeMap<String, String>,
    pub bin: PathBuf,
    pub version: String,
    pub source: String,
    pub in_path: bool,
    pub in_environment: bool,
    pub aliases: Vec<String>,
    pub install_dir: PathBuf,
    #[serde(flatten)]
    pub paths: BTreeMap<String, PathBuf>,
}

/// A discovered executable whose version could not be verified. Kept outside
/// selectable installations so legacy clients cannot accidentally start it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationIssue {
    pub source: String,
    pub bin: PathBuf,
    pub install_dir: PathBuf,
    pub error: flyenv_shared::Error,
}

#[derive(Default)]
pub struct InstallationScan {
    pub items: Vec<Installation>,
    pub issues: Vec<InstallationIssue>,
}

impl InstallationScan {
    pub fn record(&mut self, mut item: Installation, version: flyenv_shared::Result<String>) {
        match version {
            Ok(version) => {
                item.version = version;
                self.items.push(item);
            }
            Err(error) if error.code != "missing" => self.issues.push(InstallationIssue {
                source: item.source,
                bin: item.bin,
                install_dir: item.install_dir,
                error,
            }),
            Err(_) => {}
        }
    }

    /// A missing file or unrelated version banner is an ordinary miss. A failed
    /// OS probe leaves the list unknown only when no independent candidate succeeded.
    pub fn failure(&self) -> Option<flyenv_shared::Error> {
        if !self.items.is_empty() {
            return None;
        }
        self.issues
            .iter()
            .find(|issue| issue.error.code != "version")
            .map(|issue| issue.error.clone())
    }

    pub fn verified(self) -> flyenv_shared::Result<Vec<Installation>> {
        self.failure().map_or(Ok(self.items), Err)
    }
}

#[cfg(test)]
mod discovery_tests {
    use super::*;
    use flyenv_shared::Error;

    #[test]
    fn failed_probes_preserve_unknown_state_and_independent_installations() {
        let timeout = || {
            Error::from(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "probe timed out",
            ))
        };
        let ignored = || Error::new("version", "unrelated banner");
        let gone = || Error::new("missing", "candidate removed");
        let bin = PathBuf::from("verified");
        let verified = Installation {
            bin: bin.clone(),
            version: "1.2".into(),
            components: BTreeMap::new(),
            source: "Custom".into(),
            in_path: false,
            in_environment: false,
            aliases: Vec::new(),
            install_dir: PathBuf::new(),
            paths: BTreeMap::new(),
        };
        let mut report = InstallationScan::default();
        report.record(verified.clone(), Err(ignored()));
        report.record(verified.clone(), Err(gone()));
        assert_eq!(report.issues.len(), 1);
        assert!(report.failure().is_none());
        report.record(verified.clone(), Err(timeout()));
        assert!(report.failure().is_some());
        report.record(verified, Ok("1.2".into()));
        let rows = report.verified().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].bin, bin);
    }
}
