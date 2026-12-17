//! Probe only verified runtimes. Help and short-lived device results are independent.
use crate::{
    options::{Capabilities, parse_help},
    runtime::{self, Runtime},
};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result, lock};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::Path,
    process::Command,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

type Pending<T> = Arc<OnceLock<Result<Arc<T>>>>;
type Probe<T> = (Instant, Pending<T>);

#[derive(Default)]
pub(crate) struct Probes {
    help: Mutex<BTreeMap<String, Probe<Capabilities>>>,
    devices: Mutex<BTreeMap<String, Probe<Vec<Device>>>>,
}

#[derive(Serialize)]
pub(crate) struct Device {
    name: String,
    description: String,
}

fn cached<T>(
    map: &Mutex<BTreeMap<String, Probe<T>>>,
    key: &str,
    max_age: Duration,
    refresh: bool,
    run: impl FnOnce() -> Result<T>,
) -> Result<Arc<T>> {
    let now = Instant::now();
    let pending = {
        let mut lock = lock(map)?;
        if let Some((at, old)) = lock.get(key)
            && (old.get().is_none() || !refresh && now.duration_since(*at) < max_age)
        {
            old.clone()
        } else {
            if lock.len() >= 128
                && let Some(old) = lock
                    .iter()
                    .filter(|(_, (_, p))| p.get().is_some())
                    .min_by_key(|(_, (at, _))| *at)
                    .map(|(k, _)| k.clone())
            {
                lock.remove(&old);
            }
            let pending = Pending::<T>::default();
            lock.insert(key.into(), (now, pending.clone()));
            pending
        }
    };
    let result = pending.get_or_init(|| run().map(Arc::new)).clone();
    if result.is_err() {
        let mut lock = lock(map)?;
        if lock
            .get(key)
            .is_some_and(|(_, item)| Arc::ptr_eq(item, &pending))
        {
            lock.remove(key);
        }
    }
    result
}

fn output(root: &Path, item: &Runtime, flag: &str, timeout: Duration) -> Result<String> {
    let mut cmd = Command::new(&item.bin);
    cmd.arg(flag).current_dir(&item.path).env_clear();
    cmd.env("PATH", "/usr/bin:/bin").env("HOME", root);
    let check = || {
        if runtime::verify(root, &item.bin).is_ok_and(|current| current.identity == item.identity) {
            Ok(())
        } else {
            Err(std::io::Error::other(
                "Selected llama.cpp executable changed",
            ))
        }
    };
    check()?;
    let result = isolated_output(&mut cmd, timeout, check_active)?;
    check()?;
    if !result.status.success() || result.stdout.len() + result.stderr.len() > 2_000_000 {
        return Err(Error::new(
            "runtimeProbe",
            format!("llama-server {flag} failed ({})", result.status),
        ));
    }
    let mut combined = String::from_utf8_lossy(&result.stdout).into_owned();
    if !result.stderr.is_empty() {
        combined.push('\n');
        combined.push_str(&String::from_utf8_lossy(&result.stderr));
    }
    Ok(combined)
}

impl Probes {
    pub(crate) fn capabilities(&self, root: &Path, runtime: &Runtime) -> Result<Arc<Capabilities>> {
        cached(&self.help, &runtime.identity, Duration::MAX, false, || {
            let text = output(root, runtime, "--help", Duration::from_secs(60))?;
            parse_help(&text).map_err(|error| Error::new("runtimeProbe", error))
        })
    }

    pub(crate) fn devices(
        &self,
        root: &Path,
        runtime: &Runtime,
        refresh: bool,
    ) -> Result<Arc<Vec<Device>>> {
        cached(
            &self.devices,
            &runtime.identity,
            Duration::from_secs(30),
            refresh,
            || {
                let text = output(root, runtime, "--list-devices", Duration::from_secs(10))?;
                let pattern = regex::Regex::new(r"^\s*([a-zA-Z]+[0-9]+):\s*(.*)$")
                    .map_err(|error| Error::new("runtimeProbe", error))?;
                Ok(text
                    .lines()
                    .filter_map(|line| {
                        let cap = pattern.captures(line)?;
                        Some(Device {
                            name: cap[1].into(),
                            description: cap[2].into(),
                        })
                    })
                    .collect())
            },
        )
    }
}
