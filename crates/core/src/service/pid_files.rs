//! Optional compatibility records for foreground services. The service owns
//! its child independently of these files. Never derive a signal target from
//! a desktop marker, even when its file name and contents look familiar.
use crate::{service_files as files, user_config};
use flyenv_platform::{paths::check_profile, version_cache::Fingerprint};
use flyenv_shared::{Error, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
#[cfg(unix)]
use std::{io, os::unix::fs::MetadataExt};

#[derive(PartialEq, Eq)]
struct Marker {
    pid: Option<i32>,
    identity: Fingerprint,
}

impl Marker {
    fn unregistered(&self, dir: &Path, module: &Path) -> bool {
        let Some(pid) = self.pid else {
            // Legacy desktop files may be blank before registration. Private
            // program-owned files still require a valid, verifiably dead PID.
            return dir != module;
        };
        #[cfg(unix)]
        {
            // SAFETY: signal zero probes a positive PID. Only ESRCH proves absence.
            (unsafe { libc::kill(pid, 0) }) != 0
                && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        }
        #[cfg(windows)]
        {
            flyenv_platform::process::pid_missing(pid as u32)
        }
    }
}

#[derive(Default)]
pub struct DesktopPidFiles {
    pending: Vec<PathBuf>,
    live: Vec<(PathBuf, Marker)>,
}

impl DesktopPidFiles {
    pub fn service(module: &Path) -> Result<Self> {
        let root = user_config::server_directory(module)?;
        if root == module {
            return Ok(Self::default());
        }
        let name = module
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| Error::new("path", "Missing service name"))?;
        let shared = root
            .parent()
            .ok_or_else(|| Error::new("path", "Missing service base"))?
            .join("pid");
        Self::prepare(module, &[&root, &shared], name)
    }

    /// Some Windows programs write their own PID marker in the older private
    /// layout. A forced job exit does not run a program's shutdown handler.
    /// Retire only the marker whose contents and identity we observed at ready.
    #[cfg(windows)]
    pub fn with_private_marker(mut self, module: &Path) -> Result<Self> {
        let name = module
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| Error::new("path", "Invalid service name"))?;
        let mut private = Self::prepare(module, &[module], name)?;
        self.pending.append(&mut private.pending);
        Ok(self)
    }

    /// A separately launched panel registers only its own marker under the
    /// parent service. It must never replace the parent service's PID.
    pub fn companion(module: &Path, name: &str) -> Result<Self> {
        let root = user_config::server_directory(module)?;
        if root == module {
            return Ok(Self::default());
        }
        Self::prepare(module, &[&root], name)
    }

    fn prepare(module: &Path, dirs: &[&Path], name: &str) -> Result<Self> {
        if name.is_empty() || Path::new(name).file_name().and_then(|s| s.to_str()) != Some(name) {
            return Err(Error::new("path", "Invalid PID file name"));
        }
        #[cfg(unix)]
        let uid = module.metadata()?.uid();
        #[cfg(windows)]
        flyenv_platform::windows_private::directory_index(module)?;
        let mut pending = Vec::new();
        for &dir in dirs {
            check_profile(dir)?;
            fs::create_dir_all(dir)?;
            let meta = dir.symlink_metadata()?;
            #[cfg(unix)]
            let valid = meta.uid() == uid && meta.mode() & 0o022 == 0;
            #[cfg(windows)]
            let valid = flyenv_platform::windows_private::directory_index(dir).is_ok();
            if !meta.is_dir() || dir.canonicalize()? != dir || !valid {
                return Err(Error::new("ownership", dir.display()));
            }
            let path = dir.join(format!("{name}.pid"));
            if path.is_symlink() || path.try_exists()? {
                let original = read_marker(&path)?;
                if !original.unregistered(dir, module) {
                    return Err(Error::new(
                        "ownership",
                        format!(
                            "{} still refers to a live or unverifiable process",
                            path.display()
                        ),
                    ));
                }
                remove_unchanged(&path, &original)?;
            }
            pending.push(path);
        }
        Ok(Self {
            pending,
            ..Default::default()
        })
    }

    pub(super) fn publish(&mut self, pid: u32) {
        for path in self.pending.drain(..) {
            match publish_marker(&path, pid) {
                Ok(id) => self.live.push((path, id)),
                Err(e) => eprintln!("Could not register {}: {e}", path.display()),
            }
        }
    }

    pub(super) fn reaped(&mut self) {
        self.pending.clear();
        for (path, id) in self.live.drain(..) {
            if let Err(e) = remove_unchanged(&path, &id) {
                eprintln!("Could not retire {}: {e}", path.display());
            }
        }
    }
}

