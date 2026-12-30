//! Older FlyEnv runs have no .flyenv-release. The engine's own log identifies
//! both stores opened by the last server. Never infer the writer from a UI
//! selection, a package name or a version-specific stdout file.
use super::*;

mod boot;
mod state;
use boot::last_writer;
pub(super) use state::sibling;

#[cfg(test)]
mod tests;
use flyenv_platform::command::check_active;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::MetadataExt;

pub(super) fn unknown() -> Error {
    Error::new(
        "ownership",
        "Existing index has no verified release ownership",
    )
}

pub(crate) struct Existing {
    pub(super) stable: Arc<Stable>,
    db: File,
}

pub(crate) struct Stable {
    directory: File,
    state: state::Raft,
    meta: File,
}

impl Stable {
    // After the first successful run the standard release marker replaces
    // the log proof, never the checks on the separate state directory.
    pub(super) fn marked(root: &Path, data: &Path) -> Result<Self> {
        let owner = root.metadata()?.uid();
        for folder in data.ancestors().take_while(|p| *p != root) {
            private(folder, owner)?;
        }
        private(&data.join("meta"), owner)?;
        let stable = Self {
            directory: File::open(data)?,
            state: state::Raft::open(data, owner, None)?,
            meta: artifact(data, &data.join("meta/IDENTITY"), owner)?,
        };
        stable.check(data)?;
        Ok(stable)
    }
    pub(super) fn check(&self, data: &Path) -> Result<()> {
        same_file(&self.directory, data)?;
        self.state.check(data)?;
        same_file(&self.meta, &data.join("meta/IDENTITY"))
    }
}

fn private(path: &Path, owner: u32) -> Result<fs::Metadata> {
    let meta = path.symlink_metadata().map_err(|_| unknown())?;
    if meta.uid() != owner || meta.mode() & 0o022 != 0 || meta.is_symlink() {
        return Err(unknown());
    }
    Ok(meta)
}

fn artifact(root: &Path, path: &Path, owner: u32) -> Result<File> {
    let info = private(path, owner)?;
    if !info.is_file() || info.len() == 0 {
        return Err(unknown());
    }
    let file = File::open(files::checked_private_file(path, root)?)?;
    same_file(&file, path)?;
    Ok(file)
}

// A CURRENT file alone is not a RocksDB store. It must point to that
// store's own nonempty MANIFEST, and both stores predate the last exit.
fn store_identity(
    data: &Path,
    store: &str,
    owner: u32,
    end: std::time::SystemTime,
) -> Result<File> {
    let path = data.join(store);
    private(&path, owner)?;
    let current = artifact(data, &path.join("CURRENT"), owner)?;
    let mut line = String::new();
    (&current).take(64).read_to_string(&mut line)?;
    let name = line.strip_suffix('\n').ok_or_else(unknown)?;
    if !name
        .strip_prefix("MANIFEST-")
        .is_some_and(|n| !n.is_empty() && n.len() <= 20 && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(unknown());
    }
    let manifest = artifact(data, &path.join(name), owner)?;
    let identity = artifact(data, &path.join("IDENTITY"), owner)?;
    // RocksDB can flush its final MANIFEST edit after Typesense writes
    // "Bye.". The named manifest has to exist at exit, not be immutable.
    if current.metadata()?.modified()? > end
        || identity.metadata()?.modified()? > end
        || manifest.metadata()?.created()? > end
    {
        return Err(unknown());
    }
    Ok(identity)
}

fn same_file(held: &File, path: &Path) -> Result<()> {
    let old = held.metadata()?;
    let new = private(path, old.uid())?;
    if (old.dev(), old.ino()) != (new.dev(), new.ino()) || (new.is_file() && new.nlink() != 1) {
        return Err(unknown());
    }
    Ok(())
}

impl Existing {
    pub(super) fn verify(root: &Path, data: &Path, version: &str) -> Result<Self> {
        let owner = root.metadata()?.uid();
        for folder in data.ancestors().take_while(|p| *p != root) {
            private(folder, owner)?;
        }
        private(&root.join("log"), owner)?;
        let log = root.join("log/typesense.log");
        if !log.is_file() {
            return Err(unknown());
        }
        let file = artifact(root, &log, owner)?;
        let stamp = file.metadata()?;
        let end = stamp.modified()?;
        let index = Self {
            stable: Arc::new(Stable {
                directory: File::open(data)?,
                state: state::Raft::open(data, owner, Some(end))?,
                meta: store_identity(data, "meta", owner, end)?,
            }),
            db: store_identity(data, "db", owner, end)?,
        };
        let writer = last_writer(BufReader::new(&file), data)?.ok_or_else(unknown)?;
        same_file(&file, &log)?;
        let named = log.symlink_metadata()?;
        if (stamp.len(), end) != (named.len(), named.modified()?) {
            return Err(unknown());
        }
        if writer != version {
            return Err(super::different_version());
        }
        index.before_launch(data)?;
        Ok(index)
    }

    pub(super) fn before_launch(&self, data: &Path) -> Result<()> {
        self.stable.check(data)?;
        // Both desktop releases rebuild db from state during a normal start.
        // Pin the old db only until we hand the index to its verified writer.
        same_file(&self.db, &data.join("db/IDENTITY"))
    }

    pub(super) fn record(&self, data: &Path, version: &str) -> Result<()> {
        self.stable.check(data)?;
        super::private_index_tree(data)?;
        self.stable.state.verify_tree()?;
        // The authenticated server has proved its version and PID. A later
        // log rotation or Clear must not erase that knowledge.
        files::create_private_file(
            data,
            flyenv_core::release_claim::MARKER,
            || {
                self.stable.check(data)?;
                check_active().map_err(|e| Error::new("closing", e))
            },
            |file| Ok(writeln!(file, "{version}")?),
        )
    }
}
