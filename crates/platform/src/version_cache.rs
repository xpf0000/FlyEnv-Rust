//! Version probe results for one application data root. List membership is always
//! established by discovery. Only successful module-validated values are stored.
use flyenv_shared::managed::ManagedDirectory;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, OnceLock, mpsc},
    thread,
    time::{Duration, SystemTime},
};

const DEBOUNCE: Duration = Duration::from_secs(2);

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    size: u64,
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    #[cfg(windows)]
    windows_identity: (u32, u32, u32),
}

#[cfg(any(windows, target_os = "macos"))]
type Observed = BTreeMap<PathBuf, Fingerprint>;

#[cfg(any(windows, target_os = "macos"))]
thread_local! {
    static OBSERVED: std::cell::RefCell<Option<Observed>> = const { std::cell::RefCell::new(None) };
}

/// Collect the first identity seen for each file on the synchronous scan
/// thread, including cache hits and separately verified companion programs.
/// Never re-stat an earlier row after a later probe or outside the scan budget.
#[cfg(any(windows, target_os = "macos"))]
pub fn observe_scan<T>(scan: impl FnOnce() -> T) -> (T, Observed) {
    struct Restore(Option<Observed>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OBSERVED.replace(self.0.take());
        }
    }
    let _restore = Restore(OBSERVED.replace(Some(Observed::new())));
    let result = scan();
    (result, OBSERVED.take().unwrap_or_default())
}

impl Fingerprint {
    pub fn read(path: &Path) -> io::Result<Self> {
        #[cfg(windows)]
        let file = File::open(path)?;
        #[cfg(windows)]
        let meta = file.metadata()?;
        #[cfg(not(windows))]
        let meta = fs::metadata(path)?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "expected executable file",
            ));
        }
        let identity = Self {
            size: meta.len(),
            modified: meta.modified()?,
            #[cfg(unix)]
            identity: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
            },
            #[cfg(windows)]
            windows_identity: {
                use std::os::windows::io::AsRawHandle;
                use windows_sys::Win32::Storage::FileSystem::{
                    BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
                };
                let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
                // SAFETY: file remains open and info is writable for the entire OS call.
                if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) }
                    == 0
                {
                    return Err(io::Error::last_os_error());
                }
                // SAFETY: successful call initialized the output structure.
                let info = unsafe { info.assume_init() };
                (
                    info.dwVolumeSerialNumber,
                    info.nFileIndexHigh,
                    info.nFileIndexLow,
                )
            },
        };
        #[cfg(any(windows, target_os = "macos"))]
        OBSERVED.with_borrow_mut(|scope| {
            if let Some(files) = scope
                && !files.contains_key(path)
            {
                files.insert(path.to_owned(), identity.to_owned());
            }
        });
        Ok(identity)
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
struct Key {
    path: PathBuf,
    rule: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    key: Key,
    fingerprint: Fingerprint,
    value: serde_json::Value,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    schema_version: u32,
    entries: Vec<Arc<Entry>>,
}

#[derive(Default)]
struct State {
    entries: BTreeMap<Key, Arc<Entry>>,
    pending: HashSet<Key>,
    revision: u64,
    saved: u64,
}
#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    wake_pending: std::sync::atomic::AtomicBool,
}

struct Flight<'a> {
    shared: &'a Shared,
    key: Key,
}
impl Drop for Flight<'_> {
    fn drop(&mut self) {
        let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
        state.pending.remove(&self.key);
        self.shared.changed.notify_all();
    }
}

fn load(path: &Path) -> io::Result<Vec<Arc<Entry>>> {
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(io::Error::other("invalid version cache file"));
    }
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("invalid cache file type"));
    }
    let data: Snapshot = serde_json::from_reader(BufReader::new(file))?;
    if data.schema_version != 1 {
        return Err(io::Error::other("unsupported version cache"));
    }
    Ok(data.entries)
}

