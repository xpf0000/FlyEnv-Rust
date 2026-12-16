//! Official .flyenv-plugin packages are 7z archives. libarchive only decodes
//! memory. It never receives a destination, runs a helper or restores metadata.
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, mkdirat, open, openat, statat};
use std::{
    collections::BTreeMap,
    ffi::{CStr, OsStr, c_char, c_int, c_void},
    fs::File,
    io::{self, Write},
    marker::PhantomData,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    ptr,
};

#[cfg(test)]
mod tests;

const MAX_BYTES: usize = 250 * 1024 * 1024;
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
const MAX_ITEMS: usize = 10_000;
const DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC);

fn invalid() -> Error {
    Error::new("pluginArchive", "Invalid or unsafe plugin archive")
}
fn limit() -> Error {
    Error::new(
        "pluginArchive",
        "Plugin archive exceeds the allowed size or entry count",
    )
}

// macOS libarchive. Keep raw pointers confined to the lifetime of one reader.
// Select the macOS SDK install name even if a package manager also exports libarchive.
#[link(name = "archive.2")]
unsafe extern "C" {
    fn archive_read_new() -> *mut c_void;
    fn archive_read_support_format_7zip(reader: *mut c_void) -> c_int;
    fn archive_read_open_memory(reader: *mut c_void, bytes: *const c_void, size: usize) -> c_int;
    fn archive_read_next_header(reader: *mut c_void, entry: *mut *mut c_void) -> c_int;
    fn archive_read_data(reader: *mut c_void, buffer: *mut c_void, capacity: usize) -> isize;
    fn archive_read_free(reader: *mut c_void) -> c_int;
    fn archive_entry_pathname_utf8(entry: *mut c_void) -> *const c_char;
    fn archive_entry_filetype(entry: *mut c_void) -> u16;
    fn archive_entry_hardlink(entry: *mut c_void) -> *const c_char;
    fn archive_entry_symlink(entry: *mut c_void) -> *const c_char;
    fn archive_entry_size_is_set(entry: *mut c_void) -> c_int;
    fn archive_entry_size(entry: *mut c_void) -> i64;
    fn archive_entry_is_encrypted(entry: *mut c_void) -> c_int;
}

struct Reader<'a>(*mut c_void, PhantomData<&'a [u8]>);
impl Drop for Reader<'_> {
    fn drop(&mut self) {
        // SAFETY: Reader exclusively owns one non-null archive handle.
        unsafe {
            archive_read_free(self.0);
        }
    }
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self> {
        // SAFETY: the borrowed input stays alive until after archive_read_free.
        unsafe {
            let ptr = archive_read_new();
            if ptr.is_null() {
                return Err(invalid());
            }
            let reader = Self(ptr, PhantomData);
            if archive_read_support_format_7zip(ptr) != 0
                || archive_read_open_memory(ptr, bytes.as_ptr().cast(), bytes.len()) != 0
            {
                return Err(invalid());
            }
            Ok(reader)
        }
    }

    fn next(&mut self) -> Result<Option<Entry>> {
        check_active()?;
        let mut entry = ptr::null_mut();
        // SAFETY: copy all header data before advancing the reader. The entry
        // and the NUL-terminated path belong to libarchive.
        unsafe {
            match archive_read_next_header(self.0, &mut entry) {
                1 => return Ok(None), // ARCHIVE_EOF
                0 if !entry.is_null() => {}
                _ => return Err(invalid()),
            }
            let directory = match archive_entry_filetype(entry) {
                0o040000 => true,
                0o100000 => false,
                _ => return Err(invalid()),
            };
            if !archive_entry_hardlink(entry).is_null()
                || !archive_entry_symlink(entry).is_null()
                || archive_entry_is_encrypted(entry) != 0
                || archive_entry_size_is_set(entry) == 0
            {
                return Err(invalid());
            }
            let size = u64::try_from(archive_entry_size(entry)).map_err(|_| invalid())?;
            if directory && size != 0 {
                return Err(invalid());
            }
            let name = archive_entry_pathname_utf8(entry);
            if name.is_null() {
                return Err(invalid());
            }
            let name = CStr::from_ptr(name).to_str().map_err(|_| invalid())?;
            Ok(Some(Entry {
                path: relative(name, directory)?,
                size: (!directory).then_some(size),
            }))
        }
    }

    fn copy(&mut self, file: &mut File, mut left: u64, budget: &mut u64) -> Result<()> {
        let mut buffer = [0u8; 64 * 1024];
        loop {
            check_active()?;
            // SAFETY: the buffer is writable for precisely the supplied capacity.
            let n = unsafe { archive_read_data(self.0, buffer.as_mut_ptr().cast(), buffer.len()) };
            let n = usize::try_from(n).map_err(|_| invalid())?;
            if n == 0 {
                return if left == 0 { Ok(()) } else { Err(invalid()) };
            }
            left = left.checked_sub(n as u64).ok_or_else(invalid)?;
            *budget = budget.checked_sub(n as u64).ok_or_else(limit)?;
            file.write_all(buffer.get(..n).ok_or_else(invalid)?)?;
        }
    }
}

