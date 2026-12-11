//! Retain and compress only archives created by the Caddy journal owner.
use flate2::{Compression, write::GzEncoder};
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Policy {
    pub limit: u64,
    pub keep: usize,
    pub age: Duration,
    pub gzip: bool,
}
pub(super) fn archive(root: &Path, journal: &Path) -> Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Error::new("clock", e))?
        .as_nanos();
    let destination = root.join(format!("caddy-flyenv-{stamp:020}.log"));
    if destination.try_exists()? || destination.is_symlink() {
        return Err(Error::new("conflict", "Caddy archive already exists"));
    }
    fs::rename(files::checked_private_file(journal, root)?, destination)?;
    Ok(())
}

fn owned_archives(root: &Path) -> Result<BTreeMap<u128, Vec<PathBuf>>> {
    let mut entries = BTreeMap::<u128, Vec<PathBuf>>::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(stamp) = name
            .to_str()
            .and_then(|n| n.strip_prefix("caddy-flyenv-"))
            .and_then(|n| n.strip_suffix(".log").or_else(|| n.strip_suffix(".log.gz")))
        else {
            continue;
        };
        if stamp.len() != 20 || !stamp.bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let file = files::checked_private_file(&entry.path(), root)?;
        entries
            .entry(stamp.parse().map_err(|e| Error::new("clock", e))?)
            .or_default()
            .push(file);
    }
    Ok(entries)
}

fn compress(root: &Path, path: &Path, closing: &AtomicBool) -> Result<()> {
    let mut input = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(files::checked_private_file(path, root)?)?;
    let before = input.metadata()?;
    let mut temp = tempfile::NamedTempFile::new_in(root)?;
    let mut encoder = GzEncoder::new(temp.as_file_mut(), Compression::fast());
    let mut buf = [0; 64 * 1024];
    loop {
        if closing.load(Ordering::Acquire) {
            return Ok(());
        }
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        encoder.write_all(&buf[..n])?;
    }
    encoder.finish()?;
    let current = fs::metadata(files::checked_private_file(path, root)?)?;
    if (before.dev(), before.ino(), before.len(), before.modified()?)
        != (
            current.dev(),
            current.ino(),
            current.len(),
            current.modified()?,
        )
    {
        return Err(Error::new(
            "conflict",
            "Caddy archive changed while compressing",
        ));
    }
    let zipped = path.with_extension("log.gz");
    if zipped.is_symlink() || zipped.try_exists()? {
        // If the previous process stopped between publication and unlink, the
        // plaintext is still authoritative. Rebuild this archive before unlinking.
        files::checked_private_file(&zipped, root)?;
        temp.persist(&zipped).map_err(|err| err.error)?;
    } else {
        temp.persist_noclobber(&zipped).map_err(|err| err.error)?;
    }
    fs::remove_file(files::checked_private_file(path, root)?)?;
    Ok(())
}

fn maintain(root: &Path, policy: Policy, closing: &AtomicBool) -> Result<()> {
    if policy.limit == 0 {
        return Ok(());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Error::new("clock", e))?
        .as_nanos();
    let entries = owned_archives(root)?;
    let total = entries.len();
    for (index, (stamp, paths)) in entries.into_iter().enumerate() {
        if closing.load(Ordering::Acquire) {
            break;
        }
        let expired = !policy.age.is_zero() && now.saturating_sub(stamp) > policy.age.as_nanos();
        if expired || (policy.keep > 0 && total - index > policy.keep) {
            for path in paths {
                fs::remove_file(files::checked_private_file(&path, root)?)?;
            }
        } else if policy.gzip
            && let Some(path) = paths
                .iter()
                .find(|p| p.extension().is_some_and(|e| e == "log"))
        {
            compress(root, path, closing)?;
        }
    }
    Ok(())
}

pub(super) struct Maintenance {
    changed: Option<SyncSender<()>>,
    closing: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}
impl Maintenance {
    pub fn new(
        root: PathBuf,
        policy: Policy,
        error: Arc<std::sync::Mutex<Option<Error>>>,
    ) -> Result<Self> {
        let (changed, events) = sync_channel(1);
        let closing = Arc::new(AtomicBool::new(false));
        let stop = closing.clone();
        let worker = thread::Builder::new()
            .name("caddy-log-archives".into())
            .spawn(move || {
                while events.recv().is_ok() {
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    if let Err(cause) = maintain(&root, policy, &stop) {
                        if let Ok(mut failure) = error.lock() {
                            *failure = Some(cause);
                        }
                        break;
                    }
                }
            })?;
        let this = Self {
            changed: Some(changed),
            closing,
            worker: Some(worker),
        };
        this.notify();
        Ok(this)
    }
    pub fn notify(&self) {
        if let Some(sender) = &self.changed {
            let _ = sender.try_send(());
        }
    }
}
impl Drop for Maintenance {
    fn drop(&mut self) {
        self.closing.store(true, Ordering::Release);
        self.changed.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recover_interrupted_compression_and_expire_only_owned_archives() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let age = Duration::from_secs(30 * 86400);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let archive_path =
            |stamp: Duration| root.join(format!("caddy-flyenv-{:020}.log", stamp.as_nanos()));
        let expired = archive_path(now - age - Duration::from_secs(1));
        let recent = archive_path(now);
        let nearby = root.join("other.log");
        fs::write(&expired, b"older").unwrap();
        fs::write(&recent, b"complete contents").unwrap();
        fs::write(recent.with_extension("log.gz"), b"interrupted").unwrap();
        fs::write(&nearby, b"other").unwrap();
        maintain(
            &root,
            Policy {
                limit: 1024,
                keep: 5,
                age,
                gzip: true,
            },
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(!expired.exists() && !recent.exists());
        let mut recovered = String::new();
        flate2::read::GzDecoder::new(File::open(recent.with_extension("log.gz")).unwrap())
            .read_to_string(&mut recovered)
            .unwrap();
        assert_eq!(recovered, "complete contents");
        assert_eq!(fs::read(nearby).unwrap(), b"other");
    }
}
