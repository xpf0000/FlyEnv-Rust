//! A package upgrade may retire only the PHP-FPM instance in its confirmation.
use super::*;
use std::{collections::BTreeSet, ffi::OsStr, os::unix::ffi::OsStrExt};

pub(super) fn changed() -> Error {
    Error::new("superseded", "PHP-FPM changed. Confirm the upgrade again.")
}

fn snapshot() -> Result<BTreeMap<u32, u32>> {
    let output = command::command_output(
        Command::new("/bin/ps").args(["-axo", "pid=,ppid="]),
        Duration::from_secs(3),
    )?;
    let incomplete = || Error::new("ownership", "Cannot verify the PHP-FPM process tree");
    let mut parents = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let mut next = || {
            fields
                .next()
                .and_then(|v| v.parse().ok())
                .ok_or_else(incomplete)
        };
        parents.insert(next()?, next()?);
    }
    if !output.status.success() || !parents.contains_key(&std::process::id()) {
        return Err(incomplete());
    }
    Ok(parents)
}

fn tree(pid: u32, parents: &BTreeMap<u32, u32>) -> Result<BTreeSet<u32>> {
    if !parents.contains_key(&pid) && parents.values().any(|&parent| parent == pid) {
        return Err(Error::new(
            "ownership",
            "Cannot verify children of missing PHP-FPM master",
        ));
    }
    let mut members = BTreeSet::from([pid]);
    loop {
        let before = members.len();
        for (&child, parent) in parents {
            if members.contains(parent) {
                members.insert(child);
            }
        }
        if members.len() == before {
            return Ok(members);
        }
    }
}

fn verify_executable(pid: u32, bin: &Path) -> Result<()> {
    // FPM changes its process title. Use the mapped executable, never argv or a series PID file.
    let output = command::command_output(
        Command::new("/usr/sbin/lsof").args([
            "-nP",
            "-a",
            "-p",
            &pid.to_string(),
            "-d",
            "txt",
            "-Fn0",
        ]),
        Duration::from_secs(10),
    )?;
    if !output.status.success()
        || !output
            .stdout
            .split(|b| *b == 0)
            .filter_map(|field| field.strip_prefix(b"n"))
            .map(|name| Path::new(OsStr::from_bytes(name)))
            .any(|name| name.canonicalize().is_ok_and(|path| path == bin))
    {
        return Err(Error::new(
            "ownership",
            "Cannot verify the PHP-FPM master executable",
        ));
    }
    Ok(())
}

impl Instance {
    pub(super) fn stop_for_upgrade(&self, bin: &Path, pid: u32, generation: u64) -> Result<()> {
        // Ordinary Stop records a new intent. Keep the confirmed generation for this
        // operation and recheck it under the owner lock after the process queries.
        let _operation = lock(&self.operation)?;
        let check = |s: &ServiceStatus| {
            if s.generation != generation
                || s.bin.as_deref() != Some(bin)
                || pid <= 1
                || s.pid.is_some_and(|current| current != pid)
            {
                return Err(changed());
            }
            Ok(())
        };
        check(&self.status()?)?;
        let before = snapshot()?;
        let members = tree(pid, &before)?;
        if before.contains_key(&pid) {
            verify_executable(pid, bin)?;
            let mut owner = lock(&self.state)?;
            let status = owner.observe("PHP-FPM")?;
            check(&status)?;
            if status.state != Phase::Running || status.pid != Some(pid) || !owner.has_child() {
                return Err(changed());
            }
            // Only the private supervisor pipe can request termination. The foreground
            // master drains its workers, and the snapshot below verifies their exit.
            owner.request_stop(|_| Err(Error::new("platform", "PHP-FPM requires Unix")))?;
        }
        self.wait_for_stop()?;
        let remaining = snapshot()?;
        let mut owner = lock(&self.state)?;
        check(&owner.observe("PHP-FPM")?)?;
        if owner.has_child()
            || remaining
                .iter()
                .any(|(id, parent)| members.contains(id) || *parent == pid)
        {
            return Err(Error::new(
                "stopping",
                "Cannot confirm PHP-FPM master and workers exited",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
