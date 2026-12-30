//! Descriptor-relative equivalents of RegularFile.ts and AtomicFile.ts.
//! The worker holds the data-root lease and serializes operations per scope.
use super::Result;
use rustix::fs::{
    AtFlags, FileType, Mode, OFlags, RenameFlags, Stat, fstat, mkdirat, open, openat, renameat,
    renameat_with, statat, unlinkat,
};
use rustix::io::Errno;
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};
use uuid::Uuid;

const INVALID: &str = "managed_path_invalid";
const UNAVAILABLE: &str = "record_unavailable";
const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOFOLLOW);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Version {
    device: u64,
    inode: u64,
    bytes: i64,
    // rustix uses signed nanoseconds on macOS and unsigned on Linux arm64.
    changed: (i64, i128),
}

fn version(stat: Stat) -> Result<Version> {
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_size < 0 {
        return Err(INVALID);
    }
    Ok(Version {
        device: stat.st_dev as u64,
        inode: stat.st_ino,
        bytes: stat.st_size,
        changed: (stat.st_ctime, i128::from(stat.st_ctime_nsec)),
    })
}

fn named(dir: &File, name: &str) -> Result<Option<Version>> {
    match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(st) => version(st).map(Some),
        Err(Errno::NOENT) => Ok(None),
        Err(_) => Err(UNAVAILABLE),
    }
}

fn opened(file: &File) -> Result<Version> {
    version(fstat(file).map_err(|_| UNAVAILABLE)?)
}

