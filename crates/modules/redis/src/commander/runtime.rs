use super::{Connection, health, package, secrets::Credentials};
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::{
    fs::{self, File},
    net::{Ipv4Addr, TcpListener},
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(super) const PID: &str = "redis-commander.pid";
const PORT: &str = "redis-commander.port";

pub(super) struct Session {
    pub process: OwnedProcess,
    pub node: super::NodeBinding,
    pub redis: std::sync::Arc<Connection>,
    pub http_port: u16,
    pub pid: Option<u32>,
    pub credentials: Credentials,
    pub private: tempfile::TempDir,
}

pub(super) fn log_name(kind: &str) -> Option<&'static str> {
    match kind {
        "redis-commander-start-out" => Some("redis-commander.start.out.log"),
        "redis-commander-start-error" => Some("redis-commander.start.error.log"),
        _ => None,
    }
}

fn private_log(dir: &Path, name: &str) -> Result<File> {
    let path = dir.join(name);
    if path.try_exists()? || path.is_symlink() {
        flyenv_core::files::checked_private_file(&path, dir)?;
    }
    Ok(File::options().create(true).append(true).open(path)?)
}

pub(super) fn retire_markers(root: &Path, owned: Option<u32>) -> Result<()> {
    let file = root.join(PID);
    if file.try_exists()? || file.is_symlink() {
        flyenv_core::files::checked_private_file(&file, root)?;
        let pid = fs::read_to_string(&file)?
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|p| *p > 1)
            .ok_or_else(|| Error::new("ownership", "Unrecognized Redis Commander PID record"))?;
        if owned != Some(pid) {
            #[cfg(unix)]
            {
                let probe = flyenv_platform::command::command_output(
                    Command::new("/bin/ps").args(["-p", &pid.to_string(), "-o", "pid="]),
                    Duration::from_secs(2),
                )?;
                if probe.status.code() != Some(1) {
                    return Err(Error::new(
                        "ownership",
                        "Existing Redis Commander PID is not owned by this session",
                    ));
                }
            }
            #[cfg(not(unix))]
            return Err(Error::new("platform", "PID ownership unavailable"));
        }
        fs::remove_file(file)?;
    }
    let file = root.join(PORT);
    if file.try_exists()? || file.is_symlink() {
        flyenv_core::files::checked_private_file(&file, root)?;
        fs::remove_file(file)?;
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn launch(
    owner: &ManagedDirectory,
    node: super::NodeBinding,
    entry: &Path,
    target: &std::sync::Arc<Connection>,
) -> Result<Session> {
    let root = &owner.path;
    let credentials = Credentials::load(root)?;
    let port = (8081..=8100)
        .find(|&p| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).is_ok())
        .ok_or_else(|| Error::new("inUse", "Redis Commander ports 8081 to 8100 are occupied"))?;
    use std::os::unix::fs::PermissionsExt;
    let private = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .prefix("runtime-")
        .tempdir_in(root)?;
    let mut connection =
        serde_json::json!({"label":"FlyEnv","host":"127.0.0.1","port":target.port,"dbIndex":0});
    if let Some(password) = &target.password {
        let socket = target
            .private
            .as_ref()
            .ok_or_else(|| Error::new("commanderAuth", "Private Redis connection unavailable"))?
            .socket();
        connection = serde_json::json!({"label":"FlyEnv","path":socket,"dbIndex":0,"password":password.as_text()?});
    }
    let config = serde_json::json!({
        "noSave":true, "noLogData":true,
        "server":{"address":"127.0.0.1","port":port,"httpAuth":{"username":credentials.login,"password":credentials.password}},
        "sso":{"enabled":true,"jwtAlgorithms":["HS256"],"allowedIssuer":"FlyEnv","jwtSharedSecret":credentials.sso_secret},
        "connections":[connection]
    });
    package::store(
        &private.path().join("local.json"),
        config.to_string().as_bytes(),
    )?;
    package::store(
        &private.path().join("watch.json"),
        serde_json::json!({"timeout":target.idle_timeout})
            .to_string()
            .as_bytes(),
    )?;
    let filter = private.path().join("bootstrap.cjs");
    package::store(&filter, include_bytes!("bootstrap.cjs"))?;
    let pkg = root.join("node_modules/redis-commander");
    let mut cmd = Command::new(&node.bin);
    let directories = std::env::join_paths([pkg.join("config").as_path(), private.path()])
        .map_err(|_| Error::new("path", "Invalid Redis Commander config directory"))?;
    cmd.env_clear()
        .env("HOME", private.path())
        .env("NODE_CONFIG_DIR", directories)
        .env("NODE_ENV", "production")
        .current_dir(&pkg)
        .arg("--require")
        .arg(filter)
        .arg(entry);
    let logs = owner.create_subdirectory(Path::new("log"))?;
    let stdout = private_log(&logs, log_name("redis-commander-start-out").unwrap())?;
    let stderr = private_log(&logs, log_name("redis-commander-start-error").unwrap())?;
    let process =
        OwnedProcess::start_group(cmd, stdout, stderr, &private.path().join("child.pid"))?;
    Ok(Session {
        process,
        node,
        redis: target.clone(),
        http_port: port,
        pid: None,
        credentials,
        private,
    })
}

#[cfg(not(unix))]
pub(super) fn launch(
    _: &ManagedDirectory,
    _: super::NodeBinding,
    _: &Path,
    _: &std::sync::Arc<Connection>,
) -> Result<Session> {
    Err(Error::new(
        "platform",
        "Redis Commander requires Unix process supervision",
    ))
}

impl Session {
    pub fn owns_pid(&self, pid: u32) -> bool {
        #[cfg(unix)]
        {
            self.process.owns_group_member(pid)
        }
        #[cfg(not(unix))]
        {
            let _ = pid;
            false
        }
    }

    pub fn ready(&mut self, root: &Path, check: impl Fn() -> Result<()>) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(12);
        loop {
            check()?;
            if self.process.try_wait()?.is_some() {
                return Err(Error::new(
                    "commanderStart",
                    "Redis Commander exited before becoming ready",
                ));
            }
            if let Ok(text) = fs::read_to_string(self.private.path().join("child.pid"))
                && let Ok(pid) = text.trim().parse::<u32>()
                && pid > 1
                && self.owns_pid(pid)
            {
                self.pid = Some(pid);
                if health::authenticated(pid, self.http_port, &self.credentials).is_ok() {
                    check()?;
                    // Both the preload and node-config have consumed this private material.
                    fs::remove_file(self.private.path().join("local.json"))?;
                    package::store(&root.join(PID), pid.to_string().as_bytes())?;
                    package::store(&root.join(PORT), self.http_port.to_string().as_bytes())?;
                    return Ok(());
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "commanderHealth",
                    "Redis Commander did not confirm its private listener and authenticated HTTP",
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
    pub fn stop(&mut self) -> Result<()> {
        self.process
            .request_stop(|| Err(Error::new("platform", "Private shutdown unavailable")))?;
        let end = Instant::now() + Duration::from_secs(6);
        loop {
            if self.process.try_wait()?.is_some() {
                return Ok(());
            }
            if Instant::now() >= end {
                return Err(Error::new(
                    "stopping",
                    "Waiting for Redis Commander to exit",
                ));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}