fn read_marker(path: &Path) -> Result<Marker> {
    let dir = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing PID directory"))?;
    files::checked_private_file(path, dir)?;
    let identity = Fingerprint::read(path)?;
    let meta = path.metadata()?;
    #[cfg(unix)]
    if meta.uid() != dir.metadata()?.uid() {
        return Err(Error::new("ownership", path.display()));
    }
    if meta.len() > 32 {
        return Err(Error::new("ownership", path.display()));
    }
    let text = fs::read_to_string(path)?;
    let pid = if text.trim().is_empty() {
        None
    } else {
        Some(
            text.trim()
                .parse::<i32>()
                .ok()
                .filter(|pid| *pid > 1)
                .ok_or_else(|| Error::new("ownership", "Unrecognized service PID file"))?,
        )
    };
    if Fingerprint::read(path)? != identity {
        return Err(Error::new("ownership", path.display()));
    }
    Ok(Marker { pid, identity })
}

fn publish_marker(path: &Path, pid: u32) -> Result<Marker> {
    let dir = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing PID directory"))?;
    if dir.canonicalize()? != dir {
        return Err(Error::new("ownership", dir.display()));
    }
    if !path.try_exists()? {
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        write!(temp, "{pid}")?;
        temp.persist_noclobber(path).map_err(|e| e.error)?;
    }
    // Some servers create the module PID themselves before readiness.
    let marker = read_marker(path)?;
    if marker.pid.map(|actual| actual as u32) != Some(pid) {
        return Err(Error::new("ownership", path.display()));
    }
    Ok(marker)
}

fn remove_unchanged(path: &Path, original: &Marker) -> Result<()> {
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(());
    }
    #[cfg(windows)]
    let selected = flyenv_platform::windows_private::PendingRemoval::capture(path)?;
    let current = read_marker(path)?;
    if &current != original {
        return Err(Error::new("ownership", "Service PID file was replaced"));
    }
    #[cfg(windows)]
    return Ok(flyenv_platform::windows_private::PendingRemoval::remove(
        vec![selected],
    )?);
    #[cfg(unix)]
    {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| Error::new("path", "Invalid PID file"))?;
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing PID file directory"))?;
        files::remove_private_files(parent, Path::new(""), &[name.into()])
    }
}

#[cfg(all(unix, test))]
mod tests {
    use super::*;
    #[test]
    fn only_verified_blank_desktop_markers_are_unregistered() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let module = temp.path().canonicalize()?;
        let desktop = module.join("desktop");
        fs::create_dir(&desktop)?;
        let path = desktop.join("temporal-ui.pid");
        let prepare = || DesktopPidFiles::prepare(&module, &[&desktop], "temporal-ui");
        for text in ["", " \r\n\t"] {
            fs::write(&path, text)?;
            let mut markers = prepare()?;
            assert!(!path.exists());
            markers.publish(std::process::id());
            assert_eq!(fs::read_to_string(&path)?, std::process::id().to_string());
            markers.reaped();
            assert!(!path.exists());
        }
        for text in ["stale", "0", "-1", "1", "2 junk"] {
            fs::write(&path, text)?;
            assert!(prepare().is_err());
            assert_eq!(fs::read_to_string(&path)?, text);
        }
        fs::write(&path, "")?;
        let old = read_marker(&path)?;
        fs::rename(&path, desktop.join("previous"))?;
        fs::write(&path, "")?;
        assert!(remove_unchanged(&path, &old).is_err());
        assert!(path.is_file());
        fs::hard_link(&path, desktop.join("alias"))?;
        assert!(prepare().is_err());
        assert!(path.is_file());
        let private = module.join("example.pid");
        fs::write(&private, "")?;
        assert!(DesktopPidFiles::prepare(&module, &[&module], "example").is_err());
        assert!(private.is_file());
        Ok(())
    }

    #[test]
    fn desktop_markers_reject_live_and_replaced_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let dirs = [root.join("example"), root.join("pid")];
        let prepare = || DesktopPidFiles::prepare(&root, &[&dirs[0], &dirs[1]], "example");
        let mut markers = prepare()?;
        let pid = std::process::id();
        let [module, shared] = dirs.clone().map(|d| d.join("example.pid"));
        fs::write(&module, pid.to_string())?;
        markers.publish(pid);
        assert_eq!(fs::read_to_string(&shared)?, pid.to_string());
        assert!(prepare().is_err());
        fs::rename(&shared, shared.with_extension("old"))?;
        fs::write(&shared, pid.to_string())?;
        markers.reaped();
        assert!(!module.exists() && shared.is_file());
        std::os::unix::fs::symlink(&shared, &module)?;
        assert!(prepare().is_err());
        assert!(shared.is_file());
        Ok(())
    }
}
