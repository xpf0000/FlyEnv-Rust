//! Read only the per-account transient unit created by linux_ftp.go. The
//! root daemon's /proc/PID/exe may be unreadable to the desktop account.
use super::*;

pub(crate) fn inspect_job() -> Result<Option<Job>> {
    // SAFETY: getuid has no arguments or failure mode.
    let uid = unsafe { libc::getuid() };
    let unit = format!("flyenv-pure-ftpd-{uid}.service");
    let output = command_output(
        Command::new("/usr/bin/systemctl")
            .env_clear()
            .env("LC_ALL", "C")
            .env("PATH", "/usr/bin:/bin")
            .args([
                "--system",
                "--no-pager",
                "show",
                &unit,
                "--property=Id,LoadState,Description,ActiveState,MainPID,Transient,ExecStart",
            ]),
        Duration::from_secs(5),
    )?;
    if !output.status.success() {
        return Err(unverified());
    }
    inspect(
        std::str::from_utf8(&output.stdout).map_err(|_| unverified())?,
        uid,
    )
}

fn inspect(text: &str, uid: u32) -> Result<Option<Job>> {
    let field = |key: &str| {
        text.lines()
            .find_map(|v| v.strip_prefix(key))
            .ok_or_else(unverified)
    };
    if field("Id=")? != format!("flyenv-pure-ftpd-{uid}.service") {
        return Err(unverified());
    }
    let pid = field("MainPID=")?
        .parse::<u32>()
        .map_err(|_| unverified())?;
    let active = field("ActiveState=")?;
    if field("LoadState=")? == "not-found" && pid == 0 && active == "inactive" {
        return Ok(None);
    }
    if field("LoadState=")? != "loaded"
        || field("Description=")? != format!("FlyEnv Pure-FTPd UID={uid}")
        || field("Transient=")? != "yes"
        || active != "active"
        || pid == 0
    {
        return Err(unverified());
    }
    let (path, args) = field("ExecStart=")?
        .strip_prefix("{ path=")
        .and_then(|v| v.split_once(" ; argv[]="))
        .ok_or_else(unverified)?;
    let program = Path::new(path);
    if !program.is_absolute()
        || program.file_name().is_none_or(|v| v != "pure-ftpd")
        || !args.starts_with(&format!(
            "{path} /run/flyenv-helper/ftp-{uid}/pure-ftpd.conf ; "
        ))
    {
        return Err(unverified());
    }
    Ok(Some(Job {
        pid: Some(pid),
        program: program.into(),
    }))
}

#[test]
fn unit_description_state_account_and_command_must_match() {
    let unit = "Id=flyenv-pure-ftpd-1000.service\nLoadState=loaded\nActiveState=active\nDescription=FlyEnv Pure-FTPd UID=1000\nMainPID=313\nTransient=yes\nExecStart={ path=/Some Tools/pure-ftpd ; argv[]=/Some Tools/pure-ftpd /run/flyenv-helper/ftp-1000/pure-ftpd.conf ; ignore_errors=no ; }";
    let job = inspect(unit, 1000).unwrap().unwrap();
    assert_eq!(job.pid, Some(313));
    assert_eq!(job.program, Path::new("/Some Tools/pure-ftpd"));
    for (old, new) in [
        ("313", "0"),
        ("Transient=yes", "Transient=no"),
        ("ActiveState=active", "ActiveState=activating"),
        ("UID=1000", "UID=1001"),
        ("ftp-1000/", "ftp-2000/"),
        ("path=/Some", "path=Some"),
        ("argv[]=/Some", "argv[]=/Different"),
    ] {
        assert!(inspect(&unit.replace(old, new), 1000).is_err());
    }
    assert!(inspect(unit, 77).is_err());
    assert!(inspect("Id=flyenv-pure-ftpd-1000.service\nLoadState=not-found\nActiveState=inactive\nMainPID=0",1000).unwrap().is_none());
}
