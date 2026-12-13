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
    #[cfg(target_os = "macos")] detected: Option<PathBuf>,
) -> Result<BTreeMap<PathBuf, &'static str>> {
    let mut found = BTreeMap::new();
    #[cfg(not(target_os = "macos"))]
    let detected = None;
    for (base, subdir, suffix, source) in [
        (
            fnm_root(detected),
            "node-versions",
            "installation/bin/node",
            "fnm",
        ),
        (nvm_root(), "versions/node", "bin/node", "nvm"),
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

pub(super) fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub(super) fn nvm_root() -> Option<PathBuf> {
    absolute_env("NVM_DIR").or_else(|| {
        if cfg!(target_os = "macos") {
            absolute_env("HOME").map(|home| home.join(".nvm"))
        } else {
            None
        }
    })
}

pub(super) fn fnm_root(detected: Option<PathBuf>) -> Option<PathBuf> {
    absolute_env("FNM_DIR")
        .or(detected)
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
