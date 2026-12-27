use std::path::PathBuf;

pub fn macos_default_root(home: &std::path::Path) -> PathBuf {
    home.join("Library/Application Support/FlyEnv-Native-PoC")
}

/// HOME is overridable (e.g. isolated desktop profiles). Only the owner's
/// actual default application directory can enroll a missing system Helper
/// without first explicitly binding the profile in Site settings.
#[cfg(target_os = "macos")]
pub fn is_account_default_root(root: &std::path::Path) -> bool {
    use std::{
        ffi::{CStr, OsStr},
        mem::MaybeUninit,
        os::unix::ffi::OsStrExt,
        path::Path,
    };
    let mut entry = MaybeUninit::<libc::passwd>::uninit();
    let mut found = std::ptr::null_mut();
    let mut buf = vec![0u8; 16384];
    // SAFETY: getpwuid_r fills entry and its strings in the caller's live
    // buffer. Use them only after a successful, non-null lookup.
    unsafe {
        if libc::getpwuid_r(
            libc::getuid(),
            entry.as_mut_ptr(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            &mut found,
        ) != 0
            || found.is_null()
        {
            return false;
        }
        let dir = entry.assume_init().pw_dir;
        if dir.is_null() {
            return false;
        }
        let home = Path::new(OsStr::from_bytes(CStr::from_ptr(dir).to_bytes()));
        home.is_absolute() && root == macos_default_root(home)
    }
}

pub fn data_dir() -> Result<PathBuf, String> {
    if let Some(root) = std::env::var_os("FLYENV_POC_HOME") {
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err("FLYENV_POC_HOME must be absolute".into());
        }
        return Ok(root);
    }
    #[cfg(target_os = "macos")]
    return std::env::var_os("HOME")
        .map(|home| macos_default_root(std::path::Path::new(&home)))
        .ok_or_else(|| "Missing user data directory".to_string());
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    #[cfg(not(target_os = "macos"))]
    base.map(|base| base.join("FlyEnv-Native-PoC"))
        .ok_or_else(|| "Missing user data directory".to_string())
}

/// Electron RunPath.ts and ServerPath.ts. The application's own preferences,
/// locks and receipts have a different lifetime from the shared server data.
#[derive(Clone, Debug)]
pub struct ServerPaths {
    pub run: PathBuf,
    pub server: PathBuf,
    pub app: PathBuf,
}

impl ServerPaths {
    #[cfg(target_os = "macos")]
    fn macos(home: &std::path::Path, override_root: Option<PathBuf>) -> std::io::Result<Self> {
        let run = match override_root.filter(|path| !path.as_os_str().is_empty()) {
            Some(path) => std::path::absolute(path)?,
            None => {
                let old = home.join("Library/PhpWebStudy");
                if old.try_exists()? {
                    old
                } else {
                    home.join("Library/FlyEnv")
                }
            }
        };
        Ok(Self {
            server: run.join("server"),
            app: run.join("app"),
            run,
        })
    }

    #[cfg(target_os = "macos")]
    pub fn current() -> std::io::Result<&'static Self> {
        static PATHS: std::sync::OnceLock<ServerPaths> = std::sync::OnceLock::new();
        if let Some(paths) = PATHS.get() {
            return Ok(paths);
        }
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let custom = std::env::var_os("FLYENV_DATA_ROOT").map(PathBuf::from);
        if !home.is_absolute() && custom.as_ref().is_none_or(|p| p.as_os_str().is_empty()) {
            return Err(std::io::Error::other("Missing user data directory"));
        }
        let paths = Self::macos(&home, custom)?;
        Ok(PATHS.get_or_init(|| paths))
    }

    /// Explicit profiles and embedded contexts must never acquire the user's
    /// server directory. Only the normal desktop profile shares it with FlyEnv.
    pub fn for_profile(profile: &std::path::Path) -> std::io::Result<Option<&'static Self>> {
        #[cfg(target_os = "macos")]
        if std::env::var_os("FLYENV_POC_HOME").is_none()
            && let Some(home) = std::env::var_os("HOME")
            && profile == macos_default_root(home.as_ref())
        {
            return Self::current().map(Some);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = profile;
        Ok(None)
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn macos_run_path_selects_one_tree_for_app_and_server() -> std::io::Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path();
    let old = home.join("Library/PhpWebStudy");
    let new = home.join("Library/FlyEnv");
    let custom = home.join("custom folder");
    assert_eq!(ServerPaths::macos(home, None)?.server, new.join("server"));
    std::fs::create_dir_all(new)?;
    std::fs::create_dir_all(&old)?;
    for (setting, expected) in [
        (None, &old),
        (Some(PathBuf::new()), &old),
        (Some(custom.clone()), &custom),
    ] {
        let paths = ServerPaths::macos(home, setting)?;
        assert_eq!(paths.app, expected.join("app"));
        assert_eq!(paths.server, expected.join("server"));
    }
    Ok(())
}
