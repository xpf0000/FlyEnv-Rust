//! The old installation remains live through download, verification and
//! probing. Any failed rollback keeps the original tree outside staging.
use super::{SERVER, directory, invalid, read_runtime};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::{
    ffi::CString,
    fs, io,
    os::unix::{ffi::OsStrExt, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub(super) fn server(root: &Path) -> Result<PathBuf> {
    let mut dirs = vec![root.to_owned()];
    let mut found = None;
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                dirs.push(entry.path())
            } else if kind.is_file()
                && entry
                    .file_name()
                    .eq_ignore_ascii_case(std::ffi::OsStr::new(SERVER))
            {
                let name = entry
                    .path()
                    .strip_prefix(root)
                    .map_err(|_| invalid())?
                    .to_owned();
                if found.replace(name).is_some() {
                    return Err(Error::new("archive", "Ambiguous llama-server binaries"));
                }
            }
        }
    }
    found.ok_or_else(|| Error::new("archive", "Runtime archive does not contain llama-server"))
}

pub(super) fn probe(bin: &Path, work: &Path, check: impl Fn() -> Result<()>) -> Result<String> {
    let mut command = Command::new(bin);
    command
        .arg("--version")
        .current_dir(work)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("HOME", work)
        .env("TMPDIR", work);
    let output = isolated_output(&mut command, Duration::from_secs(60), || {
        check().map_err(io::Error::other)
    });
    check()?;
    let output = output?;
    let mut text = output.stdout;
    text.extend_from_slice(&output.stderr);
    let tail = String::from_utf8_lossy(&text[text.len().saturating_sub(64_000)..]);
    if output.status.success() {
        return Ok(tail.trim().to_owned());
    }
    let code = output.status.code().unwrap_or_default();
    // The platform's /bin/sh process supervisor maps signals to 128 + signal.
    let status = match output.status.signal().unwrap_or(code - 128) {
        libc::SIGTERM => "SIGTERM".to_owned(),
        libc::SIGKILL => "SIGKILL".to_owned(),
        libc::SIGABRT => "SIGABRT".to_owned(),
        libc::SIGSEGV => "SIGSEGV".to_owned(),
        _ => code.to_string(),
    };
    Err(Error::new(
        "probe",
        format!(
            "llama-server version probe failed ({status})\n{}",
            tail.trim()
        ),
    ))
}

pub(super) fn snapshot(path: &Path, release: &str) -> Result<Option<String>> {
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(None);
    }
    Ok(Some(read_runtime(path, release)?.identity))
}

pub(crate) fn rename_exclusive(source: &Path, dest: &Path) -> Result<()> {
    let from = CString::new(source.as_os_str().as_bytes()).map_err(|_| invalid())?;
    let to = CString::new(dest.as_os_str().as_bytes()).map_err(|_| invalid())?;
    // SAFETY: both path pointers remain NUL-terminated throughout the call.
    // EXCL also protects an empty directory created between check and rename.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}

// The backup survives errors until this function confirms either publication
// or restoration. Never use the transfer TempDir as a previous-version store.
fn relocate(
    path: &Path,
    release: &str,
    identity: &str,
    action: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let parent = path.parent().ok_or_else(invalid)?;
    let base = directory(parent)?;
    let holder = tempfile::Builder::new()
        .prefix(".previous-")
        .tempdir_in(parent)?;
    let backup = holder.path().join("runtime");
    if snapshot(path, release)?.as_deref() != Some(identity) || directory(parent)? != base {
        return Err(invalid());
    }
    rename_exclusive(path, &backup)?;
    let retained = holder.keep();
    let complete = (|| {
        if directory(parent)? != base || snapshot(&backup, release)?.as_deref() != Some(identity) {
            return Err(invalid());
        }
        action()
    })();
    if let Err(error) = complete {
        let restore = (|| {
            if directory(parent)? != base {
                return Err(invalid());
            }
            rename_exclusive(&backup, path)
        })();
        if let Err(failure) = restore {
            return Err(Error::new(
                "rollback",
                format!(
                    "Runtime change failed: {error}. Previous runtime could not be restored; backup: {}. Restore error: {failure}",
                    backup.display()
                ),
            ));
        }
        let _ = fs::remove_dir(retained);
        return Err(error);
    }
    // A completed activation is authoritative. Cleanup has no bearing on
    // its success, including when the application is closing.
    if directory(parent).ok() == Some(base)
        && snapshot(&backup, release).ok().flatten().as_deref() == Some(identity)
    {
        if let Err(e) = fs::remove_dir_all(&backup).and_then(|_| fs::remove_dir(&retained)) {
            eprintln!(
                "Retained previous llama.cpp runtime at {}: {e}",
                retained.display()
            );
        }
    } else {
        eprintln!(
            "Preserved changed llama.cpp backup at {}",
            retained.display()
        );
    }
    Ok(())
}

pub(super) fn activate(
    stage: &Path,
    dest: &Path,
    release: &str,
    staged: &str,
    previous: Option<&str>,
) -> Result<()> {
    let publish = || {
        if snapshot(stage, release)?.as_deref() != Some(staged) {
            return Err(invalid());
        }
        rename_exclusive(stage, dest)
    };
    match previous {
        None => publish(),
        Some(identity) => relocate(dest, release, identity, publish),
    }
}

pub(super) fn remove(path: &Path, release: &str, identity: &str) -> Result<()> {
    relocate(path, release, identity, || Ok(()))
}

#[test]
fn failed_rollback_preserves_both_the_backup_and_the_unexpected_target() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let dest = root.join("b1-macos-arm64-metal");
    fs::create_dir(&dest)?;
    let server = dest.join(SERVER);
    fs::write(&server, "original")?;
    fs::set_permissions(&server, fs::Permissions::from_mode(0o755))?;
    fs::write(
        dest.join(super::MANIFEST),
        r#"{"release":"b1","platform":"macos","arch":"arm64","backend":"metal"}"#,
    )?;
    let id = read_runtime(&dest, "b1")?.identity;
    let failure = relocate(&dest, "b1", &id, || {
        fs::create_dir(&dest)?;
        fs::write(dest.join("other"), "untouched")?;
        Err(Error::new("publish", "activation failed"))
    })
    .unwrap_err();
    assert_eq!(failure.code, "rollback");
    assert!(
        failure.message.contains("activation failed") && failure.message.contains(".previous-")
    );
    let backup = fs::read_dir(&root)?
        .filter_map(|entry| entry.ok())
        .find(|e| e.file_name().to_string_lossy().starts_with(".previous-"))
        .unwrap();
    assert_eq!(
        fs::read_to_string(backup.path().join("runtime").join(SERVER))?,
        "original"
    );
    assert_eq!(fs::read_to_string(dest.join("other"))?, "untouched");
    Ok(())
}