enum Message {
    Dirty,
    Flush(mpsc::Sender<io::Result<()>>),
    Close(mpsc::Sender<()>),
}
struct Runtime {
    shared: Arc<Shared>,
    writer: Option<mpsc::Sender<Message>>,
}
pub struct VersionCache {
    root: PathBuf,
    runtime: OnceLock<Runtime>,
}

fn metrics() -> bool {
    std::env::var_os("FLYENV_VERSION_CACHE_METRICS").as_deref() == Some(std::ffi::OsStr::new("1"))
}

fn drain(shared: &Shared, mut persist: impl FnMut(&Snapshot) -> io::Result<()>) -> io::Result<()> {
    loop {
        let (revision, snapshot) = {
            let state = shared.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.saved == state.revision {
                return Ok(());
            }
            (
                state.revision,
                Snapshot {
                    schema_version: 1,
                    entries: state.entries.values().cloned().collect(),
                },
            )
        };
        persist(&snapshot)?;
        shared.state.lock().unwrap_or_else(|e| e.into_inner()).saved = revision;
    }
}

fn save(dir: &ManagedDirectory, shared: &Shared) -> io::Result<()> {
    drain(shared, |snapshot| {
        if dir.path.canonicalize()? != dir.path {
            return Err(io::Error::other("version cache directory moved"));
        }
        let started = std::time::Instant::now();
        let mut file = tempfile::NamedTempFile::new_in(&dir.path)?;
        {
            let mut output = BufWriter::new(file.as_file_mut());
            serde_json::to_writer(&mut output, snapshot)?;
            output.flush()?;
        }
        file.as_file().sync_all()?;
        file.persist(dir.path.join("probes.json"))
            .map_err(|e| e.error)?;
        if metrics() {
            eprintln!("version-cache saved {}", started.elapsed().as_micros());
        }
        Ok(())
    })
}

fn writer(dir: ManagedDirectory, shared: Arc<Shared>, commands: mpsc::Receiver<Message>) {
    let mut dirty = false;
    loop {
        let command = if dirty {
            match commands.recv_timeout(DEBOUNCE) {
                Ok(command) => Some(command),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if save(&dir, &shared).is_err() {
                        eprintln!("Version cache save failed");
                    }
                    dirty = false;
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => None,
            }
        } else {
            commands.recv().ok()
        };
        match command {
            Some(Message::Dirty) => {
                shared
                    .wake_pending
                    .store(false, std::sync::atomic::Ordering::Release);
                dirty = true;
            }
            Some(Message::Flush(reply)) => {
                let result = save(&dir, &shared);
                if result.is_err() {
                    eprintln!("Version cache flush failed");
                }
                drop(reply.send(result));
                dirty = false;
            }
            Some(Message::Close(done)) => {
                if save(&dir, &shared).is_err() {
                    eprintln!("Version cache final save failed");
                }
                drop(dir);
                if done.send(()).is_err() {
                    eprintln!("Version cache close waiter expired");
                }
                return;
            }
            None => {
                if save(&dir, &shared).is_err() {
                    eprintln!("Version cache final save failed");
                }
                break;
            }
        }
    }
}

impl Runtime {
    fn open(root: &Path) -> Self {
        let shared = Arc::new(Shared::default());
        let start = || -> io::Result<_> {
            let dir = ManagedDirectory::open(root, "version-cache").map_err(io::Error::other)?;
            dir.mark_initialized().map_err(io::Error::other)?;
            match load(&dir.path.join("probes.json")) {
                Ok(entries) => {
                    shared
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .entries = entries
                        .into_iter()
                        .map(|entry| (entry.key.clone(), entry))
                        .collect()
                }
                Err(_) => eprintln!("Ignoring unreadable version cache"),
            }
            let (send, recv) = mpsc::channel();
            let worker = Arc::clone(&shared);
            thread::Builder::new()
                .name("version-cache".into())
                .spawn(move || writer(dir, worker, recv))?;
            Ok(send)
        };
        let writer = start()
            .map_err(|_| eprintln!("Version cache persistence unavailable"))
            .ok();
        Self { shared, writer }
    }
}

