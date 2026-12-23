use super::{invalid, is_model_name, is_repo_id, revision_valid};
use flyenv_shared::Result;
use sha2::{Digest, Sha256};
use std::{
    ffi::{CString, OsStr},
    fs::{self, File},
    io,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    },
    path::{Component, Path, PathBuf},
};

pub(crate) fn absolute(path: &Path) -> Result<()> {
    if !path.is_absolute()
        || path.to_str().is_none()
        || path.components().any(|part| part == Component::ParentDir)
    {
        return Err(invalid(
            "Select an absolute model path without parent components",
        ));
    }
    Ok(())
}

pub(crate) fn relative<'a>(root: &Path, path: &'a Path) -> Result<&'a Path> {
    absolute(root)?;
    absolute(path)?;
    path.strip_prefix(root)
        .ok()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| invalid("Selected model path must be a child of the plugin model root"))
}

pub fn validate_custom_root(path: &Path) -> Result<()> {
    absolute(path)?;
    if !fs::metadata(path)?.is_dir() {
        return Err(invalid("Select an existing models directory"));
    }
    Ok(())
}

pub fn resolve_root(owner: &Path, custom: Option<&Path>, create: bool) -> Result<PathBuf> {
    let root = custom
        .map(Path::to_owned)
        .unwrap_or_else(|| owner.join("models"));
    absolute(&root)?;
    if create {
        fs::create_dir_all(&root)?;
    }
    match fs::canonicalize(&root) {
        Ok(root) => Ok(root),
        Err(e) if !create && super::missing(&e) => Ok(root),
        Err(e) => Err(e.into()),
    }
}

fn name(s: &OsStr) -> io::Result<CString> {
    CString::new(s.as_bytes()).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))
}

fn open_at(parent: &File, component: &OsStr, extra: libc::c_int) -> io::Result<File> {
    let name = name(component)?;
    // SAFETY: the file descriptor is open and the name is a live nul-terminated string.
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK | extra,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: openat succeeded and returned a new, owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn open_dir(root: &Path) -> io::Result<File> {
    let mut dir = File::open("/")?;
    for component in root.components() {
        match component {
            Component::Normal(name) => dir = open_at(&dir, name, libc::O_DIRECTORY)?,
            Component::RootDir => (),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Invalid directory",
                ));
            }
        }
    }
    Ok(dir)
}

fn regular(dir: &File, name: &OsStr) -> io::Result<File> {
    let file = open_at(dir, name, 0)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Not a regular file",
        ));
    }
    Ok(file)
}

pub(crate) fn open_absolute_file(path: &Path) -> io::Result<File> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Not a regular file",
        ));
    };
    regular(&open_dir(parent)?, name)
}

pub(super) struct Entry {
    dir: File,
    name: CString,
    relative: PathBuf,
}

impl Entry {
    pub(super) fn new(root: &Path, path: &Path) -> Result<Self> {
        let relative = relative(root, path)?.to_owned();
        let filename = path
            .file_name()
            .ok_or_else(|| invalid("Invalid model filename"))?;
        let parent = path
            .parent()
            .ok_or_else(|| invalid("Invalid model directory"))?;
        Ok(Self {
            dir: open_dir(parent)?,
            name: name(filename)?,
            relative,
        })
    }

    pub(super) fn relative(&self) -> &Path {
        &self.relative
    }

    pub(super) fn open(&self) -> io::Result<File> {
        regular(&self.dir, OsStr::from_bytes(self.name.as_bytes()))
    }

    fn sidecar(&self) -> io::Result<CString> {
        let mut name = self.name.as_bytes().to_vec();
        name.extend_from_slice(b".flyenv.json");
        CString::new(name).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))
    }

    pub(super) fn open_sidecar(&self) -> io::Result<File> {
        regular(&self.dir, OsStr::from_bytes(self.sidecar()?.as_bytes()))
    }

    pub(super) fn remove(&self, sidecar: bool) -> io::Result<()> {
        let sidecar_name;
        let name = if sidecar {
            sidecar_name = self.sidecar()?;
            &sidecar_name
        } else {
            &self.name
        };
        // SAFETY: the descriptor is open and the filename remains allocated.
        // unlinkat removes a file or symlink itself and never recurses into directories.
        if unsafe { libc::unlinkat(self.dir.as_raw_fd(), name.as_ptr(), 0) } == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() == io::ErrorKind::NotFound {
            return Ok(());
        }
        Err(e)
    }
}

fn mkdir_at(parent: &File, component: &OsStr) -> io::Result<File> {
    let name = name(component)?;
    // SAFETY: the descriptor is open and name is nul-terminated.
    if unsafe { libc::mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o700) } != 0 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::AlreadyExists {
            return Err(e);
        }
    }
    open_at(parent, component, libc::O_DIRECTORY)
}

