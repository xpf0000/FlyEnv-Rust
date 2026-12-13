//! PHP on macOS publishes FPM and CLI independently. A version is usable
//! only after both programs are validated and published in one rename.
mod catalog;
mod install;
mod ownership;
#[cfg(test)]
mod tests;

use super::*;
use flyenv_core::{
    download::{Progress, Transfer},
    files::{checked_private_file, import_config},
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_platform::{command::check_active, version_cache::Fingerprint};
use flyenv_shared::Error;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    os::unix::fs::MetadataExt,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

const FPM: &str = "sbin/php-fpm";
const CLI: &str = "bin/php";
const RECEIPT: &str = ".flyenv-install.json";

#[derive(Default)]
pub(super) struct Packages {
    pub(super) transfer: Arc<Transfer>,
    pub(super) revision: Arc<AtomicU64>,
    // Presence in the map authorizes this release, its value authorizes deletion.
    listed: Mutex<BTreeMap<String, Listed>>,
}

struct Listed {
    installed: bool,
    identity: Option<String>,
}

fn valid(version: &str) -> bool {
    let mut parts = version.split('.');
    (0..3).all(|_| {
        parts
            .next()
            .is_some_and(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()))
    }) && parts.next().is_none()
}

fn url(version: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    format!("https://dl.static-php.dev/static-php-cli/bulk/php-{version}-fpm-macos-{arch}.tar.gz")
}

fn directory_id(path: &Path) -> Result<(u64, u64)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() || path.canonicalize()? != path {
        return Err(Error::new("ownership", path.display()));
    }
    Ok((meta.dev(), meta.ino()))
}

fn changed() -> Error {
    Error::new(
        "ownership",
        "PHP installation changed. Refresh the list before removal.",
    )
}

impl VersionProvider for PhpModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        let mut listed = lock(&self.packages.listed)?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let root = self.owner.create_subdirectory(Path::new("packages"))?;
        let mut next = BTreeMap::new();
        let mut rows = Vec::new();
        for version in catalog::versions(&cache)? {
            let dir = root.join(format!("static-php-{version}"));
            // A failed stat may retain the previous indication, never its
            // authority to remove a directory.
            let (installed, identity) = match dir.join(FPM).try_exists() {
                Ok(true) => (true, ownership::snapshot(&root, &dir, &version).ok()),
                Ok(false) => (false, None),
                Err(_) => (listed.get(&version).is_some_and(|row| row.installed), None),
            };
            next.insert(
                version.clone(),
                Listed {
                    installed,
                    identity: identity.clone(),
                },
            );
            rows.push(ReleaseInfo {
                url: url(&version),
                version,
                installed,
                managed: identity.is_some(),
                removal_identity: identity,
            });
        }
        *listed = next;
        Ok(rows)
    }

    fn install(&self, version: &str) -> Result<Progress> {
        if !lock(&self.packages.listed)?.contains_key(version) {
            return Err(Error::new("catalog", "Choose a listed PHP version"));
        }
        let packages = self.owner.create_subdirectory(Path::new("packages"))?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let root = packages.join(format!("static-php-{version}"));
        let expected = (directory_id(&packages)?, directory_id(&cache)?);
        let lease = self.owner.lease.clone();
        let revision = self.packages.revision.clone();
        let release = version.to_owned();
        self.packages
            .transfer
            .start(version, &root.clone(), move |ctx| {
                let _lease = lease;
                let validate = || {
                    ctx.ensure_active()?;
                    if expected != (directory_id(&packages)?, directory_id(&cache)?)
                        || root.is_symlink()
                    {
                        return Err(Error::new(
                            "ownership",
                            "PHP installation destination changed",
                        ));
                    }
                    Ok(())
                };
                validate()?;
                install::pair(ctx, &cache, &release, validate)?;
                revision.fetch_add(1, Ordering::Release);
                Ok(())
            })
    }

    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _version: &str) -> Result<()> {
        Err(changed())
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let mut listed = lock(&self.packages.listed)?;
        let token = listed.get_mut(version).ok_or_else(changed)?;
        let supplied = identity.ok_or_else(changed)?;
        if token.identity.as_deref() != Some(supplied) {
            return Err(changed());
        }
        let warning = self
            .packages
            .transfer
            .while_idle(|| self.remove_static(version, supplied))?;
        token.installed = false;
        token.identity = None;
        Ok(warning)
    }
}

pub(super) fn published(packages: &Path, dir: &Path) -> bool {
    let Some(version) = dir
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|s| s.strip_prefix("static-php-"))
    else {
        return false;
    };
    valid(version) && ownership::snapshot(packages, dir, version).is_ok()
}
