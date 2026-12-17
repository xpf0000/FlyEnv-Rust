//! Application-owned package-manager discovery, independent of any one scan permit.
use crate::{command::Cancellation, scan::ScanPermit};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
struct SearchPaths {
    path: Vec<PathBuf>,
    prefixes: Vec<PathBuf>,
    cellar: Option<PathBuf>,
}

impl SearchPaths {
    fn system() -> Self {
        #[cfg(unix)]
        {
            use std::env;
            let mut prefixes: Vec<PathBuf> = [
                "/usr/local",
                "/usr/local/Homebrew",
                "/opt/homebrew",
                "/opt/nanobrew",
                "/opt/nanobrew/prefix",
            ]
            .into_iter()
            .map(Into::into)
            .collect();
            if cfg!(target_os = "linux") {
                prefixes.push("/home/linuxbrew/.linuxbrew".into());
            }
            if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
                prefixes.push(home.join(".nanobrew"));
                if cfg!(target_os = "linux") {
                    prefixes.push(home.join(".linuxbrew"));
                }
            }
            prefixes.extend(env::var_os("HOMEBREW_PREFIX").map(PathBuf::from));
            Self {
                #[cfg(target_os = "macos")]
                path: crate::macos_login::homebrew_path().to_vec(),
                #[cfg(not(target_os = "macos"))]
                path: env::var_os("PATH")
                    .map(|v| env::split_paths(&v).collect())
                    .unwrap_or_default(),
                prefixes,
                cellar: env::var_os("HOMEBREW_CELLAR").map(PathBuf::from),
            }
        }
        #[cfg(not(unix))]
        Self {
            path: vec![],
            prefixes: vec![],
            cellar: None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct FileId {
    path: PathBuf,
    executable: bool,
    size: u64,
    modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    unix: (u64, u64, i64, i64),
}
fn file_id(path: &Path) -> Option<FileId> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    #[cfg(unix)]
    let executable = {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    };
    #[cfg(not(unix))]
    let executable = true;
    Some(FileId {
        executable,
        path: path.canonicalize().ok()?,
        size: meta.len(),
        modified: meta.modified().ok(),
        #[cfg(unix)]
        unix: {
            use std::os::unix::fs::MetadataExt;
            (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
        },
    })
}

#[derive(Debug, PartialEq, Eq)]
struct Manager {
    bin: FileId,
    #[cfg(target_os = "macos")]
    entry: PathBuf,
    brew_script: Option<FileId>,
    shellenv_script: Option<FileId>,
}

#[derive(Debug, PartialEq, Eq)]
struct Inputs {
    paths: SearchPaths,
    managers: Vec<Manager>,
    inferred: BTreeSet<PathBuf>,
}
impl Inputs {
    fn read(paths: SearchPaths) -> Self {
        let mut inferred: BTreeSet<_> = paths.prefixes.iter().map(|p| p.join("Cellar")).collect();
        inferred.extend(paths.cellar.iter().cloned());
        let mut managers = Vec::new();
        let mut seen = BTreeSet::new();
        let extra_dirs = paths.prefixes.iter().map(|p| p.join("bin"));
        #[cfg(target_os = "macos")]
        let dirs = paths.path.iter().cloned().chain(extra_dirs);
        #[cfg(not(target_os = "macos"))]
        let dirs: BTreeSet<_> = extra_dirs.chain(paths.path.iter().cloned()).collect();
        for dir in dirs {
            for name in ["brew", "nanobrew", "nb"] {
                if name == "nb" && !dir.ends_with("nanobrew/bin") && !dir.ends_with(".nanobrew/bin")
                {
                    continue;
                }
                let entry = dir.join(name);
                let Some(bin) = file_id(&entry).filter(|id| id.executable) else {
                    continue;
                };
                for prefix in [dir.parent(), bin.path.parent().and_then(Path::parent)]
                    .into_iter()
                    .flatten()
                {
                    inferred.insert(prefix.join("Cellar"));
                    if prefix.ends_with("Homebrew")
                        && let Some(base) = prefix.parent()
                    {
                        inferred.insert(base.join("Cellar"));
                    }
                }
                if !seen.insert(bin.path.clone()) {
                    continue;
                }
                let lib = bin
                    .path
                    .parent()
                    .and_then(Path::parent)
                    .map(|p| p.join("Library/Homebrew"));
                let brew_script = lib.as_ref().and_then(|p| file_id(&p.join("brew.sh")));
                let shellenv_script = lib
                    .as_ref()
                    .and_then(|p| file_id(&p.join("cmd/shellenv.sh")));
                managers.push(Manager {
                    bin,
                    #[cfg(target_os = "macos")]
                    entry,
                    brew_script,
                    shellenv_script,
                });
            }
        }
        Self {
            paths,
            managers,
            inferred,
        }
    }
}

fn shellenv_cellars(output: &[u8]) -> Option<[PathBuf; 2]> {
    let text = std::str::from_utf8(output).ok()?;
    let literal = |key: &str| {
        let prefix = format!("export {key}=");
        let mut lines = text.lines().filter_map(|l| l.strip_prefix(&prefix));
        let value = lines.next()?.strip_prefix('"')?.strip_suffix("\";")?;
        let path = Path::new(value);
        (lines.next().is_none()
            && path.is_absolute()
            && !value
                .chars()
                .any(|c| c.is_control() || matches!(c, '$' | '\\' | '`' | '"')))
        .then(|| path.to_owned())
    };
    Some([
        literal("HOMEBREW_CELLAR")?,
        literal("HOMEBREW_PREFIX")?.join("Cellar"),
    ])
}

struct ManagerRoots {
    roots: BTreeSet<PathBuf>,
    complete: bool,
    has_cellar: bool,
}

fn homebrew_roots(manager: &Manager, deadline: Instant) -> io::Result<ManagerRoots> {
    let mut roots = BTreeSet::new();
    // The link's location can determine the prefix Homebrew reports.
    #[cfg(target_os = "macos")]
    let executable = &manager.entry;
    #[cfg(not(target_os = "macos"))]
    let executable = &manager.bin.path;
    let run = |args: &[&str]| -> io::Result<Option<Vec<u8>>> {
        crate::command::check_active()?;
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            return Ok(None);
        };
        let output = crate::command::command_output_checked(
            std::process::Command::new(executable).args(args),
            left,
            crate::command::check_active,
        );
        crate::command::check_active()?;
        Ok(output.ok().filter(|o| o.status.success()).map(|o| o.stdout))
    };
    if manager.bin.path.ends_with("bin/brew")
        && manager.brew_script.is_some()
        && manager.shellenv_script.is_some()
        && let Some(text) = run(&["shellenv", "bash"])?
        && let Some(dirs) = shellenv_cellars(&text)
    {
        roots.extend(dirs);
        return Ok(ManagerRoots {
            roots,
            complete: true,
            has_cellar: true,
        });
    }
    let mut complete = true;
    let mut has_cellar = false;
    for arg in ["--cellar", "--prefix"] {
        let mut valid = false;
        if let Some(text) = run(&[arg])? {
            for line in String::from_utf8_lossy(&text).lines() {
                let dir = Path::new(line.trim());
                if dir.is_absolute() {
                    valid = true;
                    roots.insert(if arg == "--prefix" {
                        dir.join("Cellar")
                    } else {
                        dir.into()
                    });
                }
            }
        }
        complete &= valid;
        if arg == "--cellar" {
            has_cellar = valid;
        }
    }
    Ok(ManagerRoots {
        roots,
        complete,
        has_cellar,
    })
}

// Directory contents change on every package install. Only the binding of the root
// itself participates in environment identity, including a missing path becoming real.
#[derive(Clone, PartialEq, Eq)]
struct Location {
    path: PathBuf,
    canonical: Option<PathBuf>,
    #[cfg(unix)]
    identity: Option<(u64, u64)>,
}
impl Location {
    fn read(path: &Path) -> Self {
        let meta = fs::metadata(path).ok().filter(|m| m.is_dir());
        Self {
            path: path.into(),
            canonical: meta.as_ref().and_then(|_| path.canonicalize().ok()),
            #[cfg(unix)]
            identity: meta.map(|m| {
                use std::os::unix::fs::MetadataExt;
                (m.dev(), m.ino())
            }),
        }
    }
}
struct Snapshot {
    retry_at: Option<Instant>,
    locations: Vec<Location>,
    roots: Arc<[PathBuf]>,
    managers_with_cellar: Arc<[PathBuf]>,
}
impl Snapshot {
    fn from_paths<'a>(
        paths: impl Iterator<Item = &'a Path>,
        retry_at: Option<Instant>,
        managers_with_cellar: Arc<[PathBuf]>,
    ) -> Self {
        let locations: Vec<_> = paths.map(Location::read).collect();
        let roots: BTreeSet<_> = locations
            .iter()
            .filter_map(|d| d.canonical.as_ref())
            .collect();
        let roots = roots.into_iter().cloned().collect();
        Self {
            managers_with_cellar,
            locations,
            roots,
            retry_at,
        }
    }
    fn rebound(&self) -> Option<Self> {
        self.locations
            .iter()
            .any(|loc| *loc != Location::read(&loc.path))
            .then(|| {
                Self::from_paths(
                    self.locations.iter().map(|loc| loc.path.as_path()),
                    self.retry_at,
                    Arc::clone(&self.managers_with_cellar),
                )
            })
    }
}
fn detect(inputs: &Inputs, deadline: Instant) -> io::Result<Snapshot> {
    let mut dirs = inputs.inferred.clone();
    let mut complete = true;
    let mut managers_with_cellar = Vec::new();
    for (index, manager) in inputs.managers.iter().enumerate() {
        // A slow installation must leave time for another independent manager.
        let now = Instant::now();
        let remaining_managers = (inputs.managers.len() - index).min(u32::MAX as usize) as u32;
        let limit = now + deadline.saturating_duration_since(now) / remaining_managers;
        let result = homebrew_roots(manager, limit)?;
        if result.has_cellar {
            managers_with_cellar.push(manager.bin.path.clone());
        }
        dirs.extend(result.roots);
        complete &= result.complete;
    }
    Ok(Snapshot::from_paths(
        dirs.iter().map(PathBuf::as_path),
        (!complete).then(|| Instant::now() + Duration::from_secs(2)),
        managers_with_cellar.into(),
    ))
}