fn relative(name: &str, directory: bool) -> Result<PathBuf> {
    let name = name.replace('\\', "/");
    let name = if directory {
        name.strip_suffix('/').unwrap_or(&name)
    } else {
        &name
    };
    if name.len() >= 1024
        || name.contains(':')
        || name.chars().any(char::is_control)
        || name
            .split('/')
            .any(|p| matches!(p, "" | "." | "..") || p.len() > 255)
    {
        return Err(invalid());
    }
    Ok(PathBuf::from(name))
}

#[derive(PartialEq)]
struct Entry {
    path: PathBuf,
    // A directory has no payload, unlike an empty regular file.
    size: Option<u64>,
}
#[derive(Default)]
struct Plan {
    entries: Vec<Entry>,
    tree: BTreeMap<PathBuf, Option<u64>>,
    total: u64,
}

impl Plan {
    fn add(&mut self, entry: Entry) -> Result<()> {
        self.total = self
            .total
            .checked_add(entry.size.unwrap_or(0))
            .ok_or_else(limit)?;
        if self.entries.len() >= MAX_ITEMS || self.total > MAX_UNPACKED {
            return Err(limit());
        }
        for parent in entry
            .path
            .ancestors()
            .skip(1)
            .take_while(|p| !p.as_os_str().is_empty())
        {
            // An existing directory already accounts for its own ancestors.
            match self.tree.get(parent) {
                Some(Some(_)) => return Err(invalid()),
                Some(None) => break,
                None => {
                    self.tree.insert(parent.to_owned(), None);
                }
            }
        }
        if let Some(previous) = self.tree.insert(entry.path.clone(), entry.size)
            && (previous.is_some() || entry.size.is_some())
        {
            return Err(invalid());
        }
        if self.tree.len() > MAX_ITEMS {
            return Err(limit());
        }
        self.entries.push(entry);
        Ok(())
    }

    fn package(&self) -> Result<PathBuf> {
        let mut root = PathBuf::new();
        for depth in 0..=2 {
            if matches!(self.tree.get(&root.join("plugin.json")), Some(Some(_))) {
                return Ok(root);
            }
            if depth == 2 {
                break;
            }
            let mut dirs = self
                .tree
                .iter()
                .filter(|(path, size)| size.is_none() && path.parent() == Some(&root));
            let Some((child, _)) = dirs.next() else { break };
            if dirs.next().is_some() {
                break;
            }
            root = child.clone();
        }
        Err(Error::new(
            "pluginArchive",
            "Plugin archive must contain plugin.json at its root",
        ))
    }

