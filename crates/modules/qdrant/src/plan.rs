use super::*;
use flyenv_core::web_panel::owned_connection;
use flyenv_module_api::service::Phase;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    process::Command,
    time::Duration,
};
pub(super) struct Plan {
    pub bin: PathBuf,
    pub install: discovery::Install,
    pub settings: settings::Settings,
    pub web: PathBuf,
    pub warning: Option<String>,
    pub work: tempfile::TempDir,
}
impl Plan {
    pub fn prepare(m: &QdrantModule, bin: &Path) -> Result<Self> {
        let install = m.verified_installation(bin)?;
        m.check_directory(bin)?;
        document::initialize(bin)?;
        let settings = settings::read(bin)?;
        let work = tempfile::Builder::new()
            .prefix("qdrant-")
            .tempdir_in(m.owner.create_subdirectory(Path::new("runtime"))?)?;
        let web = static_dir(bin)?;
        let warning = m.ensure_web_ui(bin).err().map(|e| e.message);
        // Pass the original sibling location even when assets are absent. Never
        // serve an unverified existing tree (in particular a symlink).
        let web = if warning.is_some() && (web.is_symlink() || web.try_exists().unwrap_or(true)) {
            work.path().join("unavailable")
        } else {
            web
        };
        let plan = Self {
            bin: bin.into(),
            install,
            settings,
            web,
            warning,
            work,
        };
        plan.require_launch(m)?;
        Ok(plan)
    }
    pub fn require_current(&self, m: &QdrantModule) -> Result<()> {
        if m.verified_installation(&self.bin)? != self.install {
            return Err(Error::new("selection", "The Qdrant installation changed"));
        }
        Ok(())
    }
    pub fn require_launch(&self, m: &QdrantModule) -> Result<()> {
        self.require_current(m)?;
        if settings::read(&self.bin)?.revision != self.settings.revision {
            return Err(Error::new(
                "conflict",
                "The Qdrant configuration changed during startup",
            ));
        }
        Ok(())
    }
    pub fn ready(&self, pid: u32) -> Result<()> {
        // The original template listens on wildcard IPv4 sockets.
        // Check every port against the actual foreground child, including gRPC.
        let output = flyenv_platform::command::command_output(
            Command::new("/usr/sbin/lsof").args([
                "-nP",
                "-a",
                "-p",
                &pid.to_string(),
                "-i4TCP",
                "-sTCP:LISTEN",
                "-Fn",
            ]),
            Duration::from_secs(2),
        )?;
        let mut http = Ipv4Addr::LOCALHOST;
        let names = String::from_utf8_lossy(&output.stdout);
        for port in &self.settings.tcp {
            let address = names
                .lines()
                .filter_map(|s| s.strip_prefix('n')?.rsplit_once(':'))
                .find(|(_, p)| p.parse::<u16>().ok() == Some(*port))
                .ok_or_else(|| Error::new("ready", "Waiting for Qdrant listeners"))?
                .0;
            if *port == self.settings.http && address != "*" {
                http = address
                    .parse()
                    .map_err(|_| Error::new("ready", "Unknown Qdrant address"))?;
            }
        }
        let mut socket = if http == Ipv4Addr::LOCALHOST {
            owned_connection(pid, self.settings.http)?
        } else {
            let timeout = Duration::from_millis(650);
            let s = TcpStream::connect_timeout(&(http, self.settings.http).into(), timeout)?;
            s.set_read_timeout(Some(timeout))?;
            s.set_write_timeout(Some(timeout))?;
            s
        };
        socket
            .write_all(b"GET /readyz HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
        let mut text = String::new();
        socket.take(8192).read_to_string(&mut text)?;
        if !text.split_once("\r\n\r\n").is_some_and(|(h, b)| {
            h.split_whitespace().nth(1) == Some("200") && b.trim() == "all shards are ready"
        }) {
            return Err(Error::new("ready", "Waiting for Qdrant readiness"));
        }
        Ok(())
    }
}
impl QdrantModule {
    pub(super) fn dashboard_url(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        self.verified_installation(bin)?;
        let status = self.status()?;
        let port = if status.state == Phase::Running {
            let runtime = lock(&self.runtime)?
                .clone()
                .ok_or_else(|| Error::new("ownership", "Missing Qdrant owner"))?;
            if runtime.bin != bin {
                return Err(Error::new(
                    "superseded",
                    "Another Qdrant installation is running",
                ));
            }
            runtime.require_current(self)?;
            let pid = status
                .pid
                .ok_or_else(|| Error::new("ownership", "Missing Qdrant PID"))?;
            let live = runtime.settings.http;
            owned_connection(pid, live)?;
            if !lock(&self.service)?.owns_group_member(pid) {
                return Err(Error::new("ownership", "Qdrant stopped"));
            }
            live
        } else {
            return Err(Error::new("superseded", "The Qdrant target changed"));
        };
        Ok(format!("http://127.0.0.1:{port}/dashboard"))
    }
}
