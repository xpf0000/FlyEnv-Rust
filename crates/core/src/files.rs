//! Bounded, revision-checked documents and incremental logs under a module-owned root.
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

mod deferred;
mod editor;
pub mod windows;
pub use deferred::DeferredDefaults;
pub use editor::check_editor_path;

#[cfg(unix)]
mod create_private;
#[cfg(unix)]
pub use create_private::create_private_file;
#[cfg(target_os = "macos")]
pub use create_private::move_private_file;

#[cfg(unix)]
mod site_credentials;
#[cfg(unix)]
pub use site_credentials::SiteCredentials;

/// `root` is an absolute, canonical allowlisted directory chosen by the module.
pub fn checked_file(path: &Path, root: &Path) -> Result<PathBuf> {
    let target = path.canonicalize()?;
    if !target.starts_with(root) || !target.is_file() {
        return Err(Error::new("outsideRoot", path.display()));
    }
    Ok(target)
}
pub fn checked_private_file(path: &Path, root: &Path) -> Result<PathBuf> {
    let target = checked_file(path, root)?;
    if target != path {
        return Err(Error::new(
            "ownership",
            "Path does not identify its assigned file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if target.metadata()?.nlink() != 1 {
            return Err(Error::new(
                "ownership",
                "Refusing a multiply linked private file",
            ));
        }
    }
    Ok(target)
}

/// Remove a known set of private filenames through the opened directory.
#[cfg(unix)]
pub fn remove_private_files(root: &Path, directory: &Path, names: &[String]) -> Result<()> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags, open, openat, statat, unlinkat};
    use std::{io::Error as IoError, path::Component};

    if root.canonicalize()? != root {
        return Err(Error::new("ownership", "Log data directory changed"));
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut parent = open(root, flags, Mode::empty()).map_err(IoError::from)?;
    for segment in directory.components() {
        let Component::Normal(name) = segment else {
            return Err(Error::new("ownership", "Invalid private log directory"));
        };
        parent = openat(&parent, name, flags, Mode::empty()).map_err(IoError::from)?;
    }
    let inspect = |name: &str| -> Result<Option<_>> {
        match statat(&parent, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat)
                if FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile
                    && stat.st_nlink == 1 =>
            {
                Ok(Some((stat.st_dev, stat.st_ino)))
            }
            Err(rustix::io::Errno::NOENT) => Ok(None),
            Err(error) => Err(IoError::from(error).into()),
            Ok(_) => Err(Error::new(
                "ownership",
                format!("Cannot remove changed log {name}"),
            )),
        }
    };
    let mut entries = Vec::new();
    for name in names {
        if Path::new(name).file_name().and_then(|name| name.to_str()) != Some(name.as_str()) {
            return Err(Error::new("ownership", "Invalid private log filename"));
        }
        if let Some(original) = inspect(name)? {
            entries.push((name, original));
        }
    }
    for (name, original) in entries {
        if inspect(name)? != Some(original) {
            return Err(Error::new(
                "ownership",
                format!("Log {name} changed during cleanup"),
            ));
        }
        unlinkat(&parent, name.as_str(), AtFlags::empty()).map_err(IoError::from)?;
    }
    Ok(())
}

