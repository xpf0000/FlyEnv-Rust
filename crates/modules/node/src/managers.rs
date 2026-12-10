//! Unix Node version-manager layouts. Scanning never sources a shell or creates a multishell.
use flyenv_platform::scan::ScanPermit;
use flyenv_shared::{Result, directory_batch::DirectoryBatch};
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
};

pub(crate) fn binaries(
    batch: &DirectoryBatch,
    permit: &ScanPermit<'_>,
) -> Result<BTreeMap<PathBuf, &'static str>> {
    let mut found = BTreeMap::new();
    for (base, subdir, suffix, source) in [
        (fnm_root(), "node-versions", "installation/bin/node", "fnm"),
        (absolute_env("NVM_DIR"), "versions/node", "bin/node", "nvm"),
    ] {
        let Some(base) = base else { continue };
        let versions = base.join(subdir);
        if !versions.is_dir() {
            continue;
        }
        let listed = match batch.listing(&versions, || permit.check()) {
            Ok(list) => list,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound
                ) =>
            {
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        for dir in listed.directories() {
            permit.check()?;
            if dir
                .file_name()
                .is_some_and(|v| v.to_string_lossy().starts_with('v'))
                && dir.join(suffix).is_file()
            {
                found.entry(dir.join(suffix)).or_insert(source);
            }
        }
    }
    Ok(found)
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

fn fnm_root() -> Option<PathBuf> {
    absolute_env("FNM_DIR")
        .or_else(|| absolute_env("XDG_DATA_HOME").map(|p| p.join("fnm")))
        .or_else(|| {
            let base = if cfg!(target_os = "macos") {
                Path::new("Library/Application Support")
            } else {
                Path::new(".local/share")
            };
            absolute_env("HOME").map(|p| p.join(base).join("fnm"))
        })
}
