//! Verify the shared Raft store before retiring an active version or reopening it.
use super::*;
use flyenv_core::files;
use std::{
    io::{Read, Write},
    os::unix::fs::MetadataExt,
};

fn invalid() -> Error {
    Error::new(
        "ownership",
        "R-Nacos data identity or Raft files changed. Restore the original data before restarting.",
    )
}
fn identity(path: &Path) -> Result<String> {
    let m = fs::symlink_metadata(path)?;
    if m.is_symlink() || (!m.is_dir() && (!m.is_file() || m.nlink() != 1)) {
        return Err(invalid());
    }
    Ok(format!("{}:{}", m.dev(), m.ino()))
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Stopped,
    Running,
    Checkpoint,
}
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq)]
struct Store {
    directory: String,
    index: String,
    segments: BTreeMap<u64, (String, u64)>,
}
impl Store {
    fn accepts(&self, current: &Self, mode: Check) -> bool {
        if self == current {
            return true;
        }
        if mode == Check::Stopped
            || self.directory != current.directory
            || self.index != current.index
        {
            return false;
        }
        // A live server may append or rotate. A renamed segment is not a rotation.
        let Some((&last, _)) = self.segments.last_key_value() else {
            return false;
        };
        self.segments
            .iter()
            .all(|(number, (id, len))| match current.segments.get(number) {
                Some((now, size)) => now == id && size >= len,
                None => {
                    current.segments.keys().all(|n| n > number)
                        && current.segments.keys().any(|n| n > &last)
                        && current.segments.values().all(|(now, _)| now != id)
                }
            })
            && current
                .segments
                .keys()
                .all(|n| *n > last || self.segments.contains_key(n))
    }
}

fn inspect(data: &Path) -> Result<Store> {
    let index = data.join("index");
    let directory = identity(data)?;
    let index_id = identity(&index)?;
    let mut head = [0u8; 10];
    fs::File::open(&index)?.read_exact(&mut head)?;
    if head == [0; 10] {
        return Err(invalid());
    }
    let mut segments = BTreeMap::new();
    let mut dirs = vec![data.to_owned()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(&dir)? {
            flyenv_platform::command::check_active()?;
            let e = e?;
            let p = e.path();
            let id = identity(&p)?;
            if e.file_type()?.is_dir() {
                dirs.push(p);
                continue;
            }
            if dir == data
                && let Some(number) = e
                    .file_name()
                    .to_str()
                    .and_then(|n| n.strip_prefix("log_"))
                    .and_then(|v| v.parse::<u64>().ok())
            {
                let mut prefix = [0; 4];
                fs::File::open(&p)?.read_exact(&mut prefix)?;
                if prefix == [0; 4] {
                    return Err(invalid());
                }
                if e.file_name().to_str() != Some(&format!("log_{number}")) {
                    return Err(invalid());
                }
                segments.insert(number, (id, p.metadata()?.len()));
            }
        }
    }
    if segments.is_empty() {
        return Err(invalid());
    }
    Ok(Store {
        directory,
        index: index_id,
        segments,
    })
}
impl RnacosModule {
    // Capture the empty directory before spawn. R-Nacos can initialize Raft
    // before its last listener becomes ready, even on a failed first start.
    pub(super) fn begin_data(&self, data: &Path) -> Result<()> {
        let marker = self.owner.path.join("data.identity");
        self.check_directory()?;
        if !marker.try_exists()? {
            let mut record = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            write!(record, "initializing {}", identity(data)?)?;
            record.persist_noclobber(marker).map_err(|e| e.error)?;
        }
        Ok(())
    }
    pub(super) fn check_directory(&self) -> Result<PathBuf> {
        self.verify_data(if lock(&self.runtime)?.is_some() {
            Check::Running
        } else {
            Check::Stopped
        })
    }
    pub(super) fn remember_data(&self) -> Result<()> {
        self.verify_data(Check::Checkpoint).map(|_| ())
    }
    fn verify_data(&self, mode: Check) -> Result<PathBuf> {
        let marker = self.owner.path.join("data.identity");
        let data = self.owner.path.join("data");
        if !marker.is_symlink() && !marker.try_exists()? {
            if mode != Check::Stopped {
                return Err(invalid());
            }
            self.owner.create_subdirectory(Path::new("data"))?;
            if fs::read_dir(&data)?.next().is_some() {
                return Err(invalid());
            }
            return Ok(data);
        }
        files::checked_private_file(&marker, &self.owner.path)?;
        let saved = files::read_config(&marker, &self.owner.path)?;
        let initial = saved.text.strip_prefix("initializing ");
        if let Some(dir) = initial {
            if identity(&data)? != dir {
                return Err(invalid());
            }
            if mode != Check::Checkpoint && fs::read_dir(&data)?.next().is_none() {
                return Ok(data);
            }
        }
        let current = inspect(&data)?;
        if initial.is_none() {
            let previous: Store = serde_json::from_str(&saved.text).map_err(|_| invalid())?;
            if !previous.accepts(&current, mode) {
                return Err(invalid());
            }
        }
        if mode == Check::Checkpoint || initial.is_some() {
            let value = serde_json::to_string(&current).map_err(|_| invalid())?;
            if value != saved.text {
                files::save_private_config(&marker, &self.owner.path, &value, &saved.revision)?;
            }
        }
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn segment(number: u64, id: &str, size: u64) -> Store {
        Store {
            directory: "directory".into(),
            index: "index".into(),
            segments: BTreeMap::from([(number, (id.into(), size))]),
        }
    }
    #[test]
    fn only_a_live_server_may_grow_or_rotate_a_segment() {
        let saved = segment(1, "first", 1024);
        for mode in [Check::Running, Check::Checkpoint] {
            assert!(saved.accepts(&segment(1, "first", 2048), mode));
            assert!(saved.accepts(&segment(2, "second", 1024), mode));
            assert!(!saved.accepts(&segment(2, "first", 1024), mode));
            assert!(!saved.accepts(&segment(1, "second", 1024), mode));
            assert!(!saved.accepts(&segment(1, "first", 512), mode));
        }
        assert!(!saved.accepts(&segment(2, "second", 1024), Check::Stopped));
        assert!(saved.accepts(&saved, Check::Stopped));
    }
}