const LOG_CHUNK: u64 = 64 * 1024;
pub const MAX_CONFIG: u64 = 8 * 1024 * 1024;
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Copy)]
enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}
fn decode(bytes: &[u8]) -> Result<(Encoding, String)> {
    let encoding = if bytes.starts_with(&[255, 254]) {
        Encoding::Utf16Le
    } else if bytes.starts_with(&[254, 255]) {
        Encoding::Utf16Be
    } else if bytes.starts_with(&[239, 187, 191]) {
        Encoding::Utf8Bom
    } else {
        Encoding::Utf8
    };
    let text = match encoding {
        Encoding::Utf16Le | Encoding::Utf16Be => {
            if !bytes.len().is_multiple_of(2) {
                return Err(Error::new("encoding", "Incomplete UTF-16 code unit"));
            }
            let units: Vec<_> = bytes[2..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| {
                    if matches!(encoding, Encoding::Utf16Le) {
                        u16::from_le_bytes([c[0], c[1]])
                    } else {
                        u16::from_be_bytes([c[0], c[1]])
                    }
                })
                .collect();
            String::from_utf16(&units).map_err(|e| Error::new("encoding", e))?
        }
        _ => std::str::from_utf8(if matches!(encoding, Encoding::Utf8Bom) {
            &bytes[3..]
        } else {
            bytes
        })
        .map_err(|e| Error::new("encoding", e))?
        .to_owned(),
    };
    Ok((encoding, text))
}
fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [b"\xef\xbb\xbf".as_slice(), text.as_bytes()].concat(),
        Encoding::Utf16Le => [0xff, 0xfe]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
            .collect(),
        Encoding::Utf16Be => [0xfe, 0xff]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_be_bytes))
            .collect(),
    }
}
fn read_bounded(file: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(file)?
        .take(MAX_CONFIG + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    Ok(bytes)
}
/// Read a regular file selected in the native configuration import dialog.
pub fn import_config(path: &Path) -> Result<String> {
    const LIMIT: u64 = 5 * 1024 * 1024;
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let file = options.open(path)?;
    let before = file.metadata()?;
    if !before.is_file() {
        return Err(Error::new(
            "argument",
            "Select a regular configuration file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.nlink() != 1 {
            return Err(Error::new(
                "ownership",
                "Refusing a multiply linked configuration file",
            ));
        }
    }
    let identity = |metadata: &std::fs::Metadata| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            (
                metadata.dev(),
                metadata.ino(),
                metadata.len(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            )
        }
        #[cfg(not(unix))]
        {
            (metadata.len(), metadata.modified().ok())
        }
    };
    let expected = identity(&before);
    let mut bytes = Vec::new();
    (&file).take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(Error::new("size", "Configuration import exceeds 5 MiB"));
    }
    if identity(&file.metadata()?) != expected {
        return Err(Error::new(
            "importConflict",
            "Configuration file changed while reading",
        ));
    }
    if path
        .symlink_metadata()
        .map(|metadata| identity(&metadata) != expected)
        .unwrap_or(true)
    {
        return Err(Error::new(
            "importConflict",
            "Configuration file changed while reading",
        ));
    }
    decode(&bytes).map(|(_, text)| text)
}

/// Export a snapshot only to a file chosen by the native save dialog.
pub fn export_config(path: &Path, root: &Path, text: &str) -> Result<()> {
    if text.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    export_bytes(path, root, text.as_bytes())
}

