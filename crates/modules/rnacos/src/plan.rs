use super::*;
use flyenv_core::{service_files as files, web_panel::owned_connection};
use flyenv_module_api::service::Phase;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    time::Duration,
};
pub(super) struct Plan {
    pub bin: PathBuf,
    pub install: discovery::Install,
    pub settings: settings::Settings,
    pub data: PathBuf,
    pub original: Option<storage::Original>,
    pub work: tempfile::TempDir,
    pub pid_file: Mutex<Option<fs::File>>,
}
impl Plan {
    pub fn prepare(m: &RnacosModule, bin: &Path) -> Result<Self> {
        let install = m.verified_installation(bin)?;
        let settings = settings::parse(m.startup_text()?)?;
        let (data, original) = m.planned_data(bin, &install.version)?;
        let work = tempfile::Builder::new()
            .prefix("rnacos-")
            .tempdir_in(m.owner.create_subdirectory(Path::new("runtime"))?)?;
        fs::write(work.path().join("rnacos.env"), &settings.text)?;
        Ok(Self {
            bin: bin.into(),
            install,
            settings,
            data,
            original,
            work,
            pid_file: Mutex::default(),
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
        #[cfg(unix)]
        let http = {
            use std::process::Command;
            let lsof = ["/usr/sbin/lsof", "/usr/bin/lsof", "/sbin/lsof"]
                .into_iter()
                .find(|path| Path::new(path).is_file())
                .ok_or_else(|| {
                    Error::new("ready", "Cannot verify the R-Nacos listeners without lsof")
                })?;
            let output = flyenv_platform::command::command_output(
                Command::new(lsof).args([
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
            http
        };
        #[cfg(windows)]
        let http = {
            let mut http = Ipv4Addr::LOCALHOST;
            let listeners = flyenv_platform::process::windows_listeners(pid)?;
            for port in &self.settings.tcp {
                let &(address, _) = listeners
                    .iter()
                    .find(|(_, p)| p == port)
                    .ok_or_else(|| Error::new("ready", "Waiting for R-Nacos listeners"))?;
                if *port == self.settings.http && !address.is_unspecified() {
                    http = address;
                }
            }
            http
        };
        let mut socket = if http == Ipv4Addr::LOCALHOST {
            owned_connection(pid, self.settings.http)?
        } else {
            let timeout = Duration::from_millis(650);
            let s = TcpStream::connect_timeout(&(http, self.settings.http).into(), timeout)?;
            s.set_read_timeout(Some(timeout))?;
            s.set_write_timeout(Some(timeout))?;
            s
        };
        let (path, expected) = health_probe(&self.install.version);
        write!(
            socket,
            "GET {path} HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )?;
        let mut text = String::new();
        socket.take(8192).read_to_string(&mut text)?;
        if !healthy(&text, expected) {
            return Err(Error::new("ready", "Waiting for R-Nacos readiness"));
        }
        Ok(())
    }
}
// 0.7.10 has the same HealthManager, but no console readiness route.
fn health_probe(version: &str) -> (&'static str, &'static str) {
    match version {
        "0.7.10" => ("/health", "success"),
        _ => ("/nacos/v1/console/health/readiness", "OK"),
    }
}

fn healthy(reply: &str, expected: &str) -> bool {
    reply
        .split_once("\r\n\r\n")
        .is_some_and(|(h, b)| h.split_whitespace().nth(1) == Some("200") && b.trim() == expected)
}

impl RnacosModule {
    pub(super) fn console_url(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        self.verified_installation(bin)?;
        let root = self.file_root()?;
        let legacy = root.join("rnacos.conf");
        let preferred = files::checked_private_file(&legacy, &root)
            .and_then(|p| files::read_config(&p, &root))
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
            // The renderer reads the first assignment in rnacos.conf, independently
            // of the last assignment in the launch env. Keep the existing fallback
            // to the owned console if that address is not a web listener of this PID.
            let live = if preferred == runtime.settings.http {
                preferred
            } else {
                runtime.settings.console
            };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_requires_the_selected_routes_success_response() {
        for (version, path, expected, wrong) in [
            ("0.7.10", "/health", "success", "OK"),
            (
                "0.8.6",
                "/nacos/v1/console/health/readiness",
                "OK",
                "success",
            ),
        ] {
            assert_eq!(health_probe(version), (path, expected));
            for (status, body, ok) in [
                (200, expected, true),
                (404, expected, false),
                (503, expected, false),
                (200, wrong, false),
                (200, "", false),
            ] {
                let response = format!("HTTP/1.0 {status} test\r\n\r\n{body}\n");
                assert_eq!(healthy(&response, expected), ok);
            }
        }
    }
}
