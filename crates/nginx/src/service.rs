use super::*;
use std::{
    io::{Read, Seek, SeekFrom},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Service {
    child: Option<Child>,
    bin: Option<PathBuf>,
    pid: Option<u32>,
    phase: Option<&'static str>,
    error: Option<String>,
}

#[cfg(unix)]
// All variable arguments arrive as separate argv entries. A pipe held by the
// host closes on normal exit, SIGKILL or crash. The watcher then asks the
// supervised nginx master to quit. Only its own child PID is ever signalled.
const SUPERVISE: &str = r#"
"$@" </dev/null &
master=$!
exec 3<&0
( IFS= read -r signal <&3; kill -QUIT "$master" 2>/dev/null ) &
watcher=$!
wait "$master"
code=$?
kill "$watcher" 2>/dev/null
wait "$watcher" 2>/dev/null
exit "$code"
"#;

fn service_error(message: impl Into<String>) -> Error {
    let text = message.into();
    let code = if text.contains("Address already in use") || text.contains("10048") {
        "portInUse"
    } else if text.contains("Permission denied") || text.contains("Access is denied") {
        "permission"
    } else {
        "nginx"
    };
    Error::new(code, text)
}
fn tail(path: &Path, from: u64) -> Result<String> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    f.seek(SeekFrom::Start(
        from.min(len).max(len.saturating_sub(32768)),
    ))?;
    let mut bytes = Vec::new();
    f.take(32768).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
}