pub fn download_path(root: &Path, repo: &str, revision: &str, path: &str) -> Result<PathBuf> {
    if !is_repo_id(repo) || !revision_valid(revision) || !is_model_name(path) {
        return Err(invalid("Only public GGUF model downloads are supported"));
    }
    absolute(root)?;
    let (parent, basename) = path.rsplit_once('/').unwrap_or(("", path));
    let group = serde_json::json!([repo, revision, parent]).to_string();
    let group = format!("{:x}", Sha256::digest(group.as_bytes()));
    let root = fs::canonicalize(root)?;
    let hub = mkdir_at(&open_dir(&root)?, OsStr::new("hub-files"))?;
    mkdir_at(&hub, OsStr::new(&group))?;
    Ok(root.join("hub-files").join(group).join(basename))
}

struct StagedFile {
    directory: File,
    file: File,
    name: CString,
}

impl StagedFile {
    fn new(directory: &File, name: CString) -> io::Result<Self> {
        let directory = directory.try_clone()?;
        // SAFETY: the live directory descriptor and nul-terminated name are valid.
        let fd = unsafe {
            libc::openat(
                directory.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDWR | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                0o600,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            directory,
            // SAFETY: successful openat created an owned fd, transferred once here.
            file: unsafe { File::from_raw_fd(fd) },
            name,
        })
    }

    fn matches(&self, name: &CString) -> io::Result<bool> {
        use std::os::unix::fs::MetadataExt;
        let expected = self.file.metadata()?;
        let found = regular(&self.directory, OsStr::from_bytes(name.as_bytes()))?.metadata()?;
        Ok((expected.dev(), expected.ino()) == (found.dev(), found.ino()))
    }

    fn activate(&self, destination: &CString) -> io::Result<()> {
        if !self.matches(&self.name)? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Staged model file changed",
            ));
        }
        let fd = self.directory.as_raw_fd();
        // SAFETY: both names are live nul-terminated strings and fd is valid.
        // linkat does not replace an existing destination or follow a source link.
        if unsafe { libc::linkat(fd, self.name.as_ptr(), fd, destination.as_ptr(), 0) } == 0 {
            if self.matches(destination)? {
                Ok(())
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Published model file changed",
                ))
            }
        } else {
            Err(io::Error::last_os_error())
        }
    }

    fn remove_if_owned(&self, name: &CString) -> io::Result<()> {
        if !matches!(self.matches(name), Ok(true)) {
            return Ok(());
        }
        // SAFETY: the descriptor is owned and the validated filename is live.
        if unsafe { libc::unlinkat(self.directory.as_raw_fd(), name.as_ptr(), 0) } != 0 {
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::NotFound {
                return Err(e);
            }
        }
        Ok(())
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if let Err(error) = self.remove_if_owned(&self.name) {
            eprintln!("Could not remove staged model file: {error}");
        }
    }
}

/// Descriptor-relative publication of a model and its sidecar. Only the
/// confirmed target names can become visible, with rollback of our own file
/// if metadata publication fails.
pub(crate) struct ModelStage {
    entry: Entry,
    parent: PathBuf,
    payload: StagedFile,
}

impl ModelStage {
    pub(crate) fn new(root: &Path, destination: &Path) -> Result<Self> {
        let entry = Entry::new(root, destination)?;
        match entry.open() {
            Ok(_) => return Err(invalid("Model file already exists")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let mut random = [0u8; 16];
        // SAFETY: the buffer is writable for all 16 bytes.
        unsafe { libc::arc4random_buf(random.as_mut_ptr().cast(), random.len()) };
        let token = u128::from_be_bytes(random);
        let name = name(OsStr::new(&format!(".model-{token:032x}.part")))?;
        let payload = StagedFile::new(&entry.dir, name)?;
        Ok(Self {
            entry,
            parent: destination
                .parent()
                .ok_or_else(|| invalid("Invalid model directory"))?
                .into(),
            payload,
        })
    }

    pub(crate) fn payload(&self) -> io::Result<File> {
        self.payload.file.try_clone()
    }

    pub(crate) fn publish(self, metadata: &[u8]) -> Result<()> {
        use std::{io::Write, os::unix::fs::MetadataExt};
        let verify_parent = || {
            let expected = self.entry.dir.metadata()?;
            let actual = open_dir(&self.parent)?.metadata()?;
            if (expected.dev(), expected.ino()) != (actual.dev(), actual.ino()) {
                return Err(invalid("Model target directory changed"));
            }
            Ok(())
        };
        let mut name = self.payload.name.as_bytes().to_vec();
        name.extend_from_slice(b".flyenv.json");
        let name = CString::new(name).map_err(invalid)?;
        let mut sidecar = StagedFile::new(&self.entry.dir, name)?;
        sidecar.file.write_all(metadata)?;
        sidecar.file.sync_all()?;
        verify_parent()?;
        let metadata_name = self.entry.sidecar()?;
        let published = self
            .payload
            .activate(&self.entry.name)
            .and_then(|_| sidecar.activate(&metadata_name))
            .map_err(flyenv_shared::Error::from)
            .and_then(|_| verify_parent());
        if let Err(error) = published {
            let sidecar_cleanup = sidecar.remove_if_owned(&metadata_name);
            let model_cleanup = self.payload.remove_if_owned(&self.entry.name);
            if let Err(cleanup) = sidecar_cleanup.and(model_cleanup) {
                return Err(invalid(format!(
                    "{error}; failed to roll back model publication: {cleanup}"
                )));
            }
            return Err(error);
        }
        Ok(())
    }
}