#[derive(Default)]
struct State {
    revision: u64,
    inputs: Option<Arc<Inputs>>,
    value: Option<Arc<Snapshot>>,
    error: Option<(io::ErrorKind, String)>,
    active: Option<Cancellation>,
    refreshing_paths: Option<Cancellation>,
    refresh_paths: bool,
    explicit: bool,
    started: bool,
    requested: bool,
    closed: bool,
}
impl State {
    fn invalidate(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.value = None;
        self.error = None;
        if let Some(active) = &self.active {
            active.cancel();
            self.requested = true;
        }
    }
}
struct Shared {
    paths: Box<dyn Fn() -> SearchPaths + Send + Sync>,
    load_paths: Option<fn(bool)>,
    state: Mutex<State>,
    changed: Condvar,
}
impl Shared {
    fn observe(&self) -> u64 {
        loop {
            let (revision, snapshot) = {
                let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                if state.closed {
                    return state.revision;
                }
                (state.revision, state.value.as_ref().map(Arc::clone))
            };
            let inputs = Inputs::read((self.paths)());
            let retry = snapshot
                .as_ref()
                .is_some_and(|s| s.retry_at.is_some_and(|t| Instant::now() >= t));
            let rebound = snapshot.and_then(|s| s.rebound());
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.revision != revision {
                continue;
            }
            if state.inputs.as_deref() != Some(&inputs) || retry {
                state.invalidate();
                state.inputs = Some(Arc::new(inputs));
                self.changed.notify_all();
            } else if let Some(value) = rebound {
                // The manager already told us which paths to follow. A new, removed
                // or relinked directory changes list membership, not that answer.
                state.revision = state.revision.wrapping_add(1);
                state.value = Some(Arc::new(value));
                self.changed.notify_all();
            }
            return state.revision;
        }
    }
    fn worker(&self) {
        loop {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            while !state.requested && !state.closed {
                state = self.changed.wait(state).unwrap_or_else(|e| e.into_inner());
            }
            if state.closed {
                state.started = false;
                self.changed.notify_all();
                return;
            }
            state.requested = false;
            let refresh = std::mem::take(&mut state.refresh_paths);
            if let Some(load) = self.load_paths {
                let token = Cancellation::default();
                state.refreshing_paths = Some(token.clone());
                drop(state);
                token.run(|| load(refresh));
                state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                state.refreshing_paths = None;
            }
            drop(state);
            self.observe();
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed || state.value.is_some() || state.refresh_paths {
                continue;
            }
            let Some(inputs) = state.inputs.as_ref().map(Arc::clone) else {
                continue;
            };
            let revision = state.revision;
            let token = Cancellation::default();
            state.active = Some(token.clone());
            drop(state);
            let result = token.run(|| detect(&inputs, Instant::now() + Duration::from_secs(8)));
            self.observe();
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.active = None;
            if revision == state.revision && !state.closed {
                state.explicit = false;
                match result {
                    Ok(value) => {
                        state.value = Some(Arc::new(value));
                        state.error = None;
                    }
                    Err(error) => state.error = Some((error.kind(), error.to_string())),
                }
            }
            self.changed.notify_all();
        }
    }
    fn request(self: &Arc<Self>) -> io::Result<()> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.closed {
            return Err(closed());
        }
        if !state.started {
            let shared = Arc::clone(self);
            std::thread::Builder::new()
                .name("discovery-environment".into())
                .spawn(move || shared.worker())?;
            state.started = true;
        }
        if state.active.is_none() && state.refreshing_paths.is_none() && state.value.is_none() {
            state.requested = true;
            state.error = None;
            self.changed.notify_all();
        }
        Ok(())
    }
}