/// Write an export chosen in a native save dialog, preserving overwrite protections.
pub fn export_bytes(path: &Path, root: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing destination directory"))?
        .canonicalize()?;
    let name = path
        .file_name()
        .ok_or_else(|| Error::new("path", "Missing destination filename"))?;
    if parent.starts_with(root.canonicalize()?) {
        return Err(Error::new(
            "ownership",
            "Save managed documents through their configuration page",
        ));
    }
    let target = parent.join(name);
    let existing = match target.symlink_metadata() {
        Ok(info) if info.file_type().is_file() => Some(
            File::options()
                .write(true)
                .open(&target)?
                .metadata()?
                .permissions(),
        ),
        Ok(_) => return Err(Error::new("ownership", "Choose a regular destination file")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let mut out = tempfile::NamedTempFile::new_in(parent)?;
    out.write_all(bytes)?;
    if let Some(permissions) = existing {
        out.as_file().set_permissions(permissions)?;
        out.as_file().sync_all()?;
        out.persist(target).map_err(|e| e.error)?;
    } else {
        out.as_file().sync_all()?;
        out.persist_noclobber(target).map_err(|e| e.error)?;
    }
    Ok(())
}
fn anchor(file: &mut File, offset: u64) -> Result<String> {
    let size = 32.min(offset);
    file.seek(SeekFrom::Start(offset - size))?;
    let mut bytes = vec![0; size as usize];
    file.read_exact(&mut bytes)?;
    Ok(digest(&bytes))
}

/// Decode an already identity-checked document without reopening its path.
pub fn config_text(bytes: &[u8]) -> Result<String> {
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    decode(bytes).map(|v| v.1)
}

fn formatted_text(old: &str, text: &str) -> String {
    let unix = text.replace("\r\n", "\n");
    if old.contains("\r\n") {
        unix.replace('\n', "\r\n")
    } else {
        unix
    }
}

pub fn config_bytes(original: &[u8], text: &str) -> Result<Vec<u8>> {
    let (encoding, old) = decode(original)?;
    let bytes = encode(&formatted_text(&old, text), encoding);
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    Ok(bytes)
}

pub fn read_config(path: &Path, root: &Path) -> Result<ConfigFile> {
    let bytes = read_bounded(&checked_file(path, root)?)?;
    let (_, text) = decode(&bytes)?;
    Ok(ConfigFile {
        path: path.to_owned(),
        text,
        revision: config_revision(&bytes),
    })
}

/// The revision of the exact on-disk bytes, including any encoding marker.
pub fn config_revision(bytes: &[u8]) -> String {
    digest(bytes)
}

pub fn save_config(path: &Path, root: &Path, text: &str, revision: &str) -> Result<ConfigFile> {
    save_checked_config(
        path,
        root,
        text,
        revision,
        checked_file,
        || Ok(()),
        WriteFormat::Editor,
    )
}

pub fn save_private_config(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
) -> Result<ConfigFile> {
    save_private_config_after(path, root, text, revision, || Ok(()))
}

/// Stage the complete private document before performing a dependent write.
/// A failed prerequisite drops the staging file without publishing the document.
pub(crate) fn save_private_config_after(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    ready: impl FnOnce() -> Result<()>,
) -> Result<ConfigFile> {
    save_checked_config(
        path,
        root,
        text,
        revision,
        checked_private_file,
        ready,
        WriteFormat::Editor,
    )
}

/// Match the selected file at initial read and again immediately before
/// publication, including replacement by a different inode with identical bytes.
pub fn save_private_config_bound(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    identity: &str,
) -> Result<ConfigFile> {
    save_bound(path, root, text, revision, identity, WriteFormat::Editor)
}

/// A replacement containing credentials must never inherit group or world access.
pub fn save_confidential_config_bound(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    identity: &str,
) -> Result<ConfigFile> {
    save_bound(
        path,
        root,
        text,
        revision,
        identity,
        WriteFormat::Confidential,
    )
}

enum WriteFormat {
    Editor,
    Confidential,
    Exact,
}

/// Keep mixed line endings intact in a desktop document transaction. Encoding
/// and file permissions still follow the checked original.
pub fn save_exact_private_config_bound(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    identity: &str,
) -> Result<ConfigFile> {
    save_bound(path, root, text, revision, identity, WriteFormat::Exact)
}

fn save_bound(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    identity: &str,
    format: WriteFormat,
) -> Result<ConfigFile> {
    save_checked_config(
        path,
        root,
        text,
        revision,
        |path, root| {
            let target = checked_private_file(path, root)?;
            if file_id(&target.metadata()?)? != identity {
                return Err(Error::new("conflict", "Configuration file was replaced"));
            }
            Ok(target)
        },
        || Ok(()),
        format,
    )
}

fn save_checked_config(
    path: &Path,
    root: &Path,
    text: &str,
    revision: &str,
    check: impl Fn(&Path, &Path) -> Result<PathBuf>,
    ready: impl FnOnce() -> Result<()>,
    format: WriteFormat,
) -> Result<ConfigFile> {
    let target = check(path, root)?;
    let original = read_bounded(&target)?;
    if digest(&original) != revision {
        return Err(Error::new(
            "conflict",
            "Configuration changed on disk; reload before saving",
        ));
    }
    let (enc, old) = decode(&original)?;
    // Respect read-only files even when atomic replacement in their directory is possible.
    let permissions = File::options()
        .write(true)
        .open(&target)?
        .metadata()?
        .permissions();
    let formatted = if matches!(format, WriteFormat::Exact) {
        text.to_owned()
    } else {
        formatted_text(&old, text)
    };
    if formatted == old {
        // A project may recreate its missing configuration without changing
        // the registration itself. Still run the staged action and detect races.
        ready()?;
        if check(path, root)? != target || digest(&read_bounded(&target)?) != revision {
            return Err(Error::new("conflict", "Configuration changed during save"));
        }
        return Ok(ConfigFile {
            path: path.to_owned(),
            text: formatted,
            revision: revision.to_owned(),
        });
    }
    let bytes = encode(&formatted, enc);
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    let parent = target
        .parent()
        .ok_or_else(|| Error::new("path", "Missing config directory"))?;
    #[cfg(windows)]
    let mut out = if matches!(format, WriteFormat::Confidential) {
        tempfile::Builder::new().make_in(parent, flyenv_platform::windows_private::create)?
    } else {
        tempfile::NamedTempFile::new_in(parent)?
    };
    #[cfg(not(windows))]
    let mut out = tempfile::NamedTempFile::new_in(parent)?;
    out.write_all(&bytes)?;
    if !matches!(format, WriteFormat::Confidential) {
        out.as_file().set_permissions(permissions)?;
    }
    out.as_file().sync_all()?;
    ready()?;
    if check(path, root)? != target || digest(&read_bounded(&target)?) != revision {
        return Err(Error::new("conflict", "Configuration changed during save"));
    }
    #[cfg(windows)]
    if matches!(format, WriteFormat::Confidential) {
        windows::replace_confidential(out, &target)?;
    } else {
        out.persist(target).map_err(|e| e.error)?;
    }
    #[cfg(not(windows))]
    out.persist(target).map_err(|e| e.error)?;
    Ok(ConfigFile {
        path: path.to_owned(),
        text: formatted,
        revision: digest(&bytes),
    })
}

pub fn file_id(meta: &std::fs::Metadata) -> Result<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(format!("{}-{}", meta.dev(), meta.ino()))
    }
    #[cfg(not(unix))]
    {
        Ok(format!("{:?}", meta.created()?))
    }
}

