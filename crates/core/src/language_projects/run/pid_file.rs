//! Project readiness receipt. The launch identity owns stop rights independently of this file.
use super::{LanguageProject, LanguageProjects};
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, lock};
use rustix::fs::{
    AtFlags, Mode, OFlags, RenameFlags, open, openat, renameat_with, statat, unlinkat,
};
use std::{
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read},
    os::unix::fs::MetadataExt,
    path::{Component, PathBuf},
    sync::Mutex,
};

type FileKey = (u64, u64, String);
static STARTING: Mutex<BTreeSet<FileKey>> = Mutex::new(BTreeSet::new());

pub(super) struct ProjectPid {
    path: PathBuf,
    parent: File,
    name: OsString,
    key: FileKey,
    backup: Option<(String, File, String)>,
}

impl Drop for ProjectPid {
    fn drop(&mut self) {
        let _ = self.restore();
        if let Ok(mut paths) = STARTING.lock() {
            paths.remove(&self.key);
        }
    }
}

fn invalid() -> Error {
    Error::new("ownership", "Invalid or unowned project PID file")
}

impl ProjectPid {
    pub(super) fn preflight(
        projects: &LanguageProjects,
        project: &LanguageProject,
        owns: &dyn Fn(u32) -> bool,
    ) -> Result<()> {
        Self::validate(projects, project, Some(owns)).map(|_| ())
    }

