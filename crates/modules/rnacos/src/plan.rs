use super::*;
use flyenv_core::{files, web_panel::owned_connection};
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
    pub data: PathBuf,
    pub work: tempfile::TempDir,
}
impl Plan {
    pub fn prepare(m: &RnacosModule, bin: &Path) -> Result<Self> {
        let install = m.verified_installation(bin)?;
        let settings = settings::parse(m.startup_text()?)?;
        let data = m.check_directory()?;
        let work = tempfile::Builder::new()
            .prefix("rnacos-")
            .tempdir_in(m.owner.create_subdirectory(Path::new("runtime"))?)?;
        fs::write(work.path().join("rnacos.env"), &settings.text)?;
        Ok(Self {
            bin: bin.into(),
            install,
            settings,
            data,
            work,
        })
    }
    pub fn require_current(&self, m: &RnacosModule) -> Result<()> {
        if m.verified_installation(&self.bin)? != self.install {
            return Err(Error::new("selection", "The R-Nacos installation changed"));
        }
        let config =
            files::checked_private_file(&self.work.path().join("rnacos.env"), self.work.path())?;
        if fs::read_to_string(config)? != self.settings.text {
            return Err(Error::new(
                "ownership",
                "The R-Nacos launch snapshot changed",
            ));
        }
        Ok(())
    }
    pub fn ready(&self, pid: u32) -> Result<()> {
        // Older R-Nacos ignores the host settings and binds wildcard IPv4 sockets.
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
                .ok_or_else(|| Error::new("ready", "Waiting for R-Nacos listeners"))?
                .0;
            if *port == self.settings.http && address != "*" {
                http = address
                    .parse()
                    .map_err(|_| Error::new("ready", "Unknown R-Nacos address"))?;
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
        socket.write_all(b"GET /nacos/v1/console/health/readiness HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
        let mut text = String::new();
        socket.take(8192).read_to_string(&mut text)?;
        if !text
            .split_once("\r\n\r\n")
            .is_some_and(|(h, b)| h.split_whitespace().nth(1) == Some("200") && b.trim() == "OK")
        {
            return Err(Error::new("ready", "Waiting for R-Nacos readiness"));
        }
        Ok(())
    }
}
impl RnacosModule {
    pub(super) fn console_url(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        self.verified_installation(bin)?;
        let legacy = self.owner.path.join("rnacos.conf");
        let preferred = files::checked_private_file(&legacy, &self.owner.path)
            .and_then(|p| files::read_config(&p, &self.owner.path))
            .map(|d| settings::legacy_console(&d.text))
            .unwrap_or(10848);
        let status = self.status()?;
        let port = if status.state == Phase::Running {
            let runtime = lock(&self.runtime)?
                .clone()
                .ok_or_else(|| Error::new("ownership", "Missing R-Nacos owner"))?;
            if runtime.bin != bin {
                return Err(Error::new(
                    "superseded",
                    "Another R-Nacos installation is running",
                ));
            }
            runtime.require_current(self)?;
            let pid = status
                .pid
                .ok_or_else(|| Error::new("ownership", "Missing R-Nacos PID"))?;
            let live = runtime.settings.console;
            owned_connection(pid, live)?;
            if !lock(&self.service)?.owns_group_member(pid) {
                return Err(Error::new("ownership", "R-Nacos stopped"));
            }
            live
        } else if matches!(status.state, Phase::Stopped | Phase::Error)
            && Path::new(&self.get_preferences()?.selected) == bin
        {
            preferred
        } else {
            return Err(Error::new("superseded", "The R-Nacos target changed"));
        };
        Ok(format!("http://127.0.0.1:{port}/rnacos/"))
    }
}
