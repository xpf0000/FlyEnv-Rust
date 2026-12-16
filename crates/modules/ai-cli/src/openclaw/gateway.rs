use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    running: bool,
}

#[derive(Serialize, Default)]
pub(super) struct Gateway {
    pub(super) installed: bool,
    pub(super) running: bool,
    pub(super) stopped: bool,
    pub(super) dashboard: String,
    status: String,
}

pub(super) fn parse(text: &str) -> Result<Gateway> {
    if text.trim().is_empty() {
        return Err(failed());
    }
    let running = text.contains("RPC probe: ok") || text.contains("Connectivity probe: ok");
    let stopped = text.contains("RPC probe: failed") || text.contains("Connectivity probe: failed");
    let installed = running
        || !(text.contains("Service: Scheduled Task (missing)")
            || text.contains("Service: systemd (disabled)"));
    let dashboard = text
        .lines()
        .find_map(|line| line.split_once("Dashboard:"))
        .map(|(_, value)| value.trim())
        .filter(|v| {
            !v.chars().any(char::is_whitespace)
                && url::Url::parse(v).is_ok_and(|u| {
                    matches!(u.scheme(), "http" | "https")
                        && u.has_host()
                        && u.username().is_empty()
                        && u.password().is_none()
                })
        })
        .unwrap_or_default()
        .to_owned();
    Ok(Gateway {
        installed,
        running,
        stopped,
        dashboard,
        status: text.into(),
    })
}
impl OpenClaw {
    pub(super) fn status(&self, force: bool) -> Result<Gateway> {
        let paths = self.profile(force)?;
        let bin = tasks::binary(&paths)?;
        if !bin.is_absolute() || !bin.try_exists()? {
            return Ok(Gateway::default());
        }
        self.query_gateway()
    }
    fn query_gateway(&self) -> Result<Gateway> {
        parse(&self.run(&["gateway", "status"])?)
    }
    fn bootstrap(&self, paths: &Paths) -> Result<()> {
        // SAFETY: getuid has no arguments and always succeeds.
        let uid = unsafe { libc::getuid() };
        let plist = paths
            .home
            .join("Library/LaunchAgents/ai.openclaw.gateway.plist");
        let exe = if paths.fixture {
            discovery::named_command("launchctl", paths)?
        } else {
            PathBuf::from("/bin/launchctl")
        };
        let mut command = Command::new(exe);
        command
            .current_dir(&paths.home)
            .arg("bootstrap")
            .arg(format!("gui/{uid}"))
            .arg(plist);
        let timeout = Duration::from_secs(25);
        let out = if paths.fixture {
            command.env_clear().envs(terminal::environment(paths)?);
            isolated_output(&mut command, timeout, check_active)
        } else {
            catalog_output(&mut command, timeout)
        }?;
        if out.status.success() {
            Ok(())
        } else {
            Err(failed())
        }
    }
    pub(super) fn gateway(&self, req: Change) -> Result<Gateway> {
        let _guard = self
            .gateway
            .try_lock()
            .map_err(|_| Error::new("busy", "Gateway operation pending"))?;
        if !req.running {
            self.run(&["gateway", "stop"])?;
            let state = self.query_gateway()?;
            if state.running || !state.stopped && state.installed {
                return Err(Error::new("stopping", "Gateway stop not confirmed"));
            }
            return Ok(state);
        }
        let paths = self.profile(false)?;
        if !discovery::executable(&tasks::binary(&paths)?) {
            return Err(invalid());
        }
        // The CLI and launchctl can both report an already loaded service. Probe the running instance.
        let _ = self.run(&["gateway", "start"]);
        check_active()?;
        let _ = self.bootstrap(&paths);
        for attempt in 0..2 {
            for _ in 0..30 {
                check_active()?;
                std::thread::sleep(Duration::from_millis(100));
            }
            match self.query_gateway() {
                Ok(state) if state.running => return Ok(state),
                Err(error) if attempt == 1 => return Err(error),
                _ => {}
            }
        }
        Err(Error::new("start", "OpenClaw gateway did not start"))
    }
}
