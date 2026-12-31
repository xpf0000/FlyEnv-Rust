use std::path::PathBuf;

/// Electron's production userData and sessionData. This choice is independent
/// of RunPath (including FLYENV_DATA_ROOT) and is made before creating files.
pub fn macos_default_root(home: &std::path::Path) -> PathBuf {
    let support = home.join("Library/Application Support");
    let original = support.join("PhpWebStudy");
    if original.is_symlink() || original.try_exists().unwrap_or(true) {
        original
    } else {
        support.join("FlyEnv")
    }
}

fn absolute(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.parent().is_some())
}

#[cfg(any(test, windows, target_os = "macos"))]
fn portable_base(setting: Option<PathBuf>) -> std::io::Result<Option<PathBuf>> {
    // A portable executable may be placed directly at a volume/share root.
    // A malformed portable setting must not select the installed user.
    let base = setting.filter(|p| !p.as_os_str().is_empty());
    if base.as_ref().is_some_and(|p| !p.is_absolute()) {
        return Err(std::io::Error::other("Invalid portable directory"));
    }
    Ok(base)
}

#[cfg(any(windows, target_os = "macos"))]
fn portable() -> std::io::Result<Option<PathBuf>> {
    portable_base(std::env::var_os("PORTABLE_EXECUTABLE_DIR").map(PathBuf::from))
}

#[cfg(any(windows, target_os = "macos"))]
fn original_profile() -> Option<PathBuf> {
    if let Some(portable) = portable().ok()? {
        return Some(portable.join("FlyEnv-Data"));
    }
    #[cfg(target_os = "macos")]
    return Some(macos_default_root(&absolute("HOME")?));
    #[cfg(windows)]
    {
        let support = absolute("APPDATA")?;
        let old = support.join("PhpWebStudy");
        Some(if old.is_symlink() || old.try_exists().unwrap_or(true) {
            old
        } else {
            support.join("FlyEnv")
        })
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
fn original_profile() -> Option<PathBuf> {
    absolute("XDG_CONFIG_HOME")
        .or_else(|| absolute("HOME").map(|p| p.join(".config")))
        .map(|p| p.join("FlyEnv"))
}

/// SessionData and userData are assigned together by the original main/index.ts.
/// A redirected or inaccessible profile cannot silently select a different one.
pub fn desktop_profile() -> Result<&'static std::path::Path, String> {
    static PROFILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(root) = PROFILE.get() {
        return Ok(root);
    }
    let root = original_profile().ok_or_else(|| "Missing user data directory".to_string())?;
    check_profile(&root).map_err(|_| "Invalid user data directory".to_string())?;
    Ok(PROFILE.get_or_init(|| root))
}

pub fn check_profile(path: &std::path::Path) -> std::io::Result<()> {
    if !path.is_absolute() {
        return Err(std::io::Error::other("Expected an absolute directory"));
    }
    for parent in path.ancestors() {
        let meta = match parent.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return Err(std::io::Error::other("Redirected profile"));
            }
        }
        if !meta.is_dir() {
            return Err(std::io::Error::other("Invalid profile directory"));
        }
    }
    Ok(())
}

/// Embedded contexts and explicit profiles cannot write the desktop stores.
pub fn is_desktop_profile(root: &std::path::Path) -> bool {
    if std::env::var_os("FLYENV_POC_HOME").is_some() || root.is_symlink() {
        return false;
    }
    data_dir().is_ok_and(|path| {
        #[cfg(windows)]
        if path != root {
            return path.canonicalize().is_ok_and(|p| p == root) && check_profile(&path).is_ok();
        }
        path == root
    })
}

