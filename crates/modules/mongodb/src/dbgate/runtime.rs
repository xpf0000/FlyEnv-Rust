use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_core::{
    files::checked_private_file,
    node_package::{NodeBinding, store},
    web_panel::owned_connection,
};
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
struct Credentials {
    login: String,
    password: String,
}
impl Credentials {
    fn load(root: &Path) -> Result<Self> {
        let file = root.join("dbgate.credentials.json");
        if file.try_exists()? || file.is_symlink() {
            checked_private_file(&file, root)?;
            if file.metadata()?.len() > 4096 {
                return Err(Error::new("credentials", "Invalid DbGate credentials"));
            }
            let value: Self = serde_json::from_slice(&fs::read(&file)?)
                .map_err(|_| Error::new("credentials", "Cannot read DbGate credentials"))?;
            if value.login != "flyenv"
                || !(32..=128).contains(&value.password.len())
                || !value
                    .password
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                return Err(Error::new("credentials", "Invalid private DbGate login"));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
            }
            return Ok(value);
        }
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)
            .map_err(|_| Error::new("credentials", "Cannot create DbGate credentials"))?;
        let value = Self {
            login: "flyenv".into(),
            password: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes),
        };
        store(
            &file,
            &serde_json::to_vec(&value)
                .map_err(|_| Error::new("credentials", "Cannot save DbGate credentials"))?,
        )?;
        Ok(value)
    }
}

pub(super) struct Live {
    pub parent: u32,
    pub node: NodeBinding,
    pub port: u16,
    pub pid: Option<u32>,
    pub process: OwnedProcess,
    private: tempfile::TempDir,
    credentials: Credentials,
    root: PathBuf,
}
fn log(dir: &Path, name: &str) -> Result<File> {
    let path = dir.join(name);
    if path.try_exists()? || path.is_symlink() {
        checked_private_file(&path, dir)?;
    }
    let mut options = File::options();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    Ok(file)
}
#[cfg(unix)]
pub(super) fn launch(
    owner: &ManagedDirectory,
    node: NodeBinding,
    entry: &Path,
    parent: u32,
) -> Result<Live> {
    let root = &owner.path;
    let workspace = owner.create_subdirectory(Path::new("workspace"))?;
    let logs = owner.create_subdirectory(Path::new("log"))?;
    let private = tempfile::Builder::new()
        .prefix("runtime-")
        .tempdir_in(root)?;
    let credentials = Credentials::load(root)?;
    let port = (3000..3020)
        .find(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, *port)).is_ok())
        .ok_or_else(|| Error::new("inUse", "DbGate ports 3000 to 3019 are occupied"))?;
    let bootstrap = private.path().join("bootstrap.cjs");
    store(&bootstrap, include_bytes!("bootstrap.cjs"))?;
    let mut cmd = Command::new(&node.bin);
    // DbGate 7.3.7 tests both SHELL_* flags by JavaScript truthiness. The original literal
    // "0" enables the options; omitting both variables keeps shell access disabled.
    cmd.env_clear()
        .env("HOME", private.path())
        .env("NODE_ENV", "production")
        .env("WORKSPACE_DIR", &workspace)
        .env("PORT", port.to_string())
        .env("BASIC_AUTH", "1")
        .env("LOGIN", &credentials.login)
        .env("PASSWORD", &credentials.password)
        .env("PATH", node.bin.parent().unwrap_or(Path::new("/bin")))
        .current_dir(private.path())
        .arg("--require")
        .arg(&bootstrap)
        .arg(entry);
    let process = OwnedProcess::start_group(
        cmd,
        log(&logs, "dbgate.start.out.log")?,
        log(&logs, "dbgate.start.error.log")?,
        &private.path().join("child.pid"),
    )?;
    Ok(Live {
        parent,
        node,
        port,
        pid: None,
        process,
        private,
        credentials,
        root: root.clone(),
    })
}
#[cfg(not(unix))]
pub(super) fn launch(_: &ManagedDirectory, _: NodeBinding, _: &Path, _: u32) -> Result<Live> {
    Err(Error::new(
        "platform",
        "DbGate requires Unix process supervision",
    ))
}
impl Live {
    pub fn url(&self) -> String {
        format!(
            "http://{}:{}@127.0.0.1:{}",
            self.credentials.login, self.credentials.password, self.port
        )
    }
    pub fn authenticate(&self) -> Result<()> {
        let pid = self
            .pid
            .ok_or_else(|| Error::new("dbgateHealth", "Waiting for the DbGate process"))?;
        let mut socket = owned_connection(pid, self.port)?;
        let basic = STANDARD.encode(format!(
            "{}:{}",
            self.credentials.login, self.credentials.password
        ));
        write!(
            socket,
            "GET / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Basic {}\r\nConnection: close\r\n\r\n",
            self.port, basic
        )?;
        let mut status = String::new();
        BufReader::new(socket.take(1024)).read_line(&mut status)?;
        if status.split_whitespace().nth(1) != Some("200") {
            return Err(Error::new(
                "dbgateHealth",
                "DbGate HTTP authentication failed",
            ));
        }
        Ok(())
    }
    pub fn ready(&mut self, confirm: impl Fn() -> Result<()>) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            confirm()?;
            (self.node.confirm)()?;
            if self.process.try_wait()?.is_some() {
                return Err(Error::new(
                    "dbgateExited",
                    "DbGate exited before it became ready",
                ));
            }
            #[cfg(unix)]
            {
                self.pid = fs::read_to_string(self.private.path().join("child.pid"))
                    .ok()
                    .and_then(|s| s.trim().parse().ok())
                    .filter(|p| self.process.owns_group_member(*p));
            }
            if self.authenticate().is_ok() {
                store(
                    &self.root.join("dbgate.pid"),
                    self.pid
                        .ok_or_else(|| Error::new("internal", "Missing DBGate PID"))?
                        .to_string()
                        .as_bytes(),
                )?;
                store(
                    &self.root.join("dbgate.port"),
                    self.port.to_string().as_bytes(),
                )?;
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "dbgateTimeout",
                    "Timed out waiting for authenticated DbGate HTTP",
                ));
            }
            thread::sleep(Duration::from_millis(80));
        }
    }
    pub fn stop(&mut self) -> Result<()> {
        self.process.request_stop(|| {
            Err(Error::new(
                "platform",
                "Private DbGate shutdown unavailable",
            ))
        })?;
        let deadline = Instant::now() + Duration::from_secs(6);
        while self.process.try_wait()?.is_none() {
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for DbGate to exit"));
            }
            thread::sleep(Duration::from_millis(30));
        }
        for (name, expected) in [
            ("dbgate.pid", self.pid.map(|p| p.to_string())),
            ("dbgate.port", Some(self.port.to_string())),
        ] {
            let file = self.root.join(name);
            if file.try_exists()? || file.is_symlink() {
                checked_private_file(&file, &self.root)?;
                if Some(fs::read_to_string(&file)?.trim()) != expected.as_deref() {
                    return Err(Error::new("ownership", "DbGate runtime marker changed"));
                }
                fs::remove_file(file)?;
            }
        }
        Ok(())
    }
}