impl VersionCache {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            runtime: OnceLock::new(),
        }
    }

    pub fn flush(&self) -> io::Result<()> {
        if let Some(writer) = self.runtime.get().and_then(|rt| rt.writer.as_ref()) {
            let (send, reply) = mpsc::channel();
            writer
                .send(Message::Flush(send))
                .map_err(io::Error::other)?;
            reply
                .recv_timeout(Duration::from_secs(4))
                .map_err(io::Error::other)??;
        }
        Ok(())
    }

    pub fn version<E: From<io::Error>>(
        &self,
        executable: &Path,
        rule: &'static str,
        check: impl Fn() -> io::Result<()>,
        valid: impl Fn(&str) -> bool,
        probe: impl FnOnce(&Path) -> Result<String, E>,
    ) -> Result<String, E> {
        self.probe(
            executable,
            rule,
            check,
            |value: &String| !value.trim().is_empty() && valid(value),
            probe,
        )
    }

    pub fn probe<T: Serialize + serde::de::DeserializeOwned, E: From<io::Error>>(
        &self,
        executable: &Path,
        rule: &'static str,
        check: impl Fn() -> io::Result<()>,
        valid: impl Fn(&T) -> bool,
        probe: impl FnOnce(&Path) -> Result<T, E>,
    ) -> Result<T, E> {
        self.probe_with_fingerprint(executable, rule, check, valid, probe)
            .map(|(value, _)| value)
    }

    /// Return the exact cache-hit or checked post-probe identity alongside its value.
    pub fn probe_with_fingerprint<
        T: Serialize + serde::de::DeserializeOwned,
        E: From<io::Error>,
    >(
        &self,
        executable: &Path,
        rule: &'static str,
        check: impl Fn() -> io::Result<()>,
        valid: impl Fn(&T) -> bool,
        probe: impl FnOnce(&Path) -> Result<T, E>,
    ) -> Result<(T, Fingerprint), E> {
        let rt = self.runtime.get_or_init(|| Runtime::open(&self.root));
        let shared = &rt.shared;
        let path = executable.canonicalize()?;
        #[cfg(windows)]
        let normalized = path
            .to_str()
            .map(|p| PathBuf::from(p.replace('\\', "/").to_lowercase()))
            .unwrap_or_else(|| path.clone());
        #[cfg(not(windows))]
        let normalized = path.clone();
        let key = Key {
            path: normalized,
            rule: rule.to_owned(),
        };
        let mut state = shared.state.lock().unwrap_or_else(|e| e.into_inner());
        while state.pending.contains(&key) {
            check()?;
            state = shared
                .changed
                .wait_timeout(state, Duration::from_millis(25))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        state.pending.insert(key.clone());
        drop(state);
        let _flight = Flight {
            shared,
            key: key.clone(),
        };
        check()?;
        let fingerprint = Fingerprint::read(&path)?;
        let previous = shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entries
            .get(&key)
            .cloned();
        if let Some(entry) = &previous
            && entry.fingerprint == fingerprint
            && let Some(result) = serde_json::from_value(entry.value.clone())
                .ok()
                .filter(&valid)
        {
            if metrics() {
                eprintln!("version-cache hit");
            }
            return Ok((result, fingerprint));
        }
        if metrics() {
            if previous.is_some() {
                eprintln!("version-cache invalidated");
            }
            eprintln!("version-cache miss");
        }
        let value = probe(&path)?;
        check()?;
        if !valid(&value)
            || Fingerprint::read(&path)? != fingerprint
            || executable.canonicalize()? != path
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid version or executable changed",
            )
            .into());
        }
        let Ok(encoded) = serde_json::to_value(&value) else {
            eprintln!("Version cache serialization failed");
            return Ok((value, fingerprint));
        };
        let mut state = shared.state.lock().unwrap_or_else(|e| e.into_inner());
        state.entries.insert(
            key.clone(),
            Arc::new(Entry {
                key,
                fingerprint: fingerprint.clone(),
                value: encoded,
            }),
        );
        state.revision += 1;
        if let Some(writer) = &rt.writer
            && !shared
                .wake_pending
                .swap(true, std::sync::atomic::Ordering::AcqRel)
            && writer.send(Message::Dirty).is_err()
        {
            eprintln!("Version cache writer unavailable");
        }
        Ok((value, fingerprint))
    }
}