/// The installed Windows helper is not authorized for a portable root.
/// Its managed directory list must never replace Electron's shell grants.
#[cfg(windows)]
pub fn portable_profile(root: &std::path::Path) -> std::io::Result<bool> {
    Ok(is_desktop_profile(root) && portable()?.is_some())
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
        home.is_absolute() && root == macos_default_root(home) && is_desktop_profile(root)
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
    #[cfg(windows)]
    if portable()
        .map_err(|_| "Invalid portable directory")?
        .is_none()
    {
        // The installed Windows broker explicitly checks this exact path.
        // Keep it private. Portable sessions have their own profile and must
        // never consume this installation's credentials or privilege receipts.
        let dir = absolute("LOCALAPPDATA")
            .ok_or("Missing local application data")?
            .join("FlyEnv-Native-PoC");
        check_profile(&dir).map_err(|_| "Invalid local application data")?;
        return Ok(dir);
    }
    desktop_profile().map(std::path::Path::to_owned)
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
                if old.is_symlink() || old.try_exists()? {
                    old
                } else {
                    home.join("Library/FlyEnv")
                }
            }
        };
        Ok(Self::from_run(run))
    }

    fn from_run(run: PathBuf) -> Self {
        Self {
            server: run.join("server"),
            app: run.join("app"),
            run,
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn current() -> std::io::Result<&'static Self> {
        static PATHS: std::sync::OnceLock<ServerPaths> = std::sync::OnceLock::new();
        if let Some(paths) = PATHS.get() {
            return Ok(paths);
        }
        let run = if let Some(path) = std::env::var_os("FLYENV_DATA_ROOT").filter(|p| !p.is_empty())
        {
            std::path::absolute(path)?
        } else {
            #[cfg(windows)]
            {
                windows_run(portable()?, &std::env::current_exe()?)?
            }
            #[cfg(not(windows))]
            {
                desktop_profile().map_err(std::io::Error::other)?.to_owned()
            }
        };
        Ok(PATHS.get_or_init(|| Self::from_run(run)))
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
        // macOS RunPath resolves ../../ relative to Electron userData.
        let base = portable()?.map(|base| base.parent().unwrap_or(&base).to_owned());
        let paths = if let Some(base) = base
            && custom.as_ref().is_none_or(|p| p.as_os_str().is_empty())
        {
            let old = base.join("PhpWebStudy");
            let run = if old.is_symlink() || old.try_exists()? {
                old
            } else {
                base.join("FlyEnv")
            };
            Self::from_run(run)
        } else {
            Self::macos(&home, custom)?
        };
        Ok(PATHS.get_or_init(|| paths))
    }

    /// Opt-in for publishers with native AppDir and server/cache layouts.
    /// A private context must never inherit the account's service directories.
    pub fn for_service_profile(profile: &std::path::Path) -> std::io::Result<Option<Self>> {
        if !is_desktop_profile(profile) {
            return Ok(None);
        }
        let paths = Self::current()?;
        #[cfg(windows)]
        {
            // Match canonical directory receipts even on a fresh installation,
            // without creating the run directory during a read-only query.
            check_profile(&paths.run)?;
            let base = paths
                .run
                .ancestors()
                .find(|p| p.exists())
                .ok_or_else(|| std::io::Error::other("Missing FlyEnv volume"))?;
            let pending = paths
                .run
                .strip_prefix(base)
                .map_err(std::io::Error::other)?;
            Ok(Some(Self::from_run(base.canonicalize()?.join(pending))))
        }
        #[cfg(not(windows))]
        Ok(Some(paths.clone()))
    }

    /// Explicit profiles and embedded contexts must never acquire the user's
    /// server directory. Only the normal desktop profile shares it with FlyEnv.
    pub fn for_profile(profile: &std::path::Path) -> std::io::Result<Option<&'static Self>> {
        #[cfg(target_os = "macos")]
        if is_desktop_profile(profile) {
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

#[cfg(windows)]
pub fn local_date() -> String {
    let mut date = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    // SAFETY: date is writable for one SYSTEMTIME.
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut date) };
    format!("{:04}-{:02}-{:02}", date.wYear, date.wMonth, date.wDay)
}

// RunPath.ts resolves two historical installation layouts from the executable.
// This is a discovery path only. The privilege broker uses its own root.
#[cfg(any(test, windows))]
fn windows_run(portable: Option<PathBuf>, exe: &std::path::Path) -> std::io::Result<PathBuf> {
    let installed = portable.is_none();
    let base = portable
        .as_deref()
        .or_else(|| exe.parent()?.parent())
        .ok_or_else(|| std::io::Error::other("Missing installation directory"))?;
    let old = base.join("PhpWebStudy-Data");
    if old.is_symlink() || old.try_exists()? {
        return Ok(old);
    }
    if installed && let Some(parent) = base.parent() {
        let older = parent.join("PhpWebStudy-Data");
        if older.is_symlink() || older.try_exists()? {
            return Ok(older);
        }
    }
    Ok(base.join("FlyEnv-Data"))
}

#[cfg(test)]
#[test]
fn portable_volume_roots_are_not_installed_profiles() -> std::io::Result<()> {
    assert!(portable_base(None)?.is_none());
    assert!(portable_base(Some(PathBuf::new()))?.is_none());
    assert!(portable_base(Some(PathBuf::from("relative"))).is_err());
    #[cfg(windows)]
    let roots = [r"E:\", r"\\server\share\"];
    #[cfg(not(windows))]
    let roots = ["/"];
    for root in roots {
        let base = Some(PathBuf::from(root));
        assert_eq!(portable_base(base.clone())?, base);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn installed_and_portable_run_paths_use_separate_precedence() -> std::io::Result<()> {
    let tmp = tempfile::tempdir()?;
    let base = tmp.path().join("apps");
    let exe = base.join("FlyEnv/FlyEnv.exe");
    std::fs::create_dir_all(exe.parent().unwrap())?;
    assert_eq!(windows_run(None, &exe)?, base.join("FlyEnv-Data"));
    let older = tmp.path().join("PhpWebStudy-Data");
    std::fs::create_dir(&older)?;
    assert_eq!(windows_run(None, &exe)?, older);
    assert_eq!(
        windows_run(Some(base.clone()), &exe)?,
        base.join("FlyEnv-Data")
    );
    let old = base.join("PhpWebStudy-Data");
    std::fs::create_dir(&old)?;
    assert_eq!(windows_run(None, &exe)?, old);
    assert_eq!(windows_run(Some(base), &exe)?, old);
    Ok(())
}
