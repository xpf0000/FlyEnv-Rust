//! Metadata precedes hashing. No file is kept open while waiting for the UI.
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::{
    collections::HashMap,
    fs::{Metadata, OpenOptions},
    io::Read,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    path: String,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub(super) struct Job {
    id: u32,
}

#[derive(Serialize)]
pub(super) struct Stats {
    id: u32,
    size: u64,
    birth: f64,
    change: f64,
    access: f64,
    modified: f64,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub(super) struct Hashes {
    md5: String,
    sha1: String,
    sha256: String,
    sha512: String,
    sha512_base64: String,
}

struct Selection {
    path: String,
    metadata: Metadata,
    cancelled: AtomicBool,
    started: AtomicBool,
}

#[derive(Default)]
pub(super) struct Inspector {
    sequence: AtomicU32,
    jobs: Mutex<HashMap<u32, Arc<Selection>>>,
}

fn io_error(error: std::io::Error) -> Error {
    Error::new("fileInfo", error)
}
fn millis(time: SystemTime) -> f64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as f64 * 1000. + f64::from(d.subsec_nanos()) / 1e6,
        Err(e) => -e.duration().as_secs_f64() * 1000.,
    }
}

#[cfg(unix)]
fn change(m: &Metadata) -> f64 {
    use std::os::unix::fs::MetadataExt;
    m.ctime() as f64 * 1000. + m.ctime_nsec() as f64 / 1e6
}
#[cfg(not(unix))]
fn change(m: &Metadata) -> f64 {
    millis(m.created().unwrap_or(UNIX_EPOCH))
}

fn same(a: &Metadata, b: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (a.dev(), a.ino()) != (b.dev(), b.ino()) {
            return false;
        }
    }
    b.is_file()
        && a.len() == b.len()
        && a.modified().ok() == b.modified().ok()
        && change(a) == change(b)
}

impl Inspector {
    pub(super) fn stat(&self, Input { path }: Input) -> Result<Stats> {
        let metadata = std::fs::metadata(&path).map_err(io_error)?;
        let id = self.sequence.fetch_add(1, Ordering::Relaxed);
        let stats = Stats {
            id,
            size: metadata.len(),
            birth: metadata
                .created()
                .map(millis)
                .unwrap_or_else(|_| change(&metadata)),
            change: change(&metadata),
            access: millis(metadata.accessed().map_err(io_error)?),
            modified: millis(metadata.modified().map_err(io_error)?),
        };
        let mut jobs = lock(&self.jobs)?;
        if jobs.len() >= 32 || jobs.contains_key(&id) {
            return Err(Error::new("fileInfo", "Too many pending selections"));
        }
        jobs.insert(
            id,
            Arc::new(Selection {
                path,
                metadata,
                cancelled: AtomicBool::new(false),
                started: AtomicBool::new(false),
            }),
        );
        Ok(stats)
    }

    pub(super) fn hash(&self, Job { id }: Job) -> Result<Hashes> {
        let job = lock(&self.jobs)?
            .get(&id)
            .cloned()
            .ok_or_else(|| Error::new("fileInfo", "Expired selection"))?;
        if job.started.swap(true, Ordering::Relaxed) {
            return Err(Error::new("fileInfo", "Already reading"));
        }
        let result = job.read();
        lock(&self.jobs)?.remove(&id);
        result
    }

