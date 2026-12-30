//! The Linux endpoint has no siteNetwork method. Keep the original
//! read/digest/write sequence, but retain the native managed-block ownership check.
use super::*;
use crate::system_hosts::{entries_for_families, managed_block, matches_block, reconcile};
use flyenv_platform::helper::{Endpoint, maintenance::VERSION};
use serde_json::{Value, json};

const POLICY: &str = "/etc/flyenv-helper/policy.json";
pub(crate) fn certificate_helper(root: &Path) -> Result<u32> {
    if !Path::new(POLICY).try_exists()? {
        return Err(Error::new(
            "helperUnavailable",
            "The FlyEnv Helper is not installed",
        ));
    }
    authorized(root)
}

fn enrolled(root: &Path, endpoint: &Endpoint) -> Result<bool> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let path = Path::new(POLICY);
    let file = match std::fs::File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || metadata.uid() != 0
        || metadata.mode() & 0o022 != 0
        || metadata.nlink() != 1
        || path.canonicalize()? != path
    {
        return Err(failure("Invalid Linux Helper policy"));
    }
    let policy: Value = serde_json::from_reader(file.take(65537)).map_err(failure)?;
    Ok(matches!(policy["version"].as_u64(), Some(51 | VERSION))
        && policy["uid"] == endpoint.account()
        && policy["dataRoot"].as_str().map(Path::new) == Some(&root.canonicalize()?))
}

pub(crate) fn authorized(root: &Path) -> Result<u32> {
    let endpoint = Endpoint::system();
    if !enrolled(root, &endpoint)? {
        return Err(failure("Linux Helper is not enrolled for this directory"));
    }
    endpoint.business_peer(&[VERSION])
}

pub(crate) fn editor_peer(root: &Path) -> Result<Option<u32>> {
    let endpoint = Endpoint::system();
    let pid = endpoint.business_peer(&[VERSION])?;
    Ok(enrolled(root, &endpoint)?.then_some(pid))
}

fn publish(endpoint: &Endpoint, lines: &str, receipt: &mut Option<String>) -> Result<()> {
    let pid = endpoint.business_peer(&[VERSION])?;
    let (_, snapshot) = endpoint.call::<Value>("host", "readHosts", &[], Some(pid))?;
    let content = snapshot["content"]
        .as_str()
        .ok_or_else(|| failure("Missing hosts content"))?;
    let digest = format!("{:x}", Sha256::digest(content.as_bytes()));
    if snapshot["digest"] != digest {
        return Err(failure("Invalid hosts digest"));
    }
    let next = (!lines.is_empty()).then(|| format!("{:x}", Sha256::digest(managed_block(lines))));
    reconcile(content, lines)?;
    if content.contains("#X-HOSTS-BEGIN#") || content.contains("#X-HOSTS-END#") {
        if !receipt
            .iter()
            .chain(next.iter())
            .any(|id| matches_block(content, id))
            || content.matches("#X-HOSTS-BEGIN#").count() != 1
            || content.matches("#X-HOSTS-END#").count() != 1
        {
            return Err(failure("FlyEnv hosts block was edited independently"));
        }
    }
    let entries = lines
        .lines()
        .map(|line| {
            let (ip, domain) = line
                .split_once("     ")
                .ok_or_else(|| failure("Invalid hosts entry"))?;
            Ok(json!({"domain":domain,"ip":ip}))
        })
        .collect::<Result<Vec<_>>>()?;
    let operation = if entries.is_empty() {
        "clearManagedEntries"
    } else {
        "syncManagedEntries"
    };
    let (_, result) = endpoint.call(
        "host",
        operation,
        &[json!({"digest":digest,"entries":entries})],
        Some(pid),
    )?;
    if !result.is_boolean() {
        return Err(failure("Unconfirmed hosts update"));
    }
    *receipt = next;
    Ok(())
}

impl Controller {
    pub(super) fn sync_linux(
        &self,
        sites: &Sites,
        state: &mut State,
        options: Options,
        after_install: bool,
    ) -> Result<bool> {
        let root = sites.application_root();
        let endpoint = Endpoint::system();
        let rows = sites.registration_rows()?;
        let preview = || {
            if let Err(err) = sites.save_mappings(&rows, options.ipv6) {
                eprintln!("Could not update app.hosts.txt ({})", err.code);
            }
        };
        if !options.write_hosts && state.hosts_receipt.is_none() {
            preview();
            return Ok(true);
        }
        let lines = if options.write_hosts {
            preview();
            entries_for_families(&rows, options.ipv6)?
        } else {
            String::new()
        };
        if !enrolled(root, &endpoint)? {
            if after_install {
                return Ok(false);
            }
            if !Path::new(POLICY).try_exists()? {
                return Err(Error::new(
                    "helperUnavailable",
                    "The FlyEnv Helper is not installed",
                ));
            }
            return Err(failure("Linux Helper is not enrolled for this directory"));
        }
        publish(&endpoint, &lines, &mut state.hosts_receipt)?;
        if !options.write_hosts {
            preview();
        }
        Ok(true)
    }
    pub(super) fn clear_linux(&self, sites: &Sites, state: &mut State) -> Result<()> {
        if state.hosts_receipt.is_none() {
            return Ok(());
        }
        let endpoint = Endpoint::system();
        if !enrolled(sites.application_root(), &endpoint)? {
            return Err(failure("Linux Helper binding changed"));
        }
        publish(&endpoint, "", &mut state.hosts_receipt)
    }
}
