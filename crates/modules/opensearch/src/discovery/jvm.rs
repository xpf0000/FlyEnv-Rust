use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

fn single_argument(path: &Path) -> bool {
    path.is_absolute()
        && !path
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .any(|b| b" \t\n*?[".contains(b))
}

fn private_parent(candidate: &Path) -> Option<PathBuf> {
    if !candidate.is_absolute() {
        return None;
    }
    // Resolve macOS /var first and pass the actual checked path to the JVM.
    // A 0700 leaf alone would not prevent replacement by a writable parent.
    let base = candidate.canonicalize().ok()?;
    if !single_argument(&base) {
        return None;
    }
    // SAFETY: geteuid has no arguments or memory preconditions.
    let uid = unsafe { libc::geteuid() };
    for parent in base.ancestors() {
        let info = parent.symlink_metadata().ok()?;
        let shared_temp = info.uid() == 0 && info.mode() & 0o1000 != 0;
        if !info.is_dir()
            || (info.uid() != 0 && info.uid() != uid)
            || (info.mode() & 0o022 != 0 && !shared_temp)
        {
            return None;
        }
    }
    Some(base)
}

// bin/opensearch expands the output of JvmOptionsParser unquoted. A space
// in java.io.tmpdir becomes a second JVM argument, even with an argv launch.
// Keep the profile, PID file, HOME and configuration in their original places.
pub(super) fn scratch(workspace: &Path, temporary: &Path) -> Result<Option<tempfile::TempDir>> {
    if single_argument(workspace) {
        return Ok(None);
    }
    let base = private_parent(temporary)
        .or_else(|| private_parent(Path::new("/private/tmp")))
        .ok_or_else(|| Error::new("ownership", "No private temporary directory for OpenSearch"))?;
    Ok(Some(
        tempfile::Builder::new()
            .prefix("flyenv-opensearch-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(base)?,
    ))
}

#[test]
fn shell_expansion_only_changes_jvm_temporary_paths() -> Result<()> {
    assert!(scratch(Path::new("/tmp/ordinary"), &std::env::temp_dir())?.is_none());
    for path in [
        "/Library/Application Support",
        "/tmp/a[b]",
        "/tmp/a?b",
        "/tmp/a*b",
        "/tmp/a\tb",
    ] {
        let temp = scratch(Path::new(path), &std::env::temp_dir())?.unwrap();
        let dir = temp.path().to_owned();
        assert_eq!(dir.metadata()?.permissions().mode() & 0o777, 0o700);
        assert!(scratch(&dir, &std::env::temp_dir())?.is_none());
        drop(temp);
        assert!(!dir.try_exists()?);
    }
    Ok(())
}

#[test]
fn temporary_parents_cannot_split_arguments_or_replace_the_private_directory() -> Result<()> {
    assert!(private_parent(Path::new(".")).is_none());
    let tmp = tempfile::tempdir_in("/private/tmp")?;
    let workspace = Path::new("/Library/Application Support/run");
    let good = scratch(workspace, tmp.path())?.unwrap();
    assert_eq!(good.path().parent(), Some(tmp.path()));
    let bad = tmp.path().join("writable");
    fs::create_dir(&bad)?;
    fs::set_permissions(&bad, fs::Permissions::from_mode(0o777))?;
    fs::create_dir(bad.join("child"))?;
    std::os::unix::fs::symlink(&bad, tmp.path().join("redirect"))?;
    for name in ["has space", "glob*", "glob[", "glob?"] {
        fs::create_dir(tmp.path().join(name))?;
    }
    for name in [
        "has space",
        "glob*",
        "glob[",
        "glob?",
        "redirect",
        "writable/child",
        "missing",
    ] {
        let path = tmp.path().join(name);
        assert!(private_parent(&path).is_none());
        let fallback = scratch(workspace, &path)?.unwrap();
        assert_eq!(fallback.path().parent(), Some(Path::new("/private/tmp")));
    }
    Ok(())
}