    pub(super) fn cancel(&self, Job { id }: Job) -> Result<bool> {
        if let Some(job) = lock(&self.jobs)?.remove(&id) {
            job.cancelled.store(true, Ordering::Relaxed);
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn stop(&self) -> Result<()> {
        for (_, job) in lock(&self.jobs)?.drain() {
            job.cancelled.store(true, Ordering::Relaxed)
        }
        Ok(())
    }
}

impl Selection {
    fn read(&self) -> Result<Hashes> {
        if !self.metadata.is_file() {
            return Err(Error::new("fileInfo", "Choose a regular file"));
        }
        let mut options = OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
        }
        let mut file = options.read(true).open(&self.path).map_err(io_error)?;
        let check = |meta: Metadata| {
            if same(&self.metadata, &meta) {
                Ok(())
            } else {
                Err(Error::new("fileInfo", "File changed during inspection"))
            }
        };
        check(file.metadata().map_err(io_error)?)?;
        let mut md5 = md5::Md5::new();
        let mut sha1 = sha1::Sha1::new();
        let mut sha256 = sha2::Sha256::new();
        let mut sha512 = sha2::Sha512::new();
        let mut buffer = vec![0; 128 * 1024];
        let mut remaining = self.metadata.len();
        while remaining > 0 {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err(Error::new("fileInfo", "Cancelled"));
            }
            let n = remaining.min(buffer.len() as u64) as usize;
            let chunk = &mut buffer[..n];
            file.read_exact(chunk).map_err(io_error)?;
            remaining -= n as u64;
            md5.update(&*chunk);
            sha1.update(&*chunk);
            sha256.update(&*chunk);
            sha512.update(&*chunk);
        }
        check(file.metadata().map_err(io_error)?)?;
        let digest = sha512.finalize();
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Hashes {
            md5: hex(&md5.finalize()),
            sha1: hex(&sha1.finalize()),
            sha256: hex(&sha256.finalize()),
            sha512: hex(&digest),
            sha512_base64: STANDARD.encode(digest),
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    fn input(path: &std::path::Path) -> Input {
        Input {
            path: path.to_string_lossy().into_owned(),
        }
    }

    #[test]
    fn file_info_tracks_the_selected_inode_and_releases_jobs() {
        let inspector = Inspector::default();
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("文件 1");
        let link = dir.path().join("link");
        fs::write(&source, b"abc").unwrap();
        symlink(&source, &link).unwrap();
        let stat = inspector.stat(input(&link)).unwrap();
        assert_eq!(stat.size, 3);
        let id = stat.id;
        let result = inspector.hash(Job { id }).unwrap();
        assert_eq!(result.md5, "900150983cd24fb0d6963f7d28e17f72");
        assert!(inspector.hash(Job { id }).is_err());

        let id = inspector.stat(input(&link)).unwrap().id;
        fs::rename(&source, dir.path().join("moved")).unwrap();
        fs::write(&source, b"xyz").unwrap();
        assert!(inspector.hash(Job { id }).is_err());
        let id = inspector.stat(input(&source)).unwrap().id;
        fs::remove_file(&source).unwrap();
        assert!(inspector.hash(Job { id }).is_err());
        assert!(inspector.stat(input(&link)).is_err());
        assert!(inspector.jobs.lock().unwrap().is_empty());
    }

    #[test]
    fn file_info_denied_fifo_cancel_and_shutdown() {
        let inspector = Inspector::default();
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("private");
        fs::write(&source, b"abc").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o000)).unwrap();
        let id = inspector.stat(input(&source)).unwrap().id;
        if fs::File::open(&source).is_ok() {
            inspector.cancel(Job { id }).unwrap();
        } else {
            assert!(inspector.hash(Job { id }).is_err());
        }
        let fifo = dir.path().join("fifo");
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let id = inspector.stat(input(&fifo)).unwrap().id;
        assert!(inspector.hash(Job { id }).is_err());
        let id = inspector.stat(input(&source)).unwrap().id;
        let pending = inspector.jobs.lock().unwrap()[&id].clone();
        assert!(inspector.cancel(Job { id }).unwrap());
        assert!(pending.cancelled.load(Ordering::Relaxed));
        assert!(inspector.hash(Job { id }).is_err());
        let id = inspector.stat(input(&source)).unwrap().id;
        inspector.stop().unwrap();
        assert!(inspector.hash(Job { id }).is_err());
        assert!(inspector.jobs.lock().unwrap().is_empty());
    }
}
