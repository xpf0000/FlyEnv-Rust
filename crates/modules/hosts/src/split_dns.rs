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
    // A user requesting a specific operation must not first publish the
    // legacy default hosts block. Old callers retain install-and-sync.
    revision: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Status {
    #[serde(flatten)]
    options: Options,
    available: bool,
    helper: HelperState,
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

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum HelperState {
    Ready,
    Outdated,
    OtherRoot,
    Unavailable,
}

#[cfg(target_os = "macos")]
fn check_helper(root: &Path) -> (HelperState, u32) {
    let Ok((pid, health)) = flyenv_platform::helper::Endpoint::system().health(&[50, 51]) else {
        return (HelperState::Unavailable, 0);
    };
    (site_capability(root, &health), pid)
}

#[cfg(any(target_os = "macos", test))]
fn site_capability(root: &Path, health: &serde_json::Value) -> HelperState {
    // Early v51 daemons cannot identify the owner of a hosts block or
    // report partial changes. Only the site client requires this revision.
    if health["version"] != 51 || health["siteNetworkRevision"] != 2 {
        return HelperState::Outdated;
    }
    let hash = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
    if health["siteRoot"] != hash {
        return HelperState::OtherRoot;
    }
    HelperState::Ready
}

#[cfg(not(target_os = "macos"))]
fn check_helper(_: &Path) -> (HelperState, u32) {
    (HelperState::Unavailable, 0)
}

impl HelperState {
    fn require(self, pid: u32) -> Result<u32> {
        match self {
            Self::Ready => Ok(pid),
            Self::Outdated => Err(failure("Update FlyEnv Helper to use site network settings")),
            Self::OtherRoot => Err(failure(
                "FlyEnv Helper is registered to another data directory",
            )),
            Self::Unavailable => Err(failure(
                "FlyEnv Helper authorization or connection unavailable",
            )),
        }
    }
}

pub(super) fn authorized(root: &Path) -> Result<u32> {
    let (helper, pid) = check_helper(root);
    helper.require(pid)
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
    hosts_receipt: Option<String>,
    unsaved: Option<(Options, String)>,
    last: Option<(u32, BTreeSet<String>, Options)>,
    error: Option<String>,
    closed: bool,
}
impl State {
    fn install_helper(&mut self, root: &Path) -> Result<()> {
        #[cfg(target_os = "macos")]
        flyenv_platform::elevation::install_helper(root)?;
        let start = std::time::Instant::now();
        while let Err(err) = authorized(root) {
            if start.elapsed() >= std::time::Duration::from_secs(5) {
                return Err(err);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        self.last = None;
        self.error = None;
        Ok(())
    }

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
#[serde(rename_all = "camelCase")]
struct Reply {
    running: bool,
    port: u16,
    installed: BTreeSet<String>,
    conflicts: BTreeSet<String>,
    warning: String,
    failure: String,
    dns_applied: bool,
    hosts_applied: bool,
    hosts_receipt: String,
}
impl Reply {
    fn effective(&self, old: Options, requested: Options) -> Options {
        if self.failure.is_empty() {
            return requested;
        }
        let changed_ipv6 = (self.dns_applied && requested.enabled)
            || (self.hosts_applied && requested.write_hosts);
        Options {
            enabled: if self.dns_applied {
                requested.enabled
            } else {
                old.enabled
            },
            write_hosts: if self.hosts_applied {
                requested.write_hosts
            } else {
                old.write_hosts
            },
            ipv6: if changed_ipv6 {
                requested.ipv6
            } else {
                old.ipv6
            },
        }
    }

    fn check(&self) -> Result<()> {
        if !self.failure.is_empty() {
            return Err(failure(
                format!("{}\n{}", self.failure, self.warning).trim(),
            ));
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
    previous_hosts: Option<&str>,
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
        #[serde(skip_serializing_if = "Option::is_none")]
        previous_hosts: Option<&'a str>,
        root: &'a Path,
        write_hosts: bool,
    }
    let request = Network {
        clear_hosts: clear,
        enabled: options.enabled,
        inspect,
        ipv6: options.ipv6,
        names,
        previous_hosts,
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
fn dispatch(
    _: &Path,
    _: u32,
    _: &BTreeSet<String>,
    _: Options,
    _: bool,
    _: bool,
    _: Option<&str>,
) -> Result<Reply> {
    Err(failure("Site DNS requires macOS"))
}

#[cfg(target_os = "macos")]
mod certificate;

impl Controller {
    // A separate one-shot writer has just committed the exact preview.
    // Never leave an obsolete receipt attached to a later automatic clear.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn manual_commit(
        &self,
        action: crate::writer::Action,
        entries: Option<&str>,
        replacement: Option<&str>,
    ) -> Result<()> {
        use crate::writer::Action;
        let mut state = lock(&self.0)?;
        if state.cleanup == Some(true) {
            state.hosts_receipt = match action {
                Action::Sync => entries.filter(|s| !s.is_empty()).map(|s| {
                    format!(
                        "{:x}",
                        Sha256::digest(crate::system_hosts::managed_block(s))
                    )
                }),
                Action::Clear => None,
                Action::Replace => state.hosts_receipt.take().filter(|receipt| {
                    crate::system_hosts::matches_block(replacement.unwrap_or_default(), receipt)
                }),
            };
        }
        Ok(())
    }

    fn status_locked(&self, sites: &Sites, state: &State) -> Result<Status> {
        let root = sites.application_root();
        let options = state.options(root)?;
        let names = sites.dns_names()?;
        let domains = suffixes(&names);
        let mut error = state.error.clone();
        let (helper, pid) = check_helper(root);
        let available = helper == HelperState::Ready;
        let r = helper
            .require(pid)
            .and_then(|pid| dispatch(root, pid, &names, options, true, false, None))
            .unwrap_or_else(|e| {
                if available || options.enabled || options.write_hosts {
                    error = Some(e.message)
                }
                Reply {
                    port: 1053,
                    ..Default::default()
                }
            });
        if !r.failure.is_empty() {
            error = Some(r.failure)
        }
        if let Some((_, warning)) = &state.unsaved {
            error = Some(match error {
                Some(err) => format!("{err}\n{warning}"),
                None => warning.clone(),
            });
        }
        let stamp = serde_json::to_vec(&(
            options,
            &names,
            helper,
            pid,
            r.running,
            &r.installed,
            &r.conflicts,
        ))
        .map_err(failure)?;
        Ok(Status {
            options,
            available,
            helper,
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
        let before = self.status_locked(sites, &state)?;
        if args
            .revision
            .as_ref()
            .is_some_and(|rev| *rev != before.revision)
        {
            return Err(failure("Site DNS changed. Refresh and retry."));
        }
        if before.available {
            if args.revision.is_none() {
                self.apply(sites, &mut state, before.options, false, true)?;
                return self.status_locked(sites, &state);
            }
            return Ok(before);
        }
        let names = sites.dns_names()?;
        let root = sites.application_root();
        state.install_helper(root)?;
        if args.revision.is_some() {
            // Preserve the pre-authorization switches, including the disabled
            // state of a previously unbound directory. Never publish here.
            if !root.join(FILE).try_exists()? {
                state.persist(root, before.options);
            }
            let after = self.status_locked(sites, &state)?;
            if !after.available || after.options != before.options || sites.dns_names()? != names {
                return Err(failure("Site DNS changed. Refresh and retry."));
            }
            return Ok(after);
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
        // A prior process can leave routes owned by this same binding.
        // Honor an explicit cleanup even if both saved switches are off.
        if before.running || !before.installed.is_empty() {
            state.cleanup.get_or_insert(false);
        }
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
        let rows = sites.registration_rows()?;
        let names = crate::store::registration_names(&rows);
        let old = state.options(root)?;
        let mut warning = None;
        let clear = clear || (!options.write_hosts && state.cleanup == Some(true));
        // Share one snapshot, including on a DNS cache hit. This operation is
        // private and best-effort. Never re-enter the network lock for IPv6.
        let save_mappings = || {
            if let Err(err) = sites.save_mappings(&rows, options.ipv6) {
                eprintln!("Could not update app.hosts.txt ({})", err.code);
            }
        };
        if !clear {
            save_mappings();
        }
        if options.enabled || options.write_hosts || old.enabled || clear || state.cleanup.is_some()
        {
            let pid = authorized(root)?;
            if !persist
                && !clear
                && state
                    .last
                    .as_ref()
                    .is_some_and(|(p, n, o)| *p == pid && n == &names && *o == options)
            {
                return Ok(());
            }
            state.cleanup = Some(options.write_hosts || clear);
            state.last = None;
            let result = dispatch(
                root,
                pid,
                &names,
                options,
                false,
                clear,
                state.hosts_receipt.as_deref(),
            )?;
            if result.hosts_applied && (options.write_hosts || clear) {
                if clear {
                    save_mappings();
                }
                state.hosts_receipt =
                    (!result.hosts_receipt.is_empty()).then(|| result.hosts_receipt.clone());
                state.cleanup = Some(options.write_hosts);
            }
            if let Err(err) = result.check() {
                let effective = result.effective(old, options);
                if persist && effective != old {
                    state.persist(root, effective);
                }
                return Err(err);
            }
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
        self.refresh_locked(sites, &mut state)
    }
    fn refresh_locked(&self, sites: &Sites, state: &mut State) -> Result<()> {
        if state.closed {
            return Err(failure("Closing"));
        }
        let options = state.options(sites.application_root())?;
        let result = self.apply(sites, state, options, false, false);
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
            state.hosts_receipt.as_deref(),
        )?;
        result.check()?;
        state.cleanup = None;
        state.hosts_receipt = None;
        state.last = None;
        if !result.warning.is_empty() {
            return Err(failure(result.warning));
        }
        Ok(())
    }
}

pub fn site_startup_required(root: &Path) -> bool {
    root.join("hosts/host.json").is_file() || read(root).is_ok_and(|o| o.enabled || o.write_hosts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_preview_precedes_publication_but_follows_successful_removal() {
        use std::fs;
        let home = tempfile::tempdir().unwrap();
        let sites = Sites::open(home.path()).unwrap();
        let path = home.path().join("app.hosts.txt");
        let registry = home.path().join("hosts/host.json");
        fs::write(registry, r#"[{"id":1,"name":"one.test"}]"#).unwrap();
        fs::write(&path, "previous").unwrap();
        let mut state = State::default();
        let mut options = Options::default();
        // This temporary directory is never enrolled in the system Helper.
        let apply = |state: &mut State, options, clear| {
            sites.dns.apply(&sites, state, options, clear, false)
        };
        assert!(apply(&mut state, options, true).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "previous");
        options.write_hosts = true;
        assert!(apply(&mut state, options, false).is_err());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "127.0.0.1     one.test\n::1     one.test"
        );
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        let err = apply(&mut state, options, false).unwrap_err();
        assert_eq!(err.code, "siteNetwork");
        assert!(path.is_dir());
    }

    #[test]
    fn a_partial_receipt_capable_helper_is_required_only_for_sites() {
        let root = Path::new("/private/tmp/registered");
        let mut health = serde_json::json!({
            "version": 50,
            "siteRoot": format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes())),
        });
        assert!(site_capability(root, &health) == HelperState::Outdated);
        health["version"] = 51.into();
        assert!(site_capability(root, &health) == HelperState::Outdated);
        health["siteNetworkRevision"] = 2.into();
        assert!(site_capability(root, &health) == HelperState::Ready);
        assert!(site_capability(Path::new("/another"), &health) == HelperState::OtherRoot);
    }

    #[test]
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn manual_hosts_edits_retain_only_the_corresponding_receipt() {
        use crate::writer::Action;
        let dns = Controller::default();
        let entries = "127.0.0.1     new.test";
        let block = crate::system_hosts::managed_block(entries);
        let receipt = || lock(&dns.0).unwrap().hosts_receipt.clone();
        dns.manual_commit(Action::Sync, Some(entries), None)
            .unwrap();
        assert!(receipt().is_none());
        lock(&dns.0).unwrap().cleanup = Some(true);
        dns.manual_commit(Action::Sync, Some(entries), None)
            .unwrap();
        let expected = format!("{:x}", Sha256::digest(&block));
        assert_eq!(receipt().as_deref(), Some(expected.as_str()));
        let note = format!("\u{feff}# example #X-HOSTS-BEGIN# here\r\n{block}\r\n# tail");
        dns.manual_commit(Action::Replace, None, Some(&note))
            .unwrap();
        assert_eq!(receipt().as_deref(), Some(expected.as_str()));
        for edited in [
            note.replace("new.", "external."),
            format!("{note}\n{block}"),
            String::new(),
        ] {
            dns.manual_commit(Action::Sync, Some(entries), None)
                .unwrap();
            dns.manual_commit(Action::Replace, None, Some(&edited))
                .unwrap();
            assert!(receipt().is_none());
        }
        dns.manual_commit(Action::Sync, Some(entries), None)
            .unwrap();
        dns.manual_commit(Action::Clear, None, None).unwrap();
        assert!(receipt().is_none());
    }
    #[test]
    fn independent_network_operations_keep_the_effective_switches() {
        let both = Options {
            enabled: true,
            write_hosts: true,
            ipv6: true,
        };
        let off = Options {
            enabled: false,
            write_hosts: false,
            ipv6: false,
        };
        let mut partial = Reply {
            failure: "resolver conflict".into(),
            hosts_applied: true,
            ..Default::default()
        };
        let effective = partial.effective(off, both);
        assert!(effective.write_hosts && !effective.enabled && effective.ipv6);
        let effective = partial.effective(both, off);
        assert!(!effective.write_hosts && effective.enabled && effective.ipv6);
        partial.hosts_applied = false;
        partial.dns_applied = true;
        let effective = partial.effective(off, both);
        assert!(!effective.write_hosts && effective.enabled && effective.ipv6);
        let effective = partial.effective(both, off);
        assert!(effective.write_hosts && !effective.enabled && effective.ipv6);
        partial.dns_applied = false;
        assert!(partial.effective(off, both) == off);
        partial.failure.clear();
        assert!(partial.effective(off, both) == both);
    }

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