/// Open a module-selected log for a supervised child's standard stream.
pub fn append_log_handle(path: &Path, root: &Path) -> Result<File> {
    open_private_log(
        path,
        root,
        std::fs::OpenOptions::new().read(true).append(true),
    )
}

pub(crate) fn open_private_log(
    path: &Path,
    root: &Path,
    options: &mut std::fs::OpenOptions,
) -> Result<File> {
    let checked = checked_private_file(path, root)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .mode(0o600);
    }
    let file = options.open(&checked)?;
    current_log_metadata(&file, path, root)?;
    Ok(file)
}

fn current_log_metadata(file: &File, path: &Path, root: &Path) -> Result<std::fs::Metadata> {
    let checked = checked_private_file(path, root)?;
    let entry = checked.symlink_metadata()?;
    let handle = file.metadata()?;
    if !handle.is_file() || !entry.is_file() {
        return Err(Error::new("ownership", "Expected a regular log file"));
    }
    if file_id(&handle)? != file_id(&entry)? {
        return Err(Error::new("conflict", "Log file was replaced"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if handle.nlink() != 1 || entry.nlink() != 1 {
            return Err(Error::new("ownership", "Log file has multiple links"));
        }
    }
    Ok(handle)
}

fn lock_journal(
    acquire: impl Fn() -> std::result::Result<(), std::fs::TryLockError>,
) -> Result<()> {
    use std::fs::TryLockError;
    use std::time::{Duration, Instant};
    let deadline = Instant::now() + Duration::from_millis(250);
    loop {
        match acquire() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(TryLockError::WouldBlock) => {
                return Err(Error::new("inUse", "Application log is busy"));
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
    }
}

/// Keep historical text without a final newline and append one complete record under a file lock.
pub fn append_log_line(path: &Path, root: &Path, line: &str) -> Result<()> {
    with_current_log(path, root, |mut file, len| {
        let mut entry = String::with_capacity(line.len() + 2);
        if len > 0 {
            let mut last = [0u8; 1];
            file.seek(SeekFrom::End(-1))?;
            file.read_exact(&mut last)?;
            if last[0] != b'\n' {
                entry.push('\n');
            }
        }
        entry.push_str(line);
        entry.push('\n');
        current_log_metadata(file, path, root)?;
        file.write_all(entry.as_bytes())?;
        Ok(())
    })
}

#[cfg(any(unix, windows))]
pub(crate) fn append_service_output(path: &Path, root: &Path, bytes: &[u8]) -> Result<()> {
    with_current_log(path, root, |mut file, _| {
        #[cfg(windows)]
        flyenv_platform::windows_private::file_identity(file)?;
        Ok(file.write_all(bytes)?)
    })
}

fn with_current_log(
    path: &Path,
    root: &Path,
    write: impl Fn(&File, u64) -> Result<()>,
) -> Result<()> {
    let apply = || {
        let (file, length) = locked_log(path, root)?;
        write(&file, length)
    };
    match apply() {
        Err(error) if matches!(error.code, "conflict" | "missing") => apply(),
        result => result,
    }
}

fn locked_log(path: &Path, root: &Path) -> Result<(File, u64)> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("ownership", "Missing log directory"))?;
    if !parent.starts_with(root) || parent.canonicalize()? != parent {
        return Err(Error::new(
            "ownership",
            "Log is outside its assigned directory",
        ));
    }
    if !path.try_exists()? {
        let mut create = File::options();
        create.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            create.mode(0o600);
        }
        if let Err(error) = create.open(path)
            && error.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(error.into());
        }
    }
    let file = open_private_log(path, root, File::options().read(true).append(true))?;
    lock_journal(|| file.try_lock())?;
    let len = current_log_metadata(&file, path, root)?.len();
    Ok((file, len))
}