impl Drop for VersionCache {
    fn drop(&mut self) {
        if let Some(writer) = self.runtime.get().and_then(|rt| rt.writer.as_ref()) {
            let (send, reply) = mpsc::channel();
            if writer.send(Message::Close(send)).is_ok()
                && reply.recv_timeout(Duration::from_secs(4)).is_err()
            {
                eprintln!("Version cache writer still closing");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn valid(value: &str) -> bool {
        matches!(value, "1.0" | "2.0")
    }

    // The parent test launches the test binary afresh, with the same directories.
    #[test]
    fn cache_process() {
        let Some(root) = std::env::var_os("FLYENV_TEST_CACHE_ROOT") else {
            return;
        };
        let root = PathBuf::from(root);
        let cache = VersionCache::new(root.clone());
        let rule = std::env::var("FLYENV_TEST_CACHE_RULE").unwrap();
        let rule = if rule == "first" {
            "rule-v1"
        } else {
            "rule-v2"
        };
        let bin = root.join("candidate");
        let value = cache.version(
            &bin,
            rule,
            || Ok(()),
            valid,
            |path| {
                writeln!(
                    File::options()
                        .append(true)
                        .create(true)
                        .open(root.join("count"))?,
                    "probe"
                )?;
                fs::read_to_string(path)
            },
        );
        if bin.exists() {
            assert_eq!(value.unwrap(), fs::read_to_string(bin).unwrap());
        } else {
            assert!(value.is_err());
        }
        cache.flush().unwrap();
    }

    #[test]
    fn independent_processes_validate_schema_rule_file_and_cached_value() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("candidate");
        fs::write(&path, "1.0").unwrap();
        let run = |rule, expected| {
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "version_cache::tests::cache_process"])
                .env("FLYENV_TEST_CACHE_ROOT", root.path())
                .env("FLYENV_TEST_CACHE_RULE", rule)
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(status.success());
            assert_eq!(
                fs::read_to_string(root.path().join("count"))
                    .unwrap()
                    .lines()
                    .count(),
                expected
            );
        };
        run("first", 1);
        run("first", 1);
        run("second", 2);
        let old_time = fs::metadata(&path).unwrap().modified().unwrap();
        let other = root.path().join("new");
        fs::write(&other, "2.0").unwrap();
        File::options()
            .write(true)
            .open(&other)
            .unwrap()
            .set_modified(old_time)
            .unwrap();
        fs::rename(other, &path).unwrap();
        run("second", 3);
        let file = root.path().join("version-cache/probes.json");
        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        for entry in snapshot["entries"].as_array_mut().unwrap() {
            entry["value"] = "invalid".into();
        }
        fs::write(&file, snapshot.to_string()).unwrap();
        run("second", 4);
        snapshot["schemaVersion"] = 2.into();
        fs::write(&file, snapshot.to_string()).unwrap();
        run("second", 5);
        fs::write(&file, "{").unwrap();
        run("second", 6);
        fs::remove_file(&path).unwrap();
        run("second", 6);
    }

