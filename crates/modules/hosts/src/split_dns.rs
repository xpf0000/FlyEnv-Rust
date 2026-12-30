//! One site registration feeds both system mappings and the Helper's loopback zone.
//! Only an explicitly enrolled data root can publish or clear system state.
use crate::Sites;
use flyenv_shared::{Error, Result, lock, preferences};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path, sync::Mutex};

#[cfg(any(target_os = "linux", windows, test))]
mod hosts;
#[cfg(target_os = "linux")]
pub(crate) mod linux;
#[cfg(target_os = "macos")]
mod resolver;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    preferences_error: Option<String>,
    revision: String,
}

fn failure(e: impl ToString) -> Error {
    Error::new("siteNetwork", e)
}
#[cfg(any(target_os = "linux", windows, test))]
pub(super) fn hosts_preferences(root: &Path) -> Result<(bool, bool)> {
    if !root.join(FILE).is_symlink() && !root.join(FILE).try_exists()? {
        return Ok((true, true));
    }
    let options = read(root)?;
    Ok((options.write_hosts, options.ipv6))
}

#[cfg(target_os = "macos")]
fn original_switches(root: &Path) -> Result<(Option<bool>, Option<bool>)> {
    let Some(data) = flyenv_core::user_config::read(root)? else {
        return Ok((None, None));
    };
    let Some(setup) = data.get("setup") else {
        return Ok((None, None));
    };
    let setup = setup
        .as_object()
        .ok_or_else(|| failure("Invalid FlyEnv settings"))?;
    let Some(hosts) = setup.get("hosts") else {
        return Ok((None, None));
    };
    let map = hosts
        .as_object()
        .ok_or_else(|| failure("Invalid FlyEnv Hosts settings"))?;
    let option = |name: &str| {
        map.get(name)
            .map(|v| {
                v.as_bool()
                    .ok_or_else(|| failure("Invalid FlyEnv Hosts preference"))
            })
            .transpose()
    };
    Ok((option("write")?, option("ipv6")?))
}

fn read(root: &Path) -> Result<Options> {
    #[cfg(target_os = "macos")]
    let (write, ipv6) = original_switches(root)?;
    #[cfg(not(target_os = "macos"))]
    let (write, ipv6): (Option<bool>, Option<bool>) = (None, None);
    let path = root.join(FILE);
    if path.is_symlink() {
        return Err(failure("Redirected site DNS preferences"));
    }
    let mut options = if path.try_exists()? {
        flyenv_core::files::checked_private_file(&path, root)?;
        preferences::read(root, FILE).map_err(failure)?
    } else {
        Options {
            write_hosts: write.unwrap_or_else(|| authorized(root).is_ok()),
            ..Default::default()
        }
    };
    if let Some(enabled) = write {
        options.write_hosts = enabled;
    }
    if let Some(enabled) = ipv6 {
        options.ipv6 = enabled;
    }
    Ok(options)
}