// A managed truncate preserves the inode. A replacement with identical length and
// tail can therefore match the previous cursor; include a durable generation in it.
fn journal_id(path: &Path, root: &Path, metadata: &std::fs::Metadata) -> Result<String> {
    let physical = file_id(metadata)?;
    let marker = path.with_added_extension("generation");
    let mut file = match open_private_log(&marker, root, File::options().read(true)) {
        Ok(file) => file,
        Err(error) if error.code == "missing" && !marker.is_symlink() => return Ok(physical),
        Err(error) => return Err(error),
    };
    let mut bytes = [0; 16];
    if file.metadata()?.len() != bytes.len() as u64 {
        return Err(Error::new("logState", "Invalid journal generation"));
    }
    file.read_exact(&mut bytes)?;
    Ok(format!("{physical}/{:032x}", u128::from_be_bytes(bytes)))
}

fn next_journal_id(path: &Path, root: &Path, metadata: &std::fs::Metadata) -> Result<String> {
    let marker = path.with_added_extension("generation");
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| Error::new("random", error))?;
    let mut temp = tempfile::NamedTempFile::new_in(root)?;
    temp.write_all(&bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(marker).map_err(|error| error.error)?;
    Ok(format!(
        "{}/{:032x}",
        file_id(metadata)?,
        u128::from_be_bytes(bytes)
    ))
}

pub fn clear_log(path: &Path, root: &Path, kind: &str) -> Result<LogChunk> {
    clear_module_log(path, root, kind, None)
}

/// Clear the same physical file the module displayed before confirmation.
pub fn clear_module_log(
    path: &Path,
    root: &Path,
    kind: &str,
    expected_id: Option<&str>,
) -> Result<LogChunk> {
    let file = open_private_log(path, root, File::options().write(true))?;
    let id = file_id(&current_log_metadata(&file, path, root)?)?;
    if expected_id.is_some_and(|expected| expected != id) {
        return Err(Error::new("conflict", "Log file changed before clearing"));
    }
    truncate_log(file, path, kind, id)
}