fn closed() -> io::Error {
    io::Error::new(io::ErrorKind::Interrupted, "Discovery environment closed")
}

pub struct DiscoveryEnvironment {
    shared: Arc<Shared>,
}
impl Default for DiscoveryEnvironment {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        let load = Some(crate::macos_login::prepare_homebrew_path as fn(bool));
        #[cfg(not(target_os = "macos"))]
        let load = None;
        Self::with_paths(SearchPaths::system, load)
    }
}
impl DiscoveryEnvironment {
    fn with_paths(
        paths: impl Fn() -> SearchPaths + Send + Sync + 'static,
        load: Option<fn(bool)>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                paths: Box::new(paths),
                load_paths: load,
                state: Default::default(),
                changed: Default::default(),
            }),
        }
    }
    pub fn prewarm(&self) {
        if self.shared.request().is_err() {
            eprintln!("Version discovery environment prewarm unavailable");
        }
    }
    pub fn current_generation(&self) -> u64 {
        self.shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .revision
    }
    pub fn generation(&self) -> u64 {
        self.shared.observe()
    }
    /// Join any explicit redetection already in progress.
    pub fn redetect(&self) -> io::Result<()> {
        crate::command::check_active()?;
        {
            let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed {
                return Err(closed());
            }
            if !state.explicit {
                state.invalidate();
                state.explicit = true;
                state.requested = true;
                state.refresh_paths = true;
                self.shared.changed.notify_all();
            }
        }
        self.wait_ready()
    }
    pub fn invalidate(&self) {
        self.shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .invalidate();
        self.shared.changed.notify_all();
    }
    fn wait(&self, check: impl Fn() -> io::Result<()>) -> io::Result<Arc<Snapshot>> {
        check()?;
        self.shared.request()?;
        let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            check()?;
            if state.closed {
                return Err(closed());
            }
            if let Some(value) = &state.value {
                return Ok(Arc::clone(value));
            }
            if let Some((kind, message)) = &state.error {
                return Err(io::Error::new(*kind, message.clone()));
            }
            if state.active.is_none() && state.refreshing_paths.is_none() && !state.requested {
                state.requested = true;
                self.shared.changed.notify_all();
            }
            state = self
                .shared
                .changed
                .wait_timeout(state, Duration::from_millis(25))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
    pub fn wait_ready(&self) -> io::Result<()> {
        let deadline = crate::scan::deadline();
        crate::scan::check_deadline(deadline)?;
        self.shared.observe();
        let snapshot = self.wait(|| crate::scan::check_deadline(deadline))?;
        if snapshot.retry_at.is_some() {
            return Err(io::Error::other(
                "Some package-manager locations could not be detected",
            ));
        }
        Ok(())
    }
    /// Report the exact selected manager's result even when an independent probe failed.
    pub fn brew_has_cellar(&self, bin: &Path) -> io::Result<bool> {
        let deadline = crate::scan::deadline();
        self.shared.observe();
        let snapshot = self.wait(|| crate::scan::check_deadline(deadline))?;
        Ok(bin
            .canonicalize()
            .is_ok_and(|path| snapshot.managers_with_cellar.contains(&path)))
    }
    pub fn roots(&self, permit: &ScanPermit<'_>) -> io::Result<Arc<[PathBuf]>> {
        permit.check()?;
        self.shared.observe();
        self.roots_after_observation(permit)
    }
    /// The registry has already checked filesystem identities for this query batch.
    pub fn roots_after_observation(&self, permit: &ScanPermit<'_>) -> io::Result<Arc<[PathBuf]>> {
        self.wait(|| permit.check()).map(|s| Arc::clone(&s.roots))
    }
    pub fn close(&self) {
        let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.closed {
            return;
        }
        state.closed = true;
        if let Some(active) = &state.active {
            active.cancel();
        }
        if let Some(active) = &state.refreshing_paths {
            active.cancel();
        }
        self.shared.changed.notify_all();
        // Supervised children terminate promptly. A blocked filesystem syscall
        // remains owned by the worker until the kernel returns.
        let _ = self
            .shared
            .changed
            .wait_timeout_while(state, Duration::from_secs(3), |s| s.started);
    }
}
impl Drop for DiscoveryEnvironment {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(all(test, unix))]
#[path = "discovery_env_tests.rs"]
mod tests;