fn dir_error(error: Errno, missing: &'static str) -> &'static str {
    match error {
        Errno::NOENT => missing,
        Errno::LOOP | Errno::NOTDIR => INVALID,
        _ => UNAVAILABLE,
    }
}

fn directory(scope: &Path, parts: &[&str], create: bool, missing: &'static str) -> Result<File> {
    let parent = scope.parent().ok_or(INVALID)?;
    let name = scope.file_name().and_then(|s| s.to_str()).ok_or(INVALID)?;
    let mut base =
        File::from(open(parent, DIRECTORY, Mode::empty()).map_err(|e| dir_error(e, missing))?);
    for part in std::iter::once(name).chain(parts.iter().copied()) {
        if part.is_empty() || part.contains('/') || matches!(part, "." | "..") {
            return Err(INVALID);
        }
        if create {
            match mkdirat(&base, part, Mode::from_raw_mode(0o700)) {
                Ok(()) | Err(Errno::EXIST) => (),
                Err(e) => return Err(dir_error(e, missing)),
            }
        }
        base = File::from(
            openat(&base, part, DIRECTORY, Mode::empty()).map_err(|e| dir_error(e, missing))?,
        );
    }
    Ok(base)
}

pub(super) fn ensure(scope: &Path, parts: &[&str]) -> Result<()> {
    directory(scope, parts, true, UNAVAILABLE).map(drop)
}

fn verify_directory(dir: &File, scope: &Path, parts: &[&str]) -> Result<()> {
    let opened = fstat(dir).map_err(|_| UNAVAILABLE)?;
    let now = fstat(directory(scope, parts, false, INVALID)?).map_err(|_| UNAVAILABLE)?;
    if (opened.st_dev, opened.st_ino) != (now.st_dev, now.st_ino) {
        return Err(INVALID);
    }
    Ok(())
}

pub(super) fn read(
    scope: &Path,
    parts: &[&str],
    name: &str,
    expected: Option<usize>,
) -> Result<(Vec<u8>, Version)> {
    let (max, missing, large, changed) = if parts == ["records"] {
        (
            super::RECORD_LIMIT,
            "record_not_found",
            "record_too_large",
            "record_changed",
        )
    } else {
        (
            super::BODY_LIMIT,
            "body_missing",
            "body_corrupt",
            "body_corrupt",
        )
    };
    let dir = directory(scope, parts, false, missing)?;
    let before = named(&dir, name)?.ok_or(missing)?;
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let mut file =
        File::from(openat(&dir, name, flags, Mode::empty()).map_err(|e| dir_error(e, missing))?);
    if opened(&file)? != before || named(&dir, name)? != Some(before) {
        return Err(INVALID);
    }
    let size = before.bytes as usize;
    if size > max {
        return Err(large);
    }
    if expected.is_some_and(|v| size != v) {
        return Err(changed);
    }
    let mut bytes = vec![0; size];
    file.read_exact(&mut bytes).map_err(|_| changed)?;
    if opened(&file)? != before || named(&dir, name)? != Some(before) {
        return Err(changed);
    }
    verify_directory(&dir, scope, parts)?;
    Ok((bytes, before))
}

#[cfg(test)]
thread_local! {
    pub(super) static FAULT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}

// Once rename succeeds, sync failure is ambiguous. Never remove the destination.
pub(super) fn write(
    scope: &Path,
    parts: &[&str],
    name: &str,
    bytes: &[u8],
    prior: Option<Version>,
) -> Result<()> {
    let dir = directory(scope, parts, false, UNAVAILABLE)?;
    let scratch = format!(".memory-{name}-{}.tmp", Uuid::new_v4());
    let flags = OFlags::WRONLY | OFlags::CLOEXEC | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW;
    let mut file = File::from(
        openat(&dir, scratch.as_str(), flags, Mode::from_raw_mode(0o600))
            .map_err(|_| UNAVAILABLE)?,
    );
    let publish = || -> Result<()> {
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| UNAVAILABLE)?;
        let stamp = opened(&file)?;
        drop(file);
        verify_directory(&dir, scope, parts)?;
        if named(&dir, &scratch)? != Some(stamp) || named(&dir, name)? != prior {
            return Err("record_changed");
        }
        #[cfg(test)]
        if FAULT.get() == parts[0] {
            return Err(UNAVAILABLE);
        }
        if prior.is_some() {
            renameat(&dir, scratch.as_str(), &dir, name)
        } else {
            renameat_with(&dir, scratch.as_str(), &dir, name, RenameFlags::NOREPLACE)
        }
        .map_err(|_| UNAVAILABLE)
    };
    if let Err(code) = publish() {
        let _ = unlinkat(&dir, scratch.as_str(), AtFlags::empty());
        return Err(code);
    }
    #[cfg(test)]
    if parts == ["records"] && FAULT.get() == "sync" {
        return Err("commit_unknown");
    }
    dir.sync_all().map_err(|_| "commit_unknown")?;
    verify_directory(&dir, scope, parts).map_err(|_| "commit_unknown")
}

// Stream one entry at a time. Drop the current directory descriptor only
// after the final identity check. Missing directories are already clean.
pub(super) fn entries(
    scope: &Path,
    parts: &[&str],
    mut visit: impl FnMut(&File, &str) -> Result<()>,
) -> Result<()> {
    let dir = match directory(scope, parts, false, "absent") {
        Ok(dir) => dir,
        Err("absent") => return Ok(()),
        Err(code) => return Err(code),
    };
    for entry in rustix::fs::Dir::read_from(&dir).map_err(|_| UNAVAILABLE)? {
        let entry = entry.map_err(|_| UNAVAILABLE)?;
        let name = entry.file_name().to_str().unwrap_or("");
        if !matches!(name, "." | "..") {
            visit(&dir, name)?;
        }
    }
    verify_directory(&dir, scope, parts)
}

pub(super) fn remove_managed(scope: &Path, parts: &[&str], dir: &File, name: &str) -> Result<()> {
    verify_directory(dir, scope, parts)?;
    if named(dir, name)?.is_none() {
        return Ok(());
    }
    match unlinkat(dir, name, AtFlags::empty()) {
        Ok(()) | Err(Errno::NOENT) => Ok(()),
        Err(_) => Err("cleanup_failed"),
    }
}