    fn validate(
        projects: &LanguageProjects,
        project: &LanguageProject,
        running: Option<&dyn Fn(u32) -> bool>,
    ) -> Result<Option<Self>> {
        if project.pid_path.is_empty() {
            return Ok(None);
        }
        let path = project.path.join(&project.pid_path);
        projects.permit_user_file(&path, true)?;
        let relative = path.strip_prefix(&project.path).map_err(|_| invalid())?;
        let name = path.file_name().ok_or_else(invalid)?.to_owned();
        let inputs = [
            ".flyenv",
            &project.env_file,
            &project.run_file,
            &project.bin_bin,
        ]
        .into_iter()
        .chain(
            project
                .config_path
                .iter()
                .chain(&project.log_path)
                .map(|file| file.path.as_str()),
        )
        .filter(|input| !input.is_empty())
        .map(|input| project.path.join(input));
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
            || inputs.clone().any(|input| input == path)
        {
            return Err(invalid());
        }
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut parent = open(&project.path, flags, Mode::empty()).map_err(io::Error::from)?;
        for part in relative.parent().ok_or_else(invalid)?.components() {
            parent =
                openat(&parent, part.as_os_str(), flags, Mode::empty()).map_err(io::Error::from)?;
        }
        let directory = File::from(parent);
        let meta = directory.metadata()?;
        let key = (
            meta.dev(),
            meta.ino(),
            name.to_string_lossy().to_lowercase(),
        );
        if !lock(&STARTING)?.insert(key.clone()) {
            return Err(Error::new(
                "busy",
                "Another project is waiting for this PID file",
            ));
        }
        let mut pid = Self {
            path,
            name,
            key,
            parent: directory,
            backup: None,
        };
        if let Some((file, text)) = pid.read()? {
            let meta = file.metadata()?;
            for input in inputs {
                if let Ok(other) = input.metadata()
                    && other.dev() == meta.dev()
                    && other.ino() == meta.ino()
                {
                    return Err(invalid());
                }
            }
            let old = parse(&text)?;
            // SAFETY: getpgid only queries a positive PID.
            if !running.is_some_and(|owns| owns(old))
                && (unsafe { libc::getpgid(old as i32) } != -1
                    || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH))
            {
                return Err(invalid());
            }
            if running.is_some() {
                return Ok(Some(pid));
            }
            pid.check_identity(&file, &pid.name)?;
            let backup = format!(".flyenv-{}.pid", super::super::project_id()?);
            renameat_with(
                &pid.parent,
                &pid.name,
                &pid.parent,
                backup.as_str(),
                RenameFlags::NOREPLACE,
            )
            .map_err(io::Error::from)?;
            pid.backup = Some((backup, file, text));
            pid.check_backup()?;
        }
        Ok(Some(pid))
    }

    pub(super) fn prepare(
        projects: &LanguageProjects,
        project: &LanguageProject,
    ) -> Result<Option<Self>> {
        Self::validate(projects, project, None)
    }

    pub(super) fn restore(&mut self) -> Result<()> {
        if let Some((backup, _, _)) = self.backup.take() {
            // Never overwrite a file created by the command or another writer.
            renameat_with(
                &self.parent,
                backup.as_str(),
                &self.parent,
                &self.name,
                RenameFlags::NOREPLACE,
            )
            .map_err(|error| {
                Error::new(
                    "ownership",
                    format!(
                        "Could not restore the previous PID file ({error}). Backup: {}",
                        self.path.with_file_name(backup).display()
                    ),
                )
            })?;
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub(super) fn commit_terminal(&mut self) -> Result<()> {
        if let Err(error) = self.commit() {
            // A newly registered service owns the current receipt. Never
            // replace it with an old one or lose the path of a changed backup.
            if let Some((name, _, _)) = self.backup.take() {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Terminal service is running. {}. Previous PID backup: {}",
                        error.message,
                        self.path.with_file_name(name).display()
                    ),
                ));
            }
            return Err(error);
        }
        Ok(())
    }

    fn check_backup(&self) -> Result<()> {
        if let Some((name, file, original)) = &self.backup {
            self.check_identity(file, OsStr::new(name))?;
            let mut copy = file.try_clone()?;
            io::Seek::rewind(&mut copy)?;
            let mut text = String::new();
            copy.take(65).read_to_string(&mut text)?;
            if text != *original {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub(super) fn commit(&mut self) -> Result<()> {
        self.check_backup()?;
        if let Some((name, _, _)) = &self.backup {
            unlinkat(&self.parent, name.as_str(), AtFlags::empty()).map_err(io::Error::from)?;
            self.backup = None;
        }
        Ok(())
    }

    fn check_identity(&self, file: &File, name: &OsStr) -> Result<()> {
        let meta = file.metadata()?;
        let current =
            statat(&self.parent, name, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from)?;
        let parent = self.parent.metadata()?;
        let directory = self.path.parent().ok_or_else(invalid)?;
        let named = directory.metadata()?;
        if !meta.is_file() || meta.nlink() != 1 || current.st_nlink != 1
            || meta.dev() != current.st_dev as u64 || meta.ino() != current.st_ino as u64
            || parent.dev() != named.dev() || parent.ino() != named.ino()
            || directory.canonicalize()? != directory
            // SAFETY: geteuid has no arguments and reads the current process identity.
            || meta.uid() != unsafe { libc::geteuid() }
        {
            return Err(invalid());
        }
        Ok(())
    }

    fn read(&self) -> Result<Option<(File, String)>> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let mut file = match openat(&self.parent, &self.name, flags, Mode::empty()) {
            Ok(fd) => File::from(fd),
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(error) => return Err(io::Error::from(error).into()),
        };
        self.check_identity(&file, &self.name)?;
        let mut text = String::new();
        file.by_ref().take(65).read_to_string(&mut text)?;
        if text.len() > 64 {
            return Err(invalid());
        }
        Ok(Some((file, text)))
    }

    fn candidate(&self) -> Result<Option<(File, String, u32)>> {
        let Some((file, text)) = self.read()? else {
            return Ok(None);
        };
        if text.trim().is_empty() {
            return Ok(None);
        }
        let pid = parse(&text)?;
        Ok(Some((file, text, pid)))
    }

    #[cfg(target_os = "macos")]
    pub(super) fn terminal_candidate(&self) -> Result<Option<u32>> {
        let Some((file, text, pid)) = self.candidate()? else {
            return Ok(None);
        };
        self.check_identity(&file, &self.name)?;
        if !self.read()?.is_some_and(|(_, current)| current == text) {
            return Err(invalid());
        }
        Ok(Some(pid))
    }

    pub(super) fn read_ready(&self, child: &OwnedProcess) -> Result<Option<u32>> {
        let Some((file, text, pid)) = self.candidate()? else {
            return Ok(None);
        };
        if child.group_id() == Some(pid) || !child.owns_group_member(pid) {
            return Err(invalid());
        }
        self.check_identity(&file, &self.name)?;
        if text != text.trim() {
            let identity = crate::files::file_id(&file.metadata()?)?;
            crate::files::save_private_config_bound(
                &self.path,
                self.path.parent().ok_or_else(invalid)?,
                text.trim(),
                &crate::files::config_revision(text.as_bytes()),
                &identity,
            )?;
        }
        if !self
            .read()?
            .is_some_and(|(_, current)| current == text.trim())
        {
            return Err(invalid());
        }
        Ok(Some(pid))
    }
}

fn parse(text: &str) -> Result<u32> {
    let value = text.trim();
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid());
    }
    value
        .parse::<u32>()
        .ok()
        .filter(|&pid| pid > 4 && pid <= i32::MAX as u32)
        .ok_or_else(invalid)
}
