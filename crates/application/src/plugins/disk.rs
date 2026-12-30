//! Read via directory descriptors and revalidate each observed name before publishing a result.
use flyenv_shared::{Error, Result, lock};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, Stat, fstat, open, openat, statat};
use std::{
    cell::RefCell,
    ffi::OsStr,
    fs::File,
    io::{ErrorKind, Read},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::Mutex,
};

const DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const MAX_NAMES: usize = 4096;

fn changed() -> Error {
    Error::new(
        "ownership",
        "Plugin directory or installation file identity changed",
    )
}
fn io(e: rustix::io::Errno) -> Error {
    std::io::Error::from(e).into()
}

#[derive(Clone, Copy, PartialEq)]
struct Stamp {
    dev: u64,
    ino: u64,
    size: i64,
    ctime: i64,
    nanos: u64,
    links: u64,
}
impl From<Stat> for Stamp {
    #[allow(
        clippy::unnecessary_cast,
        reason = "stat fields vary in width and signedness across Unix targets"
    )]
    fn from(st: Stat) -> Self {
        Self {
            dev: st.st_dev as u64,
            ino: st.st_ino as u64,
            size: st.st_size as i64,
            ctime: st.st_ctime as i64,
            nanos: st.st_ctime_nsec as u64,
            links: st.st_nlink as u64,
        }
    }
}

#[cfg(target_os = "macos")]
mod desktop;
mod identity;
#[cfg(target_os = "macos")]
mod protection;

pub(super) struct Anchor {
    #[cfg(target_os = "macos")]
    desktop: desktop::Location,
    path: PathBuf,
    identity: Mutex<Option<File>>,
    plugins: Mutex<Option<File>>,
}
impl Anchor {
    pub(super) fn new(path: &Path) -> Self {
        // A supplied data root may have platform aliases in its parents (e.g. macOS /tmp).
        let path = path
            .parent()
            .and_then(|p| p.canonicalize().ok())
            .zip(path.file_name())
            .map_or_else(|| path.to_owned(), |(p, n)| p.join(n));
        let file = open(&path, DIR, Mode::empty()).ok().map(File::from);
        Self {
            path,
            #[cfg(target_os = "macos")]
            desktop: desktop::Location::Private,
            identity: Mutex::new(file),
            plugins: Mutex::new(None),
        }
    }
    pub(super) fn inspect<T: Default>(&self, run: impl FnOnce(&Scope) -> Result<T>) -> Result<T> {
        #[cfg(target_os = "macos")]
        if let desktop::Location::Unavailable(error) = &self.desktop {
            return Err(error.clone());
        }
        let mut identity = lock(&self.identity)?;
        let current = match open(&self.path, DIR, Mode::empty()) {
            Ok(fd) => File::from(fd),
            Err(e) if e == rustix::io::Errno::NOENT && identity.is_none() => {
                return Ok(Default::default());
            }
            Err(e) => return Err(io(e)),
        };
        let expected = identity.get_or_insert(current.try_clone()?);
        if object(expected)? != object(&current)? {
            return Err(changed());
        }
        let mut bound = lock(&self.plugins)?;
        let verify_plugins = |dir: &File, bound: &mut Option<File>| -> Result<()> {
            match openat(dir, "plugins", DIR, Mode::empty()) {
                Ok(fd) => {
                    let found = File::from(fd);
                    if let Some(previous) = bound {
                        if object(previous)? != object(&found)? {
                            return Err(changed());
                        }
                    } else {
                        *bound = Some(found);
                    }
                    Ok(())
                }
                Err(e) if e == rustix::io::Errno::NOENT && bound.is_none() => Ok(()),
                Err(_) => Err(changed()),
            }
        };
        verify_plugins(&current, &mut bound)?;
        let scope = Scope {
            #[cfg(target_os = "macos")]
            desktop: self.desktop.clone(),
            base: current,
            root: self.path.clone(),
            plugins: RefCell::new(bound.as_ref().map(File::try_clone).transpose()?),
            committed: Default::default(),
            moved: Default::default(),
            seen: RefCell::new(Vec::new()),
            names: RefCell::new(0),
        };
        let result = run(&scope)?;
        let verification = scope
            .verify()
            .and_then(|()| verify_plugins(&scope.base, &mut bound));
        if let Err(error) = verification {
            if !scope.committed.get() {
                return Err(error);
            }
            // The registry rename is final. A subsequent race is diagnostic,
            // never evidence that the caller should undo an installed package.
            tracing::warn!(
                code = error.code,
                "Plugin state committed but final verification failed"
            );
        }
        Ok(result)
    }
}
fn object(file: &File) -> Result<(u64, u64)> {
    let s = Stamp::from(fstat(file).map_err(io)?);
    Ok((s.dev, s.ino))
}

