//! One site registration feeds both system mappings and the Helper's loopback zone.
//! Only an explicitly enrolled data root can publish or clear system state.
use crate::Sites;
use flyenv_shared::{Error, Result, lock, preferences};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path, sync::Mutex};

const FILE: &str = "site-network.json";
#[derive(Clone, Copy, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Options {
    enabled: bool,
    write_hosts: bool,
    ipv6: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            enabled: false,
            write_hosts: false,
            ipv6: true,
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Request {
    revision: String,
    enabled: bool,
    write_hosts: bool,
    ipv6: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Install {
    install: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Status {
    #[serde(flatten)]
    options: Options,
    available: bool,
    running: bool,
    port: u16,
    domains: BTreeSet<String>,
    installed: BTreeSet<String>,
    conflicts: BTreeSet<String>,
    error: Option<String>,
    revision: String,
}

fn failure(e: impl ToString) -> Error {
    Error::new("siteNetwork", e)
}
fn read(root: &Path) -> Result<Options> {
    let path = root.join(FILE);
    if path.is_symlink() {
        return Err(failure("Redirected site DNS preferences"));
    }
    if !path.try_exists()? {
        return Ok(Options {
            write_hosts: authorized(root).is_ok(),
            ..Default::default()
        });
    }
    flyenv_core::files::checked_private_file(&path, root)?;
    preferences::read(root, FILE).map_err(failure)
}

#[cfg(target_os = "macos")]
pub(super) fn authorized(root: &Path) -> Result<u32> {
    let (pid, health) = flyenv_platform::helper::Endpoint::system().health(&[51])?;
    let hash = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
    if health["siteRoot"] != hash {
        return Err(failure(
            "FlyEnv Helper is registered to another data directory",
        ));
    }
    Ok(pid)
}
#[cfg(not(target_os = "macos"))]
fn authorized(_: &Path) -> Result<u32> {
    Err(failure("Site DNS requires macOS"))
}

pub(super) fn manual_ipv6(sites: &Sites) -> Result<Option<bool>> {
    if let Some((options, _)) = &lock(&sites.dns.0)?.unsaved {
        return Ok(Some(options.ipv6));
    }
    let root = sites.application_root();
    if root.join(FILE).try_exists()? {
        return Ok(Some(read(root)?.ipv6));
    }
    Ok(authorized(root).ok().map(|_| true))
}

fn suffixes(names: &BTreeSet<String>) -> BTreeSet<String> {
    names
        .iter()
        .map(|n| n.trim_start_matches("*."))
        .filter(|n| {
            *n != "localhost"
                && !n.ends_with(".localhost")
                && n.parse::<std::net::IpAddr>().is_err()
        })
        .map(|n| if n.ends_with(".test") { "test" } else { n })
        .map(str::to_owned)
        .collect()
}

#[derive(Default)]
struct State {
    // A lost response can follow a successful publication. Cleanup responsibility
    // therefore outlives the cache of fully successful synchronizations.
    cleanup: Option<bool>,
    unsaved: Option<(Options, String)>,
    last: Option<(u32, BTreeSet<String>, Options)>,
    error: Option<String>,
    closed: bool,
}
impl State {
    fn options(&self, root: &Path) -> Result<Options> {
        match &self.unsaved {
            Some((options, _)) => Ok(*options),
            None => read(root),
        }
    }
    fn persist(&mut self, root: &Path, options: Options) {
        self.unsaved = preferences::write(root, FILE, options).err().map(|err| {
            (
                options,
                format!("Network change applied, preferences not saved: {err}"),
            )
        });
    }
}

#[derive(Default)]
pub(crate) struct Controller(Mutex<State>);

#[derive(Deserialize, Default)]
struct Reply {
    running: bool,
    port: u16,
    installed: BTreeSet<String>,
    conflicts: BTreeSet<String>,
    warning: String,
    failure: String,
}
impl Reply {
    fn check(&self) -> Result<()> {
        if !self.failure.is_empty() {
            return Err(failure(&self.failure));
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn dispatch(
    root: &Path,
    pid: u32,
    names: &BTreeSet<String>,
    options: Options,
    inspect: bool,
    clear: bool,
) -> Result<Reply> {
    // Keep lexicographic field order for Go encoding/json signature compatibility.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Network<'a> {
        clear_hosts: bool,
        enabled: bool,
        inspect: bool,
        ipv6: bool,
        names: &'a BTreeSet<String>,
        root: &'a Path,
        write_hosts: bool,
    }
    let request = Network {
        clear_hosts: clear,
        enabled: options.enabled,
        inspect,
        ipv6: options.ipv6,
        names,
        root,
        write_hosts: options.write_hosts,
    };
    let (_, v) = flyenv_platform::helper::Endpoint::system().call(
        "host",
        "siteNetwork",
        &[request],
        Some(pid),
    )?;
    serde_json::from_value(v).map_err(failure)
}
#[cfg(not(target_os = "macos"))]
fn dispatch(_: &Path, _: u32, _: &BTreeSet<String>, _: Options, _: bool, _: bool) -> Result<Reply> {
    Err(failure("Site DNS requires macOS"))
}

impl Controller {
    fn status_locked(&self, sites: &Sites, state: &State) -> Result<Status> {
        let root = sites.application_root();
        let options = state.options(root)?;
        let names = sites.dns_names()?;
        let domains = suffixes(&names);
        let mut error = state.error.clone();
        let connection = authorized(root)
            .and_then(|pid| dispatch(root, pid, &names, options, true, false).map(|r| (pid, r)));
        let available = connection.is_ok();
        let (pid, r) = connection.unwrap_or_else(|e| {
            if options.enabled || options.write_hosts {
                error = Some(e.message)
            }
            (
                0,
                Reply {
                    port: 1053,
                    ..Default::default()
                },
            )
        });
        if !r.failure.is_empty() && options.enabled {
            error = Some(r.failure)
        }
        if let Some((_, warning)) = &state.unsaved {
            error = Some(match error {
                Some(err) => format!("{err}\n{warning}"),
                None => warning.clone(),
            });
        }
        let stamp = serde_json::to_vec(&(options, &names, pid, &r.installed, &r.conflicts))
            .map_err(failure)?;
        Ok(Status {
            options,
            available,
            running: r.running,
            port: r.port,
            domains,
            installed: r.installed,
            conflicts: r.conflicts,
            error,
            revision: format!("{:x}", Sha256::digest(stamp)),
        })
    }
    pub(super) fn status(&self, sites: &Sites) -> Result<Status> {
        let state = lock(&self.0)?;
        self.status_locked(sites, &state)
    }
    pub(super) fn install(&self, sites: &Sites, args: Install) -> Result<Status> {
        if !args.install {
            return self.status(sites);
        }
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        let root = sites.application_root();
        #[cfg(target_os = "macos")]
        flyenv_platform::elevation::install_helper(root)?;
        let start = std::time::Instant::now();
        while let Err(err) = authorized(root) {
            if start.elapsed() >= std::time::Duration::from_secs(5) {
                return Err(err);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let options = state.options(root)?;
        self.apply(sites, &mut state, options, false, true)?;
        self.status_locked(sites, &state)
    }
    pub(super) fn configure(&self, sites: &Sites, args: Request) -> Result<Status> {
        let mut state = lock(&self.0)?;
        let before = self.status_locked(sites, &state)?;
        if state.closed || before.revision != args.revision {
            return Err(failure("Site DNS changed. Refresh and retry."));
        }
        let options = Options {
            enabled: args.enabled,
            write_hosts: args.write_hosts,
            ipv6: args.ipv6,
        };
        let clear =
            !args.write_hosts && (before.options.write_hosts || state.cleanup == Some(true));
        if let Err(err) = self.apply(sites, &mut state, options, clear, true) {
            state.error = Some(err.message.clone());
            return Err(err);
        }
        self.status_locked(sites, &state)
    }
    fn apply(
        &self,
        sites: &Sites,
        state: &mut State,
        options: Options,
        clear: bool,
        persist: bool,
    ) -> Result<()> {
        let root = sites.application_root();
        let names = sites.dns_names()?;
        let old = state.options(root)?;
        let mut warning = None;
        let clear = clear || (!options.write_hosts && state.cleanup == Some(true));
        if options.enabled || options.write_hosts || old.enabled || clear || state.cleanup.is_some()
        {
            let pid = authorized(root)?;
            if !persist
                && state
                    .last
                    .as_ref()
                    .is_some_and(|(p, n, o)| *p == pid && n == &names && *o == options)
            {
                return Ok(());
            }
            state.cleanup = Some(options.write_hosts || clear);
            state.last = None;
            let result = dispatch(root, pid, &names, options, false, clear)?;
            result.check()?;
            state.cleanup = (options.enabled || options.write_hosts).then_some(options.write_hosts);
            state.last = Some((pid, names, options));
            warning = (!result.warning.is_empty()).then_some(result.warning);
        } else {
            state.last = None;
        }
        state.error = warning;
        if persist {
            state.persist(root, options);
        }
        Ok(())
    }
    pub(crate) fn refresh(&self, sites: &Sites) -> Result<()> {
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        let options = state.options(sites.application_root())?;
        let result = self.apply(sites, &mut state, options, false, false);
        if let Err(err) = &result {
            state.error = Some(err.message.clone());
            state.last = None;
        }
        result
    }
    pub(super) fn shutdown(&self, sites: &Sites) -> Result<()> {
        let mut state = lock(&self.0)?;
        state.closed = true;
        let Some(clear) = state.cleanup else {
            return Ok(());
        };
        let root = sites.application_root();
        let result = dispatch(
            root,
            authorized(root)?,
            &BTreeSet::new(),
            Options::default(),
            false,
            clear,
        )?;
        result.check()?;
        state.cleanup = None;
        state.last = None;
        if !result.warning.is_empty() {
            return Err(failure(result.warning));
        }
        Ok(())
    }
}

pub fn site_network_configured(root: &Path) -> bool {
    read(root).is_ok_and(|o| o.enabled || o.write_hosts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_preferences_keep_effective_options_without_republishing() {
        let temp = tempfile::tempdir().unwrap();
        let root = &temp.path().canonicalize().unwrap();
        let path = root.join(FILE);
        std::fs::create_dir(&path).unwrap();
        let mut state = State::default();
        let options = Options {
            enabled: true,
            write_hosts: true,
            ipv6: false,
        };
        state.persist(root, options);
        assert!(state.unsaved.is_some());
        assert!(state.options(root).unwrap() == options);
        std::fs::remove_dir(&path).unwrap();
        state.persist(root, options);
        assert!(state.unsaved.is_none());
        assert!(read(root).unwrap() == options);
    }
}
