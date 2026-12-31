//! The original fork always reused server/rnacos/data, including across releases.
//! A first reopen is a candidate until this exact child confirms HTTP readiness.
use super::*;
use flyenv_core::desktop_store::{self, History};
use std::sync::OnceLock;

pub(crate) struct Original {
    store: Store,
    history: History,
    bound: OnceLock<()>,
}

fn launched(text: &str, version: &str, data: &Path) -> bool {
    let Some((_, last)) = text
        .rsplit_once("\nversion:")
        .or_else(|| text.strip_prefix("version:").map(|s| ("", s)))
    else {
        return false;
    };
    let mut lines = last.lines();
    let Some(v) = lines.next().and_then(|l| l.split_once(", RUST_LOG:")) else {
        return false;
    };
    let Some(dir) = lines.next().and_then(|l| l.strip_prefix("data dir:")) else {
        return false;
    };
    #[cfg(windows)]
    let dir = flyenv_platform::discovery::windows::external_path(dir);
    #[cfg(windows)]
    let expected = flyenv_platform::discovery::windows::external_path(&data.to_string_lossy());
    #[cfg(windows)]
    let data = Path::new(&expected);
    if version != v.0 || Path::new(&dir) != data {
        return false;
    }
    for line in lines {
        if line.starts_with("data dir:") {
            return false;
        }
        if line == "rnacos started" {
            return true;
        }
    }
    false
}

pub(super) fn available(data: &Path) -> Result<()> {
    desktop_store::open_file(&data.join("db_lock"))?
        .try_lock()
        .map_err(|_| Error::new("inUse", "R-Nacos data is in use"))?;
    Ok(())
}

pub(super) fn raft(data: &Path) -> Result<Store> {
    desktop_store::check_tree(data)?;
    let mut store = inspect(data)?;
    store.original_lock = Some(identity(&data.join("db_lock"))?);
    // The eight-byte Raft cursor precedes a length-delimited index. The
    // cursor is a log position, not a byte count.
    let mut index = desktop_store::open_file(&data.join("index"))?;
    // Both desktop releases initialize a fresh file in place at <= 20 bytes.
    if index.metadata()?.len() <= 20 {
        return Err(invalid());
    }
    let mut prefix = [0; 8];
    index.read_exact(&mut prefix)?;
    let mut length = 0u64;
    for shift in (0..35).step_by(7) {
        let mut byte = [0];
        index.read_exact(&mut byte)?;
        if shift == 28 && byte[0] > 15 {
            return Err(invalid());
        }
        length |= u64::from(byte[0] & 127) << shift;
        if byte[0] < 128 {
            break;
        }
    }
    use std::io::Seek;
    if length == 0 || index.stream_position()? + length > index.metadata()?.len() {
        return Err(invalid());
    }
    // LogInnerManager preallocates at least one MiB and reserves the
    // first 4096 bytes for the big-endian file header and index.
    for (number, (_, size)) in &store.segments {
        if *size < 1024 * 1024 {
            return Err(invalid());
        }
        let mut head = [0; 32];
        desktop_store::open_file(&data.join(format!("log_{number}")))?.read_exact(&mut head)?;
        if &head[..4] != b"B16D" || u16::from_be_bytes([head[22], head[23]]) != 4096 {
            return Err(invalid());
        }
    }
    Ok(store)
}

impl RnacosModule {
    pub(crate) fn planned_data(
        &self,
        bin: &Path,
        version: &str,
    ) -> Result<(PathBuf, Option<Original>)> {
        let marker = self.owner.path.join("data.identity");
        let private = self.owner.path.join("data");
        if !marker.is_symlink()
            && !marker.try_exists()?
            && !private.is_symlink()
            && !private.try_exists()?
            && lock(&self.runtime)?.is_none()
        {
            let data = self.file_root()?.join("data");
            if !data.is_symlink() && data.is_dir() && fs::read_dir(&data)?.next().is_some() {
                let original = Original::read(self, bin, version, &data)?;
                return Ok((data, Some(original)));
            }
        }
        Ok((self.check_directory()?, None))
    }
}

impl Original {
    fn layout(m: &RnacosModule, bin: &Path, version: &str, data: &Path) -> Result<PathBuf> {
        let root = desktop_store::installation(&m.owner.path, bin, version)?;
        if root != m.file_root()? || data != root.join("data") || data.starts_with(&m.owner.path) {
            return Err(invalid());
        }
        for name in ["data", "data.identity"] {
            let path = m.owner.path.join(name);
            if path.is_symlink() || path.try_exists()? {
                return Err(invalid());
            }
        }
        desktop_store::trusted(&root)?;
        Ok(root)
    }

    fn read(m: &RnacosModule, bin: &Path, version: &str, data: &Path) -> Result<Self> {
        let root = Self::layout(m, bin, version, data)?;
        let store = raft(data)?;
        available(data)?;
        let history = History::read(&root, |_| true, |v, text| launched(text, v, data))
            .map_err(|_| invalid())?;
        Ok(Self {
            store,
            history,
            bound: OnceLock::new(),
        })
    }
}

impl plan::Plan {
    pub(crate) fn pending(&self) -> Option<&Original> {
        self.original.as_ref().filter(|o| o.bound.get().is_none())
    }

    pub(crate) fn before_spawn(&self, m: &RnacosModule) -> Result<()> {
        if let Some(saved) = self.pending() {
            let now = Original::read(m, &self.bin, &self.install.version, &self.data)?;
            if saved.store != now.store || saved.history != now.history {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub(crate) fn bind_data(&self, m: &RnacosModule) -> Result<()> {
        let Some(saved) = self.pending() else {
            return m.remember_data();
        };
        let current = raft(&self.data)?;
        if !saved.store.accepts(&current, Check::Running) {
            return Err(invalid());
        }
        let bytes = serde_json::to_vec(&current).map_err(|_| invalid())?;
        files::create_private_file(
            &m.owner.path,
            "data.identity",
            || {
                flyenv_platform::command::check_active()?;
                self.require_current(m)?;
                Original::layout(m, &self.bin, &self.install.version, &self.data)?;
                if current != raft(&self.data)? {
                    return Err(invalid());
                }
                Ok(())
            },
            |file| {
                file.write_all(&bytes)?;
                file.sync_all()?;
                Ok(())
            },
        )?;
        saved.bound.set(()).map_err(|_| invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_invocation_must_identify_the_shared_store_and_release() {
        let data = Path::new("/server/rnacos/data");
        let ok = "version:0.8.6, RUST_LOG:info\ndata dir:/server/rnacos/data\nallocator: system default\nrnacos started\n";
        assert!(launched(ok, "0.8.6", data));
        assert!(!launched(ok, "0.7.10", data));
        assert!(!launched(
            &format!("{ok}version:0.8.6, RUST_LOG:info\n"),
            "0.8.6",
            data
        ));
        assert!(!launched(&ok.replace("/data", "/data2"), "0.8.6", data));
        assert!(!launched(
            &ok.replace("allocator:", "version:"),
            "0.8.6",
            data
        ));
    }
}