pub fn clear_log_if_current(
    path: &Path,
    root: &Path,
    kind: &str,
    expected_id: Option<&str>,
) -> Result<LogChunk> {
    let file = open_private_log(path, root, File::options().write(true))?;
    let id = if let Some(expected) = expected_id {
        lock_journal(|| file.try_lock())?;
        let current = current_log_metadata(&file, path, root)?;
        if journal_id(path, root, &current)? != expected {
            return Err(Error::new("conflict", "Journal changed before clearing"));
        }
        // Publish the new generation before changing bytes. Readers hold a shared
        // lock, so they cannot accept an old tail under the new generation.
        let next = next_journal_id(path, root, &current)?;
        current_log_metadata(&file, path, root)?;
        next
    } else {
        file_id(&current_log_metadata(&file, path, root)?)?
    };
    truncate_log(file, path, kind, id)
}

fn truncate_log(file: File, path: &Path, kind: &str, id: String) -> Result<LogChunk> {
    file.set_len(0)?;
    // A concurrent writer may already be appending. Report the committed truncation,
    // then let the next read consume that data with the actual open file's identity.
    Ok(LogChunk {
        path: path.to_owned(),
        exists: true,
        reset: true,
        text: String::new(),
        cursor: Some(LogCursor {
            kind: kind.to_owned(),
            id,
            offset: 0,
            anchor: digest(&[]),
        }),
    })
}
pub fn read_log(
    path: &Path,
    root: &Path,
    kind: &str,
    cursor: Option<&LogCursor>,
) -> Result<LogChunk> {
    read_log_chunk(path, root, kind, cursor, false, None)
}

/// Read the application journal from its first line on open or replacement.
pub fn read_log_history(
    path: &Path,
    root: &Path,
    kind: &str,
    cursor: Option<&LogCursor>,
) -> Result<LogChunk> {
    read_log_chunk(path, root, kind, cursor, true, None)
}

type LogMarker = fn(&File, &Path) -> Result<String>;