    fn verify(&self, root: &File) -> Result<()> {
        let mut checked = 0;
        let mut bytes = 0u64;
        for dir in std::iter::once(Path::new("")).chain(
            self.tree
                .iter()
                .filter_map(|(p, s)| s.is_none().then_some(p.as_path())),
        ) {
            check_active()?;
            let handle = directory(root, dir)?;
            for item in Dir::read_from(&handle).map_err(io::Error::from)? {
                let item = item.map_err(io::Error::from)?;
                let name = OsStr::from_bytes(item.file_name().to_bytes());
                if name == "." || name == ".." {
                    continue;
                }
                let size = self.tree.get(&dir.join(name)).ok_or_else(invalid)?;
                let stat =
                    statat(&handle, name, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from)?;
                match (FileType::from_raw_mode(stat.st_mode), size) {
                    (FileType::Directory, None) => {}
                    (FileType::RegularFile, Some(expected))
                        if stat.st_nlink == 1 && stat.st_size == *expected as i64 =>
                    {
                        bytes += *expected
                    }
                    _ => return Err(invalid()),
                }
                checked += 1;
            }
        }
        if checked != self.tree.len() || bytes != self.total {
            return Err(invalid());
        }
        Ok(())
    }
}

fn directory(root: &File, relative: &Path) -> Result<File> {
    if relative.as_os_str().is_empty() {
        return Ok(root.try_clone()?);
    }
    Ok(File::from(
        openat(root, relative, DIR | OFlags::NOFOLLOW_ANY, Mode::empty())
            .map_err(io::Error::from)?,
    ))
}

fn staging(path: &Path) -> Result<File> {
    Ok(File::from(
        open(path, DIR | OFlags::NOFOLLOW, Mode::empty()).map_err(io::Error::from)?,
    ))
}

/// The installer owns a fresh private staging directory and removes it on
/// every exit, including write, validation and activation failures.
pub(super) fn extract(bytes: &[u8], empty_dir: &Path) -> Result<PathBuf> {
    if bytes.len() > MAX_BYTES {
        return Err(limit());
    }
    if !bytes.starts_with(b"7z\xbc\xaf\x27\x1c") {
        return Err(invalid());
    }
    let root = staging(empty_dir)?;
    Plan::default().verify(&root)?;
    let mut plan = Plan::default();
    {
        let mut listing = Reader::new(bytes)?;
        while let Some(entry) = listing.next()? {
            plan.add(entry)?;
        }
    }
    let package = plan.package()?;
    // Ordered map keys put parents first. Exclusive creation also rejects
    // case and Unicode aliases on case-insensitive macOS volumes.
    for (path, size) in &plan.tree {
        if size.is_none() {
            check_active()?;
            let dir = directory(&root, path.parent().ok_or_else(invalid)?)?;
            mkdirat(&dir, path.file_name().ok_or_else(invalid)?, Mode::RWXU)
                .map_err(io::Error::from)?;
        }
    }
    let mut reader = Reader::new(bytes)?;
    let mut budget = MAX_UNPACKED;
    for expected in &plan.entries {
        if reader.next()?.as_ref() != Some(expected) {
            return Err(invalid());
        }
        if let Some(size) = expected.size {
            let dir = directory(&root, expected.path.parent().ok_or_else(invalid)?)?;
            let flags =
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
            let fd = openat(
                &dir,
                expected.path.file_name().ok_or_else(invalid)?,
                flags,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(io::Error::from)?;
            reader.copy(&mut File::from(fd), size, &mut budget)?;
        }
    }
    if reader.next()?.is_some() || MAX_UNPACKED - budget != plan.total {
        return Err(invalid());
    }
    plan.verify(&root)?;
    let original = root.metadata()?;
    let current = staging(empty_dir)?.metadata()?;
    if (original.dev(), original.ino()) != (current.dev(), current.ino()) {
        return Err(invalid());
    }
    if package.as_os_str().is_empty() {
        Ok(empty_dir.to_owned())
    } else {
        Ok(empty_dir.join(package))
    }
}
