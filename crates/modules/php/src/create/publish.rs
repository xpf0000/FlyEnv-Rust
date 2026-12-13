//! Publish Composer's output into the selected directory. The PTY owner calls
//! finish only after success. A retry can merge the remaining entries.
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use rustix::fs::{
    AtFlags, Dir, FileType, Mode, OFlags, RenameFlags, Stat, fstat, open, openat, renameat_with,
    statat, unlinkat,
};
use std::{
    ffi::OsStr,
    fs::File,
    io::{self, Read, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

const STAGING: &str = "flyenv-create-project";
const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOFOLLOW_ANY);

fn conflict(path: &Path) -> Error {
    Error::new(
        "conflict",
        format!("Project entry already exists: {}", path.display()),
    )
}

fn changed() -> Error {
    Error::new("conflict", "PHP project directory changed during creation")
}

fn same(a: &Stat, b: &Stat) -> bool {
    (a.st_dev, a.st_ino) == (b.st_dev, b.st_ino)
}

struct Directory {
    path: PathBuf,
    file: File,
}

impl Directory {
    fn selected(path: &Path) -> io::Result<Self> {
        if !path.is_absolute() || path.parent().is_none() || path.canonicalize()? != path {
            return Err(io::Error::other("Select a canonical project directory"));
        }
        Ok(Self {
            path: path.into(),
            file: File::from(open(path, DIRECTORY, Mode::empty())?),
        })
    }

    fn entry(&self, name: &OsStr) -> io::Result<Option<Stat>> {
        match statat(&self.file, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => Ok(Some(stat)),
            Err(rustix::io::Errno::NOENT) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn child(&self, name: &OsStr, expected: &Stat) -> Result<Self> {
        let file = File::from(
            openat(&self.file, name, DIRECTORY, Mode::empty()).map_err(io::Error::from)?,
        );
        if expected.st_dev != fstat(&self.file).map_err(io::Error::from)?.st_dev
            || !same(&fstat(&file).map_err(io::Error::from)?, expected)
        {
            return Err(changed());
        }
        Ok(Self {
            path: self.path.join(name),
            file,
        })
    }

    fn verify(&self) -> Result<()> {
        check_active()?;
        let current = open(&self.path, DIRECTORY, Mode::empty()).map_err(io::Error::from)?;
        if !same(
            &fstat(&current).map_err(io::Error::from)?,
            &fstat(&self.file).map_err(io::Error::from)?,
        ) {
            return Err(changed());
        }
        Ok(())
    }

    fn remove_empty(&self, name: &OsStr, child: &Self) -> Result<()> {
        self.verify()?;
        child.verify()?;
        unlinkat(&self.file, name, AtFlags::REMOVEDIR).map_err(io::Error::from)?;
        Ok(())
    }
}

fn merge(source: &Directory, target: &Directory) -> Result<()> {
    // Snapshot the names before the first rename. Iterating a directory while
    // mutating it can skip entries. A late addition prevents the final rmdir.
    let mut entries = Dir::read_from(&source.file)
        .map_err(io::Error::from)?
        .collect::<rustix::io::Result<Vec<_>>>()
        .map_err(io::Error::from)?;
    entries.sort_unstable_by(|a, b| a.file_name().cmp(b.file_name()));
    for entry in entries {
        let name = entry.file_name().to_bytes();
        if matches!(name, b"." | b"..") {
            continue;
        }
        let name = OsStr::from_bytes(name);
        source.verify()?;
        target.verify()?;
        let from = source.entry(name)?.ok_or_else(changed)?;
        if from.st_ino != entry.ino() {
            return Err(changed());
        }
        if let Some(to) = target.entry(name)? {
            // Also reject a nested flyenv-create-project that would merge
            // into its own parent on a case-insensitive volume.
            if FileType::from_raw_mode(from.st_mode) != FileType::Directory
                || FileType::from_raw_mode(to.st_mode) != FileType::Directory
                || same(&to, &fstat(&source.file).map_err(io::Error::from)?)
            {
                return Err(conflict(&target.path.join(name)));
            }
            let nested = source.child(name, &from)?;
            let destination = target.child(name, &to)?;
            merge(&nested, &destination)?;
            destination.verify()?;
            source.remove_empty(name, &nested)?;
        } else {
            // Move a symlink as an entry, without reading its target.
            renameat_with(
                &source.file,
                name,
                &target.file,
                name,
                RenameFlags::NOREPLACE,
            )
            .map_err(io::Error::from)?;
            if !target.entry(name)?.is_some_and(|after| same(&after, &from)) {
                return Err(changed());
            }
        }
    }
    Ok(())
}

fn random_hex() -> io::Result<String> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

// Publish a complete file or none. Never truncate a file or follow a link
// created after the absence check. Only clean up our own temporary inode.
fn create(dir: &Directory, name: &OsStr, bytes: &[u8]) -> Result<()> {
    dir.verify()?;
    let temp = format!(".flyenv-{}.tmp", random_hex()?);
    let scratch = OsStr::new(&temp);
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let mut file = File::from(
        openat(&dir.file, scratch, flags, Mode::RUSR | Mode::WUSR).map_err(io::Error::from)?,
    );
    let identity = fstat(&file).map_err(io::Error::from)?;
    let ours = || {
        dir.entry(scratch)
            .is_ok_and(|entry| entry.is_some_and(|st| same(&st, &identity)))
    };
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        dir.verify()?;
        if !ours() {
            return Err(changed());
        }
        renameat_with(&dir.file, scratch, &dir.file, name, RenameFlags::NOREPLACE)
            .map_err(io::Error::from)?;
        if !dir.entry(name)?.is_some_and(|st| same(&st, &identity)) {
            return Err(changed());
        }
        Ok(())
    })();
    if result.is_err() && ours() {
        let _ = unlinkat(&dir.file, scratch, AtFlags::empty());
    }
    result
}

fn selected(folder: &super::Folder) -> Result<Directory> {
    use std::os::unix::fs::MetadataExt;
    let dir = Directory::selected(&folder.path)?;
    let m = dir.file.metadata()?;
    if (m.dev(), m.ino()) != folder.identity {
        return Err(changed());
    }
    Ok(dir)
}
pub(super) struct Plan {
    root: Directory,
    staging: Directory,
    laravel: bool,
}
impl Plan {
    pub(super) fn capture(folder: &super::Folder, framework: &str) -> Result<Self> {
        let root = selected(folder)?;
        let name = OsStr::new(STAGING);
        let expected = root.entry(name)?.ok_or_else(|| {
            Error::new("missing", "Composer did not create flyenv-create-project")
        })?;
        let staging = root.child(name, &expected)?;
        Ok(Self {
            root,
            staging,
            laravel: framework == "laravel",
        })
    }
    pub(super) fn finish(&self) -> Result<()> {
        self.root.verify()?;
        self.staging.verify()?;
        merge(&self.staging, &self.root)?;
        let env = OsStr::new(".env");
        if self.laravel && self.root.entry(env)?.is_none() {
            let contents = format!("APP_DEBUG=true\nAPP_KEY={}", random_hex()?);
            create(&self.root, env, contents.as_bytes())?;
        }
        self.root.remove_empty(OsStr::new(STAGING), &self.staging)
    }
}

pub(super) fn write_wordpress(folder: &super::Folder, version: &str) -> Result<()> {
    let directory = &folder.path;
    let root = selected(folder)?;
    let name = OsStr::new("composer.json");
    let bytes = format!(
        r#"{{
  "require": {{
    "johnpbloch/wordpress": {}
  }},
  "config": {{
    "allow-plugins": {{
      "johnpbloch/wordpress-core-installer": true
    }}
  }}
}}
"#,
        serde_json::Value::from(version)
    );
    let Some(existing) = root.entry(name)? else {
        return create(&root, name, bytes.as_bytes());
    };
    // Allow an exact retry after a failed Composer invocation, without
    // accepting a project manifest that would run unrelated plugins/scripts.
    let collision = || conflict(&directory.join(name));
    if FileType::from_raw_mode(existing.st_mode) != FileType::RegularFile
        || existing.st_size != bytes.len() as i64
        || existing.st_nlink != 1
    {
        return Err(collision());
    }
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = File::from(openat(&root.file, name, flags, Mode::empty()).map_err(io::Error::from)?);
    if !same(&existing, &fstat(&file).map_err(io::Error::from)?) {
        return Err(changed());
    }
    let mut actual = Vec::new();
    file.take(bytes.len() as u64 + 1).read_to_end(&mut actual)?;
    root.verify()?;
    if actual != bytes.as_bytes() || !root.entry(name)?.is_some_and(|st| same(&existing, &st)) {
        return Err(collision());
    }
    Ok(())
}