impl Backend {
    fn arguments(&self) -> Vec<std::ffi::OsString> {
        // Relative PID and log paths resolve under -p, including prefixes
        // containing spaces or non-ASCII characters. Always own the master.
        vec![
            "-p".into(),
            self.prefix().into(),
            "-e".into(),
            self.prefix().join("logs/error.log").into(),
            "-c".into(),
            self.config().into(),
            "-g".into(),
            "pid logs/nginx.pid; error_log logs/error.log; daemon off;".into(),
        ]
    }
    fn validate(&self, bin: &Path) -> Result<Value> {
        self.checked_file(&self.config())?;
        for name in ["nginx.pid", "access.log", "error.log"] {
            let log = self.prefix().join("logs").join(name);
            if log.try_exists()? || log.is_symlink() {
                self.checked_log(&log)?;
            }
        }
        let out = Command::new(bin)
            .args(self.arguments())
            .arg("-t")
            .output()?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        );
        if out.status.success() {
            Ok(json!({"output":text.trim()}))
        } else {
            Err(service_error(text))
        }
    }
    pub(crate) fn status(&self) -> Result<Value> {
        let mut s = lock(&self.service)?;
        if let Some(child) = &mut s.child
            && let Some(exit) = child.try_wait()?
        {
            s.child = None;
            s.pid = None;
            if s.phase == Some("stopping") {
                s.phase = None;
            } else {
                s.phase = Some("error");
                s.error = Some(format!("Nginx exited ({exit})"));
            }
        }
        Ok(json!({"state":s.phase.unwrap_or("stopped"),"pid":s.pid,"bin":s.bin,"error":s.error}))
    }
    pub(crate) fn control(&self, method: &str, args: &Value) -> Result<Value> {
        let _operation = self
            .operations
            .try_lock()
            .map_err(|_| Error::new("busy", "Service operation already in progress"))?;
        self.status()?;
        if method == "stop" {
            return self.stop();
        }
        let bin = self.selected(args)?;
        if method == "check" {
            return self.validate(&bin);
        }
        // Check before stopping a running service on restart.
        self.validate(&bin).inspect_err(|e| {
            if let Ok(mut s) = self.service.lock()
                && s.child.is_none()
            {
                s.phase = Some("error");
                s.error = Some(e.message.clone());
            }
        })?;
        if method == "restart" {
            self.stop()?;
        }
        if lock(&self.service)?.child.is_some() {
            return Err(Error::new("running", "Stop the active version first"));
        }
        {
            let mut s = lock(&self.service)?;
            s.phase = Some("starting");
            s.bin = Some(bin.clone());
            s.error = None;
        }
        if let Err(error) = self.spawn(&bin) {
            self.stop()?;
            let mut s = lock(&self.service)?;
            s.phase = Some("error");
            s.error = Some(error.message.clone());
            return Err(error);
        }
        self.status()
    }
    fn spawn(&self, bin: &Path) -> Result<()> {
        let pidfile = self.prefix().join("logs/nginx.pid");
        // A live, untracked master can be left briefly after a host crash.
        if pidfile.try_exists()? {
            let pid_text = fs::read_to_string(&pidfile)?;
            #[cfg(unix)]
            if let Ok(pid) = pid_text.trim().parse::<u32>()
                && pid > 1
                && Command::new("/bin/kill")
                    .args(["-0", &pid.to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()?
                    .success()
            {
                return Err(Error::new(
                    "inUse",
                    "Existing prefix PID is live; retry after its owning session exits",
                ));
            }
            #[cfg(not(unix))]
            if !pid_text.trim().is_empty() {
                return Err(Error::new(
                    "inUse",
                    "Inspect the existing prefix PID before starting",
                ));
            }
            fs::remove_file(&pidfile)?;
        }
        let error_log = self.prefix().join("logs/error.log");
        let mut opts = File::options();
        opts.create(true).append(true);
        let err = opts.open(&error_log)?;
        let offset = err.metadata()?.len();
        #[cfg(unix)]
        let mut cmd = {
            let mut c = Command::new("/bin/sh");
            c.args(["-c", SUPERVISE, "flyenv-nginx"]).arg(bin);
            c
        };
        #[cfg(not(unix))]
        let mut cmd = Command::new(bin);
        let child = cmd
            .args(self.arguments())
            .current_dir(self.prefix())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(err)
            .spawn()?;
        lock(&self.service)?.child = Some(child);
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state["state"] == "error" {
                let text = tail(&error_log, offset)?;
                return Err(service_error(if text.is_empty() {
                    state["error"].to_string()
                } else {
                    text
                }));
            }
            if let Ok(raw) = fs::read_to_string(&pidfile)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
            {
                let mut s = lock(&self.service)?;
                s.pid = Some(pid);
                s.phase = Some("running");
                return Ok(());
            }
            if Instant::now() >= until {
                return Err(service_error(format!(
                    "Timed out awaiting nginx PID. {}",
                    tail(&error_log, offset)?
                )));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn stop(&self) -> Result<Value> {
        {
            let mut s = lock(&self.service)?;
            s.phase = Some("stopping");
            s.error = None;
            let Some(child) = &mut s.child else {
                s.phase = None;
                drop(s);
                return self.status();
            };
            #[cfg(unix)]
            drop(child.stdin.take());
            #[cfg(not(unix))]
            {
                let _handle_id = child.id();
                let bin = s
                    .bin
                    .as_ref()
                    .ok_or_else(|| Error::new("internal", "Missing active binary"))?;
                let out = Command::new(bin)
                    .args(self.arguments())
                    .args(["-s", "quit"])
                    .output()?;
                if !out.status.success() {
                    return Err(service_error(
                        String::from_utf8_lossy(&out.stderr).to_string(),
                    ));
                }
            }
        }
        let limit = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state["state"] != "stopping" {
                return Ok(state);
            }
            if Instant::now() >= limit {
                return Err(Error::new(
                    "stopping",
                    "Waiting for active Nginx connections to finish",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}

impl Drop for Backend {
    fn drop(&mut self) {
        if let Err(e) = self.transfer.cancel() {
            eprintln!("Nginx download shutdown: {e}");
        }
        if let Err(e) = self.stop() {
            eprintln!("Nginx shutdown: {e}");
        }
    }
}
