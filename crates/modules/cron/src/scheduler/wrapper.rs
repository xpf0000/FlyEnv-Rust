use super::{quote, table::cron_command};
use crate::store::Job;
use flyenv_core::files;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

pub(super) struct Wrapper {
    pub path: PathBuf,
    pub created: bool,
}
fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .filter(|s| !s.contains(['\n', '\r']))
        .ok_or_else(|| Error::new("cronPath", "Cron paths must be single-line UTF-8"))
}

pub(super) fn stage(owner: &ManagedDirectory, job: &Job) -> Result<Wrapper> {
    let tasks = owner.create_subdirectory(Path::new("tasks"))?;
    let runs = owner.create_subdirectory(Path::new("runs"))?;
    let tmp = owner.create_subdirectory(Path::new("tmp"))?;
    let history = runs.join(format!("{}.jsonl", job.id));
    if history.is_symlink() || history.try_exists()? {
        files::checked_private_file(&history, &owner.path)?;
    }
    let shell = std::env::var_os("SHELL")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.is_file())
        .unwrap_or_else(|| {
            PathBuf::from(if cfg!(target_os = "macos") {
                "/bin/zsh"
            } else {
                "/bin/bash"
            })
        });
    let home = std::env::home_dir().filter(|directory| directory.is_absolute());
    let work = job
        .draft
        .work_dir
        .as_deref()
        .or(home.as_deref())
        .ok_or_else(|| Error::new("cronPath", "A working directory or user home is required"))?;
    let path_env = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    let mut body = String::from("#!/bin/sh\numask 077\n");
    for (key, value) in [
        ("JOB", job.id.as_str()),
        ("WORK", text(work)?),
        ("ROOT", text(&owner.path)?),
        ("RUN_DIR", text(&tmp)?),
        ("RUNS", text(&runs)?),
        ("HISTORY", text(&history)?),
        ("RUN_SHELL", text(&shell)?),
        ("JOB_PATH", &path_env),
        ("COMMAND", &job.draft.command),
    ] {
        body.push_str(&format!("{key}={}\n", quote(value)));
    }
    let scope = if job.host_id.is_some() {
        "host"
    } else {
        "global"
    };
    body.push_str(&format!(
        "SCOPE={scope}\nHOST_ID={}\n",
        match &job.host_id {
            None => "null".into(),
            Some(crate::HostId::Legacy(id)) => id.to_string(),
            Some(crate::HostId::Site(_)) => quote(&serde_json::to_string(&job.host_id)
                .map_err(|e| Error::new("scheduler", e))?),
        }
    ));
    #[cfg(target_os = "macos")]
    let (locker, lockline, fd_stat, path_stat) = (
        "/usr/bin/lockf",
        "exec /usr/bin/lockf -ks -t 0 \"$lock\" /bin/sh \"$0\" --locked",
        "/usr/bin/stat -f '%d:%i:%l' <&3",
        "/usr/bin/stat -f '%d:%i:%l' \"$HISTORY\"",
    );
    #[cfg(not(target_os = "macos"))]
    let (locker, lockline, fd_stat, path_stat) = (
        "/usr/bin/flock",
        "exec /usr/bin/flock -n -E 0 \"$lock\" /bin/sh \"$0\" --locked",
        "/usr/bin/stat -L -c '%d:%i:%h' /proc/self/fd/3",
        "/usr/bin/stat -c '%d:%i:%h' \"$HISTORY\"",
    );
    if !Path::new(locker).is_file() {
        return Err(Error::new(
            "scheduler",
            "The system advisory lock utility is unavailable",
        ));
    }
    body.push_str(
        &include_str!("wrapper.sh")
            .replace("@LOCK@", lockline)
            .replace("@FD_STAT@", fd_stat)
            .replace("@PATH_STAT@", path_stat),
    );
    let digest = format!("{:x}", Sha256::digest(body.as_bytes()));
    let path = tasks.join(format!("{}-{digest}.sh", job.id));
    cron_command(&path)?;
    if path.is_symlink() || path.try_exists()? {
        files::checked_private_file(&path, &owner.path)?;
        let md = path.metadata()?;
        if md.len() != body.len() as u64
            || md.permissions().mode() & 0o777 != 0o700
            || fs::read(&path)? != body.as_bytes()
        {
            return Err(Error::new(
                "cronWrapper",
                "The existing scheduled wrapper does not match its revision",
            ));
        }
        return Ok(Wrapper {
            path,
            created: false,
        });
    }
    let mut staged = tempfile::NamedTempFile::new_in(tasks)?;
    staged.write_all(body.as_bytes())?;
    staged
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o700))?;
    staged.as_file().sync_all()?;
    staged.persist_noclobber(&path).map_err(|e| e.error)?;
    Ok(Wrapper {
        path,
        created: true,
    })
}

pub(super) fn retire(owner: &ManagedDirectory, path: &Path) -> Result<()> {
    if path.try_exists()? || path.is_symlink() {
        fs::remove_file(files::checked_private_file(path, &owner.path)?)?;
    }
    Ok(())
}

// An old schedule's path alone cannot authorize unlinking replacement user data at that path.
pub(super) fn owned_contents(owner: &ManagedDirectory, id: &str, path: &Path) -> Result<bool> {
    if !path.try_exists()? {
        return Ok(!path.is_symlink());
    }
    files::checked_private_file(path, &owner.path)?;
    if path.metadata()?.len() > 512 * 1024 {
        return Ok(false);
    }
    let bytes = fs::read(path)?;
    let name = path
        .file_name()
        .and_then(|p| p.to_str())
        .unwrap_or_default();
    if name == format!("{id}.sh") {
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Ok(false);
        };
        let log = owner.path.join("runs").join(format!("{id}.jsonl"));
        let Some(log) = log.to_str() else {
            return Ok(false);
        };
        return Ok(
            text.starts_with(&format!("#!/bin/sh\nJOB_ID={}\n", quote(id)))
                && text
                    .lines()
                    .any(|line| line == format!("LOG_FILE={}", quote(log)))
                && text.trim_end().ends_with("exit \"$EXIT_CODE\""),
        );
    }
    Ok(name == format!("{id}-{:x}.sh", Sha256::digest(&bytes)))
}