fn save_options(root: &Path, options: Options) -> std::result::Result<(), String> {
    #[cfg(target_os = "macos")]
    if flyenv_core::user_config::supports(root) {
        use flyenv_core::user_config::{edit, set};
        edit(root, |doc| {
            set(
                doc,
                &["setup", "hosts", "write"],
                options.write_hosts.into(),
            )?;
            set(doc, &["setup", "hosts", "ipv6"], options.ipv6.into())
        })
        .map_err(|e| e.message)?;
    }
    preferences::write(root, FILE, options).map(|_| ())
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

/// A healthy Helper for another data root must stay read-only. An absent
/// Helper, by contrast, should offer installation on an explicit edit.
#[cfg(target_os = "macos")]
pub(super) fn editor_peer(root: &Path) -> Result<Option<u32>> {
    let (pid, health) = flyenv_platform::helper::Endpoint::system()
        .business_health(&[flyenv_platform::helper::maintenance::VERSION])?;
    Ok(matches!(site_capability(root, &health), HelperState::Ready).then_some(pid))
}

#[cfg(target_os = "linux")]
pub(super) use linux::editor_peer;

pub(super) fn manual_ipv6(sites: &Sites) -> Result<Option<bool>> {
    if let Some((options, _)) = &lock(&sites.dns.0)?.unsaved {
        return Ok(Some(options.ipv6));
    }
    let root = sites.application_root();
    #[cfg(target_os = "macos")]
    if original_switches(root)? != (None, None) {
        return Ok(Some(read(root)?.ipv6));
    }
    if root.join(FILE).try_exists()? || root.join(FILE).is_symlink() {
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
    // The macOS context opens before the desktop has a window to ask in.
    // Only a confirmed pre-dispatch failure, never a write to replay.
    #[cfg(target_os = "macos")]
    startup_failure: Option<Error>,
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
    #[cfg(target_os = "macos")]
    fn remember_unavailable(&mut self, error: &Error) {
        // The transport distinguishes a request it could not deliver from
        // a lost response. Never invite a replay after an uncertain write.
        if error.code == "helperUnavailable" {
            self.startup_failure = Some(error.clone());
        }
    }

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
        self.unsaved = save_options(root, options).err().map(|err| (options, err));
    }

    // Keep the old status field intact for the existing DNS panel and older
    // clients. The toolbar needs the underlying cause to render a warning.
    fn preferences_warning(&self) -> Option<String> {
        self.unsaved
            .as_ref()
            .map(|(_, err)| format!("Network change applied, preferences not saved: {err}"))
    }
}

#[derive(Default)]
pub(crate) struct Controller(Mutex<State>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Publication {
    #[cfg(target_os = "macos")]
    Startup,
    Refresh,
    Configure,
}

#[cfg(target_os = "macos")]
fn startup_hosts(names: &BTreeSet<String>, write_hosts: bool, path: &Path) -> bool {
    // darwin_sites.go publishes only concrete hosts. DNS wildcards, IPs and
    // localhost names alone cannot justify an installation request.
    write_hosts && names.iter().any(|name| resolver::valid_suffix(name)) && path.is_file()
}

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
        if state.cleanup == Some(true) || state.hosts_receipt.is_some() {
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
        let preferences_error = if error.is_none() {
            state.unsaved.as_ref().map(|(_, detail)| detail.clone())
        } else {
            None
        };
        if let Some(warning) = state.preferences_warning() {
            error = Some(match error {
                Some(err) => format!("{err}\n{warning}"),
                None => warning,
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
            preferences_error,
            revision: format!("{:x}", Sha256::digest(stamp)),
        })
    }
    pub(super) fn status(&self, sites: &Sites) -> Result<Status> {
        let state = lock(&self.0)?;
        #[cfg(any(target_os = "linux", windows))]
        return state.hosts_status(sites);
        #[cfg(not(any(target_os = "linux", windows)))]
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
                self.apply(
                    sites,
                    &mut state,
                    before.options,
                    false,
                    Publication::Configure,
                )?;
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
        self.apply(sites, &mut state, options, false, Publication::Configure)?;
        self.status_locked(sites, &state)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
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
        if let Err(err) = self.apply(sites, &mut state, options, clear, Publication::Configure) {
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
        publication: Publication,
    ) -> Result<()> {
        let root = sites.application_root();
        let rows = sites.registration_rows()?;
        let names = crate::store::registration_names(&rows);
        let old = state.options(root)?;
        let persist = publication == Publication::Configure;
        // The original user.json can change while decoding the registration.
        // Passive publication must honor the most recent switch values.
        let options = if !persist && flyenv_core::user_config::supports(root) {
            old
        } else {
            options
        };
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
        #[cfg(target_os = "macos")]
        let (options, startup_pid) = {
            state.startup_failure = None;
            // The missing-file default used by the passive switches describes
            // enrollment. At startup the original write preference defaults
            // to true, even before the Helper is installed.
            let mut options = options;
            let pid = if publication == Publication::Startup
                && startup_hosts(
                    &names,
                    options.write_hosts
                        || (state.unsaved.is_none()
                            && !root.join(FILE).try_exists()?
                            && original_switches(root)?.0.is_none()),
                    crate::system_hosts::system_path(),
                ) {
                options.write_hosts = true;
                let (pid, health) = flyenv_platform::helper::Endpoint::system()
                    .business_health(&[flyenv_platform::helper::maintenance::VERSION])
                    .inspect_err(|error| state.remember_unavailable(error))?;
                Some(site_capability(root, &health).require(pid)?)
            } else {
                None
            };
            (options, pid)
        };
        #[cfg(not(target_os = "macos"))]
        let startup_pid = None::<u32>;
        if options.enabled || options.write_hosts || old.enabled || clear || state.cleanup.is_some()
        {
            let pid = match startup_pid {
                Some(pid) => pid,
                None => authorized(root)?,
            };
            if !persist
                && !clear
                && state
                    .last
                    .as_ref()
                    .is_some_and(|(p, n, o)| *p == pid && n == &names && *o == options)
            {
                return Ok(());
            }
            if state.options(root)? != old {
                return Err(failure("Site DNS changed. Refresh and retry."));
            }
            state.cleanup = Some(options.write_hosts || clear);
            state.last = None;
            let response = dispatch(
                root,
                pid,
                &names,
                options,
                false,
                clear,
                state.hosts_receipt.as_deref(),
            );
            // The checked peer can exit or change before accepting the
            // request. DNS-only and cleanup calls don't own a hosts prompt.
            #[cfg(target_os = "macos")]
            if startup_pid.is_some()
                && let Err(error) = &response
            {
                state.remember_unavailable(error);
            }
            let result = response?;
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
    /// Called only after a confirmed installation. Never enroll a second
    /// time or copy a privileged write request from the renderer.
    #[cfg(not(windows))]
    pub(super) fn after_helper(
        &self,
        sites: &Sites,
        #[cfg(target_os = "macos")] writer: &crate::writer::Writer,
    ) -> Result<bool> {
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        #[cfg(target_os = "linux")]
        {
            let options = state.hosts_options(sites)?;
            return self.sync_linux(sites, &mut state, options, true);
        }
        #[cfg(target_os = "macos")]
        {
            // A healthy instance may be enrolled to a different data root.
            // Never re-enroll it during the post-install callback.
            state.startup_failure = None;
            let root = sites.application_root();
            let (helper, pid) = check_helper(root);
            if helper == HelperState::OtherRoot {
                return Ok(false);
            }
            helper.require(pid)?;
            state.last = None;
            let previous = state.hosts_receipt.clone();
            drop(state);
            // host.siteNetwork also reconciles resolvers. After installation
            // publish only the hosts block, using the exact v51 file receipt.
            let rows = sites.registration_rows()?;
            let options = lock(&self.0)?.options(root)?;
            let preview = || {
                if let Err(error) = sites.save_mappings(&rows, options.ipv6) {
                    eprintln!("Could not update app.hosts.txt ({})", error.code);
                }
            };
            if options.write_hosts {
                preview();
            }
            if lock(&self.0)?.options(root)? != options {
                return Err(failure("Site DNS changed. Refresh and retry."));
            }
            writer.after_install(sites, options.write_hosts, previous.as_deref())?;
            if !options.write_hosts {
                preview();
            }
            Ok(true)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        Ok(false)
    }

    #[cfg(target_os = "macos")]
    pub(super) fn startup(&self, sites: &Sites) -> Result<()> {
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        let options = state.options(sites.application_root())?;
        let result = self.apply(sites, &mut state, options, false, Publication::Startup);
        if let Err(error) = &result
            && state.startup_failure.is_none()
        {
            state.error = Some(error.message.clone());
        }
        result
    }

    #[cfg(target_os = "macos")]
    pub(super) fn take_startup_result(&self) -> Result<bool> {
        let mut state = lock(&self.0)?;
        if state.closed {
            return Err(failure("Closing"));
        }
        match state.startup_failure.take() {
            Some(error) => Err(error),
            None => Ok(true),
        }
    }

    pub(crate) fn refresh(&self, sites: &Sites) -> Result<()> {
        let mut state = lock(&self.0)?;
        self.refresh_locked(sites, &mut state)
    }
    fn refresh_locked(&self, sites: &Sites, state: &mut State) -> Result<()> {
        if state.closed {
            return Err(failure("Closing"));
        }
        #[cfg(target_os = "linux")]
        {
            let options = state.hosts_options(sites)?;
            if self.sync_linux(sites, state, options, true)? {
                return Ok(());
            }
        }
        let options = state.options(sites.application_root())?;
        let result = self.apply(sites, state, options, false, Publication::Refresh);
        if let Err(err) = &result {
            state.error = Some(err.message.clone());
            state.last = None;
        }
        result
    }
    pub(super) fn shutdown(&self, sites: &Sites) -> Result<()> {
        let mut state = lock(&self.0)?;
        state.closed = true;
        #[cfg(target_os = "linux")]
        self.clear_linux(sites, &mut state)?;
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
    crate::registry_path(root).is_ok_and(|p| p.is_file())
        || read(root).is_ok_and(|o| o.enabled || o.write_hosts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn startup_installs_only_for_concrete_hosts_and_consumes_the_failure_once() {
        use serde_json::json;
        let mut rows = vec![
            json!({"name":"localhost","alias":"example.localhost ::1 127.0.0.1 192.0.2.1 *.test"}),
            json!({"name":"pending.test","legacyReview":true}),
        ];
        let names = crate::store::registration_names;
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("hosts");
        std::fs::write(&file, "127.0.0.1 localhost\n").unwrap();
        assert!(!startup_hosts(&names(&[]), true, &file));
        assert!(!startup_hosts(&names(&rows), true, &file));
        rows.push(json!({"name":"localhost","type":"tomcat","alias":"one.test"}));
        assert!(startup_hosts(&names(&rows), true, &file));
        assert!(!startup_hosts(&names(&rows), false, &file));
        std::fs::remove_file(&file).unwrap();
        assert!(!startup_hosts(&names(&rows), true, &file));
        assert!(!file.exists());

        let controller = Controller::default();
        for cause in [
            "helper_key_missing",
            "helper_pipe_unreachable",
            "helper_health_invalid",
            "helper_signature_invalid",
        ] {
            lock(&controller.0).unwrap().remember_unavailable(
                &Error::new("helperUnavailable", "offline").with_cause_code(cause),
            );
            let error = controller.take_startup_result().unwrap_err();
            assert_eq!(error.code, "helperUnavailable");
            assert_eq!(error.cause_code, Some(cause));
            assert!(controller.take_startup_result().unwrap());
        }
        for code in [
            "helperUncertain",
            "helperRejected",
            "siteNetwork",
            "helper_acl_invalid",
        ] {
            lock(&controller.0)
                .unwrap()
                .remember_unavailable(&Error::new(code, "no replay"));
            assert!(controller.take_startup_result().unwrap());
        }
        lock(&controller.0).unwrap().closed = true;
        assert!(controller.take_startup_result().is_err());
    }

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
            sites
                .dns
                .apply(&sites, state, options, clear, Publication::Refresh)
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
