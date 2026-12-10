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
    Stop,
    Restart,
    RestartSaved { generation: u64 },
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub bin: PathBuf,
    pub version: String,
    pub source: String,
    pub in_path: bool,
    pub aliases: Vec<String>,
    pub install_dir: PathBuf,
    #[serde(flatten)]
    pub paths: BTreeMap<String, PathBuf>,
}

/// Only verified candidates become selectable. A disappeared file or an unrelated
/// version banner is an ordinary miss. A failed OS probe leaves the list unknown
/// when no independent candidate succeeded.
pub fn verified_installations(
    probes: impl IntoIterator<Item = flyenv_shared::Result<Installation>>,
) -> flyenv_shared::Result<Vec<Installation>> {
    let mut rows = Vec::new();
    let mut error = None;
    for probe in probes {
        match probe {
            Ok(row) => rows.push(row),
            Err(e) if matches!(e.code, "missing" | "version") => {}
            Err(e) => {
                error.get_or_insert(e);
            }
        }
    }
    if rows.is_empty()
        && let Some(error) = error
    {
        return Err(error);
    }
    Ok(rows)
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
        assert!(
            verified_installations([Err(ignored()), Err(gone())])
                .unwrap()
                .is_empty()
        );
        assert!(verified_installations([Err(timeout()), Err(ignored())]).is_err());
        let bin = PathBuf::from("verified");
        let verified = Installation {
            bin: bin.clone(),
            version: "1.2".into(),
            source: "Custom".into(),
            in_path: false,
            aliases: Vec::new(),
            install_dir: PathBuf::new(),
            paths: BTreeMap::new(),
        };
        let rows = verified_installations([Err(timeout()), Ok(verified)]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].bin, bin);
    }
}
