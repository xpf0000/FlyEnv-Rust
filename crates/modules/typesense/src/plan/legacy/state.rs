//! Typesense replays Raft state into a new db on startup. Verify the source
//! of that replay independently from the stores recorded by store.cpp.
use super::*;
use std::time::SystemTime;

// Both 29.1 and 30.2 strip ASCII spaces from the Raft file URIs, but
// leave db and meta in the configured directory. Never chase a transformed
// ancestor or try to combine the state of two possible writers.
pub(in super::super) fn sibling(data: &Path) -> Result<Option<PathBuf>> {
    let parent = data.parent().ok_or_else(unknown)?;
    let name = data
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(unknown)?;
    if parent.as_os_str().as_encoded_bytes().contains(&b' ') {
        return Err(unknown());
    }
    if !name.contains(' ') {
        return Ok(None);
    }
    let compact = name.replace(' ', "");
    if matches!(
        compact.to_ascii_lowercase().as_str(),
        "" | "." | ".." | "log" | "home" | "runtime" | ".flyenv-release"
    ) {
        return Err(unknown());
    }
    Ok(Some(parent.join(compact)))
}

fn directory(path: &Path, owner: u32) -> Result<File> {
    if !private(path, owner)?.is_dir() {
        return Err(unknown());
    }
    File::open(path).map_err(Into::into)
}

fn unique(data: &Path, side: &Path) -> Result<()> {
    let parent = data.parent().ok_or_else(unknown)?;
    let own = data.join("state");
    if own.is_symlink() || own.try_exists()? {
        return Err(unknown());
    }
    let expected = side.symlink_metadata()?;
    let original = data.symlink_metadata()?;
    // Compare directory identities so a case-insensitive or normalizing
    // filesystem can't hide another spelling of the same compressed name.
    for entry in fs::read_dir(parent)? {
        let item = entry?;
        let filename = item.file_name();
        let Some(name) = filename.to_str() else {
            continue;
        };
        if !name.contains(' ') {
            continue;
        }
        let current = item.metadata()?;
        if (original.dev(), original.ino()) == (current.dev(), current.ino()) {
            continue;
        }
        let alias = parent.join(name.replace(' ', ""));
        if let Ok(actual) = alias.symlink_metadata()
            && (expected.dev(), expected.ino()) == (actual.dev(), actual.ino())
        {
            return Err(unknown());
        }
    }
    for item in fs::read_dir(side)? {
        if item?.file_name() != "state" {
            return Err(unknown());
        }
    }
    Ok(())
}

// Directory handles survive writes to log_meta/raft_meta and the normal
// replacement of db. No copy, link, second marker or persistent inode cache.
pub(crate) struct Raft {
    folders: Vec<(PathBuf, File)>,
    side: Option<PathBuf>,
}

impl Raft {
    pub(super) fn open(data: &Path, owner: u32, end: Option<SystemTime>) -> Result<Self> {
        let side = sibling(data)?;
        let mut folders = Vec::new();
        let mut hold = |path: PathBuf| -> Result<()> {
            let file = directory(&path, owner)?;
            folders.push((path, file));
            Ok(())
        };
        if let Some(path) = &side {
            hold(data.parent().ok_or_else(unknown)?.to_owned())?;
            hold(path.clone())?;
            unique(data, path)?;
            super::super::private_index_tree(path)?;
        }
        let state = side.as_deref().unwrap_or(data).join("state");
        hold(state.clone())?;
        for folder in ["log", "meta", "snapshot"] {
            hold(state.join(folder))?;
        }
        let proof = Self { folders, side };
        proof.files(data, end)?;
        Ok(proof)
    }

    fn files(&self, data: &Path, end: Option<SystemTime>) -> Result<()> {
        let state = self.side.as_deref().unwrap_or(data).join("state");
        let owner = data.metadata()?.uid();
        for name in ["meta/raft_meta", "log/log_meta"] {
            let info = artifact(&state, &state.join(name), owner)?.metadata()?;
            if let Some(end) = end
                && info.modified()? > end
            {
                return Err(unknown());
            }
        }
        Ok(())
    }

    pub(super) fn check(&self, data: &Path) -> Result<()> {
        for (path, held) in &self.folders {
            same_file(held, path)?;
        }
        if let Some(side) = &self.side {
            unique(data, side)?;
        }
        self.files(data, None)
    }
    pub(super) fn verify_tree(&self) -> Result<()> {
        if let Some(side) = &self.side {
            super::super::private_index_tree(side)?;
        }
        Ok(())
    }
}
