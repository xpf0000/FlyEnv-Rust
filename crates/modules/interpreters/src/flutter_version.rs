//! Both launchers can keep their own identity across an SDK upgrade.
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{io, path::Path, sync::LazyLock};

pub(crate) fn parse(line: &str) -> Option<String> {
    static VERSION: LazyLock<std::result::Result<Regex, regex::Error>> =
        LazyLock::new(|| Regex::new(r"Flutter\s+([0-9]+(?:\.[0-9]+){1,4})"));
    VERSION
        .as_ref()
        .ok()?
        .captures(line)
        .map(|c| c[1].to_owned())
}

// Flutter is a launcher script. An SDK upgrade need not change that script.
#[derive(Serialize, Deserialize)]
pub(crate) struct Cached {
    pub(crate) version: String,
    pub(crate) metadata: Vec<Option<Fingerprint>>,
}

pub(crate) fn metadata(bin: &Path) -> Result<Vec<Option<Fingerprint>>> {
    let Some(root) = bin
        .parent()
        .filter(|d| d.ends_with("bin"))
        .and_then(Path::parent)
    else {
        return Ok(Vec::new());
    };
    [
        "bin/cache/flutter.version.json",
        "bin/cache/flutter_tools.snapshot",
        "bin/internal/engine.version",
        "version",
        ".git/HEAD",
    ]
    .iter()
    .map(|p| match Fingerprint::read(&root.join(p)) {
        Ok(id) => Ok(Some(id)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    })
    .collect()
}
