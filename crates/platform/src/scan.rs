//! Scans re-enumerate PATH and configured directories on every request. Only
//! successfully parsed executable versions may be reused within this process.
use std::{
    collections::VecDeque,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};

const SCAN_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_SCANS: usize = 2;
const CACHE_ENTRIES: usize = 256;

struct Slots {
    active: Mutex<usize>,
    changed: Condvar,
}

static SLOTS: Slots = Slots {
    active: Mutex::new(0),
    changed: Condvar::new(),
};

#[derive(Default)]
pub struct ScanControl(AtomicU64);

pub struct ScanPermit<'a> {
    control: &'a ScanControl,
    revision: u64,
    slots: &'a Slots,
    deadline: Instant,
}

fn timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "version scan deadline exceeded")
}

impl Slots {
    fn acquire<'a>(
        &'a self,
        control: &'a ScanControl,
        revision: u64,
        deadline: Instant,
    ) -> io::Result<ScanPermit<'a>> {
        let mut count = self
            .active
            .lock()
            .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        loop {
            control.check(revision)?;
            let left = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(timeout)?;
            if *count < MAX_SCANS {
                *count += 1;
                return Ok(ScanPermit {
                    slots: self,
                    control,
                    revision,
                    deadline,
                });
            }
            (count, _) = self
                .changed
                .wait_timeout(count, left.min(Duration::from_millis(100)))
                .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        }
    }
}

impl ScanControl {
    pub fn start(&self) -> io::Result<ScanPermit<'_>> {
        let revision = self.0.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        SLOTS.changed.notify_all();
        SLOTS.acquire(self, revision, Instant::now() + SCAN_TIMEOUT)
    }

    fn check(&self, revision: u64) -> io::Result<()> {
        crate::command::check_active()?;
        if self.0.load(Ordering::Acquire) == revision {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "version scan superseded",
            ))
        }
    }
}

impl ScanPermit<'_> {
    pub fn check(&self) -> io::Result<()> {
        self.control.check(self.revision)?;
        self.deadline
            .checked_duration_since(Instant::now())
            .map(|_| ())
            .ok_or_else(timeout)
    }
}

impl Drop for ScanPermit<'_> {
    fn drop(&mut self) {
        let mut count = self.slots.active.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        self.slots.changed.notify_one();
    }
}

#[derive(PartialEq, Eq)]
struct Fingerprint {
    size: u64,
    modified: SystemTime,
    #[cfg(unix)]
    unix_identity: (u64, u64, i64, i64),
}

impl Fingerprint {
    fn read(path: &Path) -> io::Result<Self> {
        let meta = fs::metadata(path)?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected executable file",
            ));
        }
        Ok(Self {
            size: meta.len(),
            modified: meta.modified()?,
            #[cfg(unix)]
            unix_identity: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
            },
        })
    }
}

type VersionSlot = Arc<Mutex<Option<(Fingerprint, String)>>>;
struct Entry {
    path: PathBuf,
    rule: &'static str,
    slot: VersionSlot,
}
static VERSIONS: LazyLock<Mutex<VecDeque<Entry>>> = LazyLock::new(Mutex::default);

// Caller owns output validation; different parsers never share a cached string.
// Slots are locked separately so unrelated executables can be probed in parallel.
pub fn cached_version<E: From<io::Error>>(
    executable: &Path,
    rule: &'static str,
    probe: impl FnOnce(&Path) -> Result<String, E>,
) -> Result<String, E> {
    let path = executable.canonicalize()?;
    let slot = {
        let mut cache = VERSIONS
            .lock()
            .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        let entry = cache
            .iter()
            .position(|entry| entry.path == path && entry.rule == rule)
            .and_then(|pos| cache.remove(pos))
            .unwrap_or_else(|| Entry {
                path: path.clone(),
                rule,
                slot: VersionSlot::default(),
            });
        let slot = entry.slot.clone();
        if cache.len() >= CACHE_ENTRIES
            && let Some(pos) = cache.iter().position(|e| Arc::strong_count(&e.slot) == 1)
        {
            cache.remove(pos);
        }
        cache.push_back(entry);
        slot
    };
    let mut stored = slot
        .lock()
        .map_err(|_| io::Error::other("version scan lock poisoned"))?;
    let fingerprint = Fingerprint::read(&path)?;
    if let Some((previous, value)) = &*stored
        && *previous == fingerprint
    {
        return Ok(value.clone());
    }
    let value = probe(&path)?;
    if value.trim().is_empty() || Fingerprint::read(&path)? != fingerprint {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty version or executable changed during probe",
        )
        .into());
    }
    *stored = Some((fingerprint, value.clone()));
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{Barrier, atomic::AtomicUsize},
        thread,
    };

    #[test]
    fn permits_limit_work_and_reject_expired_or_superseded_scans() {
        let slots = Slots {
            active: Mutex::new(0),
            changed: Condvar::new(),
        };
        let controls: [ScanControl; 3] = Default::default();
        let deadline = Instant::now() + Duration::from_secs(30);
        let first = slots.acquire(&controls[0], 0, deadline).unwrap();
        let second = slots.acquire(&controls[1], 0, deadline).unwrap();
        assert_eq!(*slots.active.lock().unwrap(), MAX_SCANS);
        assert!(slots.acquire(&controls[2], 0, Instant::now()).is_err());
        controls[0].0.fetch_add(1, Ordering::Release);
        assert_eq!(
            first.check().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
        drop(first);
        let third = slots.acquire(&controls[2], 0, deadline).unwrap();
        drop((second, third));
        assert_eq!(*slots.active.lock().unwrap(), 0);
    }

    #[test]
    fn concurrent_cache_hits_are_validated_and_failure_can_retry() {
        let path = std::env::temp_dir().join(format!("flyenv-probe-cache-{}", std::process::id()));
        fs::write(&path, b"1.0").unwrap();
        let calls = AtomicUsize::new(0);
        let start = Barrier::new(8);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    start.wait();
                    assert_eq!(
                        cached_version(&path, "test", |p| {
                            calls.fetch_add(1, Ordering::SeqCst);
                            fs::read_to_string(p)
                        })
                        .unwrap(),
                        "1.0"
                    );
                });
            }
        });
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let replacement = path.with_extension("replace");
        fs::write(&replacement, b"2.0").unwrap();
        fs::rename(&replacement, &path).unwrap();
        assert_eq!(
            cached_version(&path, "test", |p| fs::read_to_string(p)).unwrap(),
            "2.0"
        );
        assert!(
            cached_version(&path, "another-parser", |_| Err(io::Error::other(
                "fixture"
            )))
            .is_err()
        );
        assert_eq!(
            cached_version(&path, "another-parser", |_| Ok::<_, io::Error>(
                "3".to_owned()
            ))
            .unwrap(),
            "3"
        );
        assert!(
            cached_version(&path, "changed-during-probe", |p| {
                fs::write(p, b"updated")?;
                Ok::<_, io::Error>("obsolete".to_owned())
            })
            .is_err()
        );
        fs::remove_file(&path).unwrap();
        assert!(cached_version(&path, "test", |p| fs::read_to_string(p)).is_err());
    }
}