fn read_log_chunk(
    path: &Path,
    root: &Path,
    kind: &str,
    cursor: Option<&LogCursor>,
    from_start: bool,
    marker: Option<LogMarker>,
) -> Result<LogChunk> {
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(LogChunk {
            path: path.to_owned(),
            text: String::new(),
            reset: true,
            exists: false,
            cursor: None,
        });
    }
    let mut file = open_private_log(path, root, File::options().read(true))?;
    let (id, len) = if from_start {
        lock_journal(|| file.try_lock_shared())?;
        let meta = current_log_metadata(&file, path, root)?;
        (journal_id(path, root, &meta)?, meta.len())
    } else {
        let meta = file.metadata()?;
        (
            match marker {
                Some(id) => id(&file, path)?,
                None => file_id(&meta)?,
            },
            meta.len(),
        )
    };

    let offset = cursor.map_or(0, |c| c.offset);
    let valid = if let Some(c) = cursor {
        c.id == id && c.kind == kind && offset <= len && c.anchor == anchor(&mut file, offset)?
    } else {
        false
    };
    let start = if valid {
        offset
    } else if from_start {
        0
    } else {
        len.saturating_sub(LOG_CHUNK)
    };
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    (&mut file).take(LOG_CHUNK).read_to_end(&mut bytes)?;
    let skip = if !valid && start > 0 {
        bytes
            .iter()
            .take(3)
            .take_while(|b| **b & 0xc0 == 0x80)
            .count()
    } else {
        0
    };
    // Defer a split UTF-8 sequence until the next chunk arrives.
    let mut end = bytes.len();
    for n in 1..=3.min(end - skip) {
        let tail = &bytes[end - n..];
        if let Err(e) = std::str::from_utf8(tail)
            && e.valid_up_to() == 0
            && e.error_len().is_none()
        {
            end -= n;
            break;
        }
    }
    let text = String::from_utf8_lossy(&bytes[skip..end]);
    let next = start + end as u64;
    Ok(LogChunk {
        path: path.to_owned(),
        text: text.into_owned(),
        reset: !valid,
        exists: true,
        cursor: Some(LogCursor {
            kind: kind.to_owned(),
            id,
            offset: next,
            anchor: anchor(&mut file, next)?,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn unchanged_registration_still_runs_preparation_and_rechecks_the_revision() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let path = root.join("projects.json");
        fs::write(&path, "[]").unwrap();
        let doc = read_config(&path, &root).unwrap();
        let save = |ready| save_private_config_after(&path, &root, "[]", &doc.revision, ready);
        assert!(save(|| Err(Error::new("failed", "prepare"))).is_err());
        let result = save_private_config_after(&path, &root, "[]", &doc.revision, || {
            fs::write(&path, "[{}]")?;
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "[{}]");
    }

    #[test]
    fn independent_roots_preserve_utf16be_bom_and_reload_conflicts() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let first = root.join("first");
        let second = root.join("second");
        fs::create_dir(&first).unwrap();
        fs::create_dir(&second).unwrap();
        let path = first.join("example.conf");
        let other = second.join("example.conf");
        let original = encode("設定\r\n", Encoding::Utf16Be);
        fs::write(&path, &original).unwrap();
        fs::write(&other, b"other").unwrap();
        let doc = read_config(&path, &first).unwrap();
        let identity = file_id(&fs::metadata(&path).unwrap()).unwrap();
        let same = save_config(&path, &first, "設定\n", &doc.revision).unwrap();
        assert_eq!(same.revision, doc.revision);
        assert_eq!(file_id(&fs::metadata(&path).unwrap()).unwrap(), identity);
        let result = save_config(&path, &first, "変更\n", &doc.revision).unwrap();
        assert_eq!(result.text, "変更\r\n");
        assert_eq!(
            fs::read(&path).unwrap(),
            encode(&result.text, Encoding::Utf16Be)
        );
        assert_eq!(
            save_config(&path, &first, "stale", &doc.revision)
                .unwrap_err()
                .code,
            "conflict"
        );
        assert_eq!(read_config(&other, &first).unwrap_err().code, "outsideRoot");
        assert_eq!(read_config(&other, &second).unwrap().text, "other");
    }

    #[test]
    fn different_file_or_kind_resets_cursor_and_does_not_modify_either_file() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let first = root.join("first.log");
        let second = root.join("second.log");
        fs::write(&first, "first").unwrap();
        fs::write(&second, "second").unwrap();
        let first_chunk = read_log(&first, &root, "server", None).unwrap();
        let next = read_log(&second, &root, "server", first_chunk.cursor.as_ref()).unwrap();
        assert!(next.reset);
        assert_eq!(next.text, "second");
        let changed_kind = read_log(&first, &root, "audit", first_chunk.cursor.as_ref()).unwrap();
        assert!(changed_kind.reset);
        assert_eq!(changed_kind.text, "first");
        let unchanged = read_log(&first, &root, "server", first_chunk.cursor.as_ref()).unwrap();
        assert!(!unchanged.reset);
        assert!(unchanged.text.is_empty());
        let cleared = clear_log(&first, &root, "server").unwrap();
        fs::write(&first, "after clear").unwrap();
        let appended = read_log(&first, &root, "server", cleared.cursor.as_ref()).unwrap();
        assert!(!appended.reset);
        assert_eq!(appended.text, "after clear");
        assert_eq!(fs::read_to_string(&second).unwrap(), "second");
        #[cfg(unix)]
        {
            let alias = root.join("alias.log");
            std::os::unix::fs::symlink(&second, &alias).unwrap();
            assert!(checked_private_file(&alias, &root).is_err());
        }
    }
}

#[test]
fn chosen_destinations_do_not_grant_write_access_to_application_data() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let managed = root.join("app/php/8.4");
    std::fs::create_dir_all(&managed).unwrap();
    let path = managed.join("php.ini");
    std::fs::write(&path, "original").unwrap();
    assert_eq!(
        export_config(&path, &root, "custom").unwrap_err().code,
        "ownership"
    );
    assert_eq!(
        export_bytes(&path, &root, b"custom").unwrap_err().code,
        "ownership"
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"original");
}