pub(super) struct Scope {
    #[cfg(target_os = "macos")]
    desktop: desktop::Location,
    base: File,
    root: PathBuf,
    plugins: RefCell<Option<File>>,
    committed: std::cell::Cell<bool>,
    moved: RefCell<Vec<(PathBuf, File)>>,
    seen: RefCell<Vec<(PathBuf, Option<Stamp>)>>,
    names: RefCell<usize>,
}
impl Scope {
    fn parent(&self, path: &Path) -> Result<File> {
        let mut dir = self.base.try_clone()?;
        for part in path.components() {
            let std::path::Component::Normal(part) = part else {
                return Err(changed());
            };
            dir = File::from(openat(&dir, part, DIR, Mode::empty()).map_err(io)?);
        }
        Ok(dir)
    }
    fn lookup(&self, path: &Path) -> Result<Option<Stat>> {
        let parent = self.parent(path.parent().ok_or_else(changed)?)?;
        let name = path.file_name().ok_or_else(changed)?;
        match statat(&parent, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) => Ok(Some(st)),
            Err(e) if e == rustix::io::Errno::NOENT => Ok(None),
            Err(e) => Err(io(e)),
        }
    }
    fn observe(&self, path: &Path) -> Result<Option<Stat>> {
        let st = self.lookup(path)?;
        self.seen
            .borrow_mut()
            .push((path.to_owned(), st.map(Stamp::from)));
        Ok(st)
    }
    pub(super) fn directory_identity(&self, path: &Path) -> Result<(u64, u64)> {
        object(&self.parent(path)?)
    }
    pub(super) fn exists(&self, path: &Path) -> Result<bool> {
        Ok(self.observe(path)?.is_some())
    }
    pub(super) fn folders(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let stat = self
            .observe(path)?
            .ok_or_else(|| std::io::Error::from(ErrorKind::NotFound))?;
        if FileType::from_raw_mode(stat.st_mode) != FileType::Directory {
            return Err(changed());
        }
        let dir = self.parent(path)?;
        if Stamp::from(fstat(&dir).map_err(io)?) != Stamp::from(stat) {
            return Err(changed());
        }
        let mut out = Vec::new();
        for entry in Dir::read_from(&dir).map_err(io)? {
            let entry = entry.map_err(io)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if name.as_bytes().starts_with(b".") {
                continue;
            }
            let mut count = self.names.borrow_mut();
            *count += 1;
            if *count > MAX_NAMES {
                return Err(Error::new(
                    "catalog_size",
                    "Local plugin catalog has too many entries",
                ));
            }
            let kind = match entry.file_type() {
                FileType::Unknown => FileType::from_raw_mode(
                    statat(&dir, name, AtFlags::SYMLINK_NOFOLLOW)
                        .map_err(io)?
                        .st_mode,
                ),
                known => known,
            };
            if kind == FileType::Directory {
                out.push(path.join(name))
            }
        }
        out.sort();
        Ok(out)
    }
    pub(super) fn regular(&self, path: &Path) -> Result<()> {
        let st = self
            .observe(path)?
            .ok_or_else(|| std::io::Error::from(ErrorKind::NotFound))?;
        if FileType::from_raw_mode(st.st_mode) != FileType::RegularFile || st.st_nlink != 1 {
            return Err(changed());
        }
        Ok(())
    }
    pub(super) fn text(&self, path: &Path, max: u64) -> Result<String> {
        self.regular(path)?;
        let dir = self.parent(path.parent().ok_or_else(changed)?)?;
        let name = path.file_name().ok_or_else(changed)?;
        let file = File::from(
            openat(
                &dir,
                name,
                OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOFOLLOW,
                Mode::empty(),
            )
            .map_err(io)?,
        );
        let meta = fstat(&file).map_err(io)?;
        if !matches!(self.lookup(path)?,Some(st) if Stamp::from(st)==Stamp::from(meta))
            || FileType::from_raw_mode(meta.st_mode) != FileType::RegularFile
            || meta.st_nlink != 1
        {
            return Err(changed());
        }
        if meta.st_size < 0 || meta.st_size as u64 > max {
            return Err(Error::new("size", "Plugin metadata exceeds the file limit"));
        }
        let mut bytes = vec![];
        file.take(max + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > max {
            return Err(Error::new("size", "Plugin metadata exceeds the file limit"));
        }
        String::from_utf8(bytes).map_err(|_| Error::new("format", "Plugin metadata must be UTF-8"))
    }
    fn verify_root(&self) -> Result<()> {
        let current = File::from(open(&self.root, DIR, Mode::empty()).map_err(io)?);
        if object(&self.base)? != object(&current)? {
            return Err(changed());
        }
        if let Some(plugins) = self.plugins.borrow().as_ref()
            && object(plugins)? != object(&self.parent(Path::new("plugins"))?)?
        {
            return Err(changed());
        }
        Ok(())
    }

    fn verify(&self) -> Result<()> {
        self.verify_root()?;
        for (path, expected) in self.moved.borrow().iter() {
            if object(expected)? != object(&self.parent(path)?)? {
                return Err(changed());
            }
        }
        for (path, before) in self.seen.borrow().iter() {
            if self.lookup(path)?.map(Stamp::from) != *before {
                return Err(changed());
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod transaction;