    #[test]
    fn parser_rule_can_store_a_structured_result() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("multi");
        fs::write(&path, "fixture").unwrap();
        let cache = VersionCache::new(root.path().to_owned());
        let valid = |pair: &[String; 2]| pair.iter().all(|s| !s.is_empty());
        cache
            .probe(
                &path,
                "multi/v1",
                || Ok(()),
                valid,
                |_| Ok::<_, io::Error>(["1.2".into(), "3.4".into()]),
            )
            .unwrap();
        drop(cache);
        let other = VersionCache::new(root.path().to_owned());
        let result = other
            .probe(
                &path,
                "multi/v1",
                || Ok(()),
                valid,
                |_| Err(io::Error::other("unexpected probe")),
            )
            .unwrap();
        assert_eq!(result, ["1.2", "3.4"]);
    }

    #[test]
    fn flush_drains_revisions_accepted_during_write() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("candidate");
        fs::write(&path, "1.0").unwrap();
        let cached = VersionCache::new(root.path().to_owned());
        let shared = Arc::new(Shared::default());
        // Drive the production snapshot loop explicitly, so a second probe can
        // publish between taking its snapshot and finishing the first write.
        assert!(
            cached
                .runtime
                .set(Runtime {
                    shared: Arc::clone(&shared),
                    writer: None
                })
                .is_ok()
        );
        let accept = |rule| {
            cached
                .version(&path, rule, || Ok(()), valid, |p| fs::read_to_string(p))
                .unwrap()
        };
        accept("rule-v1");
        let dir = ManagedDirectory::open(root.path(), "version-cache").unwrap();
        dir.mark_initialized().unwrap();
        let destination = dir.path.join("probes.json");
        let mut writes = 0;
        drain(&shared, |snapshot| {
            if writes == 0 {
                thread::scope(|s| s.spawn(|| accept("rule-v2")).join().unwrap());
            }
            fs::write(&destination, serde_json::to_vec(snapshot)?)?;
            writes += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(writes, 2);
        let entries = load(&destination).unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.key.rule.as_str())
                .collect::<Vec<_>>(),
            ["rule-v1", "rule-v2"]
        );
        assert_eq!(shared.state.lock().unwrap().saved, 2);
        drop(dir);
        for rule in ["first", "second"] {
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "version_cache::tests::cache_process"])
                .env("FLYENV_TEST_CACHE_ROOT", root.path())
                .env("FLYENV_TEST_CACHE_RULE", rule)
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(status.success());
        }
        assert!(
            !root.path().join("count").exists(),
            "restarted reader probed"
        );
    }

    #[test]
    fn writer_persists_a_burst_while_the_app_is_still_running() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("candidate");
        fs::write(&path, "1.0").unwrap();
        let cache = VersionCache::new(root.path().to_owned());
        for rule in ["first", "second"] {
            cache
                .version(&path, rule, || Ok(()), valid, |p| fs::read_to_string(p))
                .unwrap();
        }
        let output = root.path().join("version-cache/probes.json");
        let until = std::time::Instant::now() + Duration::from_secs(8);
        loop {
            if load(&output).unwrap().len() == 2 {
                break;
            }
            assert!(
                std::time::Instant::now() < until,
                "background save did not complete"
            );
            thread::sleep(Duration::from_millis(40));
        }
    }

    #[test]
    fn coalesces_probes_and_retries_save_without_reprobing() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("candidate");
        fs::write(&path, "1.0").unwrap();
        let cache = VersionCache::new(root.path().to_owned());
        let count = AtomicUsize::new(0);
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    cache
                        .version(
                            &path,
                            "v1",
                            || Ok(()),
                            valid,
                            |path| {
                                count.fetch_add(1, Ordering::SeqCst);
                                fs::read_to_string(path)
                            },
                        )
                        .unwrap();
                });
            }
        });
        assert_eq!(count.load(Ordering::SeqCst), 1);
        let file = root.path().join("version-cache/probes.json");
        fs::create_dir(&file).unwrap();
        assert!(cache.flush().is_err());
        fs::remove_dir(&file).unwrap();
        cache.flush().unwrap();
        assert_eq!(load(&file).unwrap().len(), 1);
        assert!(
            cache
                .version(
                    &path,
                    "replacement",
                    || Ok(()),
                    valid,
                    |p| {
                        fs::write(p, "2.0")?;
                        Ok::<_, io::Error>("1.0".into())
                    }
                )
                .is_err()
        );
        cache.flush().unwrap();
        assert_eq!(load(&file).unwrap().len(), 1);
    }
}
