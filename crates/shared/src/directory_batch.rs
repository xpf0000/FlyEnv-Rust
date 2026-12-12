//! Canonical directory listings shared only by the workers of one discovery request.
use std::{
    collections::{HashMap, HashSet},
    env, fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime},
};

#[derive(Default)]
pub struct DirectoryListing(Vec<(PathBuf, fs::FileType)>);

impl DirectoryListing {
    pub fn directories(&self) -> impl Iterator<Item = &Path> {
        self.0.iter().filter_map(|(path, kind)| {
            // The target can change outside the parent directory.
            (kind.is_dir() || kind.is_symlink() && path.is_dir()).then_some(path.as_path())
        })
    }

    /// Match names before resolving links, including versioned package executables.
    pub fn files_and_links(&self) -> impl Iterator<Item = &Path> {
        self.0.iter().filter_map(|(path, kind)| {
            (kind.is_file() || kind.is_symlink()).then_some(path.as_path())
        })
    }

    pub fn files(&self) -> impl Iterator<Item = &Path> {
        self.0
            .iter()
            .filter_map(|(path, kind)| kind.is_file().then_some(path.as_path()))
    }
}

#[derive(Eq, PartialEq)]
struct Stamp {
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    #[cfg(windows)]
    created: u64,
}

impl Stamp {
    fn read(path: &Path) -> io::Result<Self> {
        let meta = path.metadata()?;
        Ok(Self {
            modified: meta.modified()?,
            #[cfg(unix)]
            identity: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
            },
            #[cfg(windows)]
            created: std::os::windows::fs::MetadataExt::creation_time(&meta),
        })
    }
}

pub struct DirectoryStats {
    pub reads: u64,
    pub hits: u64,
    pub walk_skips: u64,
}

enum Entry {
    Reading,
    Ready(Stamp, Arc<DirectoryListing>),
}

/// The ordered process PATH for this request. Each caller can cancel between
/// entries; another module can reuse the directory identities already observed.
pub struct SearchPath {
    entries: Vec<PathEntry>,
    directories: OnceLock<HashSet<PathBuf>>,
}

struct PathEntry {
    path: PathBuf,
    directory: OnceLock<Option<PathBuf>>,
}

impl SearchPath {
    fn read() -> Self {
        let entries = env::var_os("PATH")
            .map(|raw| {
                let mut seen = HashSet::new();
                env::split_paths(&raw)
                    .filter(|path| seen.insert(path.clone()))
                    .map(|path| PathEntry {
                        path,
                        directory: OnceLock::new(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            entries,
            directories: OnceLock::new(),
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = &Path> {
        self.entries.iter().map(|entry| entry.path.as_path())
    }

    pub fn directories(&self, check: impl Fn() -> io::Result<()>) -> io::Result<&HashSet<PathBuf>> {
        check()?;
        if let Some(ready) = self.directories.get() {
            return Ok(ready);
        }
        for entry in &self.entries {
            check()?;
            entry
                .directory
                .get_or_init(|| entry.path.canonicalize().ok().filter(|path| path.is_dir()));
        }
        Ok(self.directories.get_or_init(|| {
            self.entries
                .iter()
                .filter_map(|entry| entry.directory.get()?.clone())
                .collect()
        }))
    }
}

#[derive(Default)]
pub struct DirectoryBatch {
    search_path: OnceLock<SearchPath>,
    entries: Mutex<HashMap<PathBuf, Entry>>,
    changed: Condvar,
    reads: AtomicU64,
    hits: AtomicU64,
    walk_skips: AtomicU64,
}

// A cancelled/failed reader releases its claim. Other callers have their own
// deadline and cancellation token and may safely retry the same directory.
struct Reader<'a> {
    key: &'a Path,
    batch: &'a DirectoryBatch,
    active: bool,
}
impl Drop for Reader<'_> {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut entries = self.batch.entries.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(entries.get(self.key), Some(Entry::Reading)) {
            entries.remove(self.key);
        }
        self.batch.changed.notify_all();
    }
}

impl DirectoryBatch {
    pub fn search_path(&self) -> &SearchPath {
        self.search_path.get_or_init(SearchPath::read)
    }

    pub fn stats(&self) -> DirectoryStats {
        DirectoryStats {
            reads: self.reads.load(Ordering::Relaxed),
            hits: self.hits.load(Ordering::Relaxed),
            walk_skips: self.walk_skips.load(Ordering::Relaxed),
        }
    }

    pub fn record_walk_skip(&self) {
        self.walk_skips.fetch_add(1, Ordering::Relaxed);
    }

    pub fn listing(
        &self,
        path: &Path,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Arc<DirectoryListing>> {
        loop {
            check()?;
            let key = path.canonicalize()?;
            let stamp = Stamp::read(&key)?;
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| io::Error::other("directory cache lock poisoned"))?;
            match entries.get(&key) {
                Some(Entry::Ready(old, result)) if *old == stamp => {
                    self.hits.fetch_add(1, Ordering::Relaxed);
                    return Ok(Arc::clone(result));
                }
                Some(Entry::Reading) => {
                    drop(
                        self.changed
                            .wait_timeout(entries, Duration::from_millis(25))
                            .map_err(|_| io::Error::other("directory cache wait poisoned"))?,
                    );
                    continue;
                }
                _ => {}
            }
            entries.insert(key.clone(), Entry::Reading);
            drop(entries);
            let mut owner = Reader {
                key: &key,
                batch: self,
                active: true,
            };
            let mut items = Vec::new();
            let mut complete = true;
            self.reads.fetch_add(1, Ordering::Relaxed);
            for entry in key.read_dir()? {
                check()?;
                match entry.and_then(|entry| Ok((entry.path(), entry.file_type()?))) {
                    Ok(item) => items.push(item),
                    Err(_) => complete = false,
                }
            }
            items.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            check()?;
            // Directory replacement, membership changes and link retargeting
            // during enumeration require a new observation before publication.
            if Stamp::read(&key)? != stamp || path.canonicalize()? != key {
                continue;
            }
            let result = Arc::new(DirectoryListing(items));
            // An unreadable/disappeared child cannot erase its valid siblings.
            // Return the partial observation to this caller only.
            if !complete {
                return Ok(result);
            }
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| io::Error::other("directory cache lock poisoned"))?;
            entries.insert(key.clone(), Entry::Ready(stamp, Arc::clone(&result)));
            // Wake waiters under this lock; do not let the old claim's destructor
            // remove a new reader started after another membership change.
            owner.active = false;
            self.changed.notify_all();
            return Ok(result);
        }
    }
}

impl Drop for DirectoryBatch {
    fn drop(&mut self) {
        if std::env::var_os("FLYENV_VERSION_CACHE_METRICS").as_deref()
            == Some(std::ffi::OsStr::new("1"))
        {
            let stats = self.stats();
            eprintln!(
                "version-directory reads={} hits={} walk_skips={}",
                stats.reads, stats.hits, stats.walk_skips
            );
        }
    }
}
