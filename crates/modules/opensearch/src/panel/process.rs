use super::*;
use coordination::{directory, replace};
use flyenv_core::{files, web_panel};
use flyenv_platform::process::{OwnedProcess, process_arguments};
use std::{
    net::{Ipv4Addr, SocketAddr, TcpListener},
    os::unix::fs::{FileExt, OpenOptionsExt},
    process::Command,
};

const CONFIG: &str = "opensearch_dashboards.yml";
const ENTRY: &str = "launch.cjs";
const PID: &str = "dashboards.pid";
const META: &str = "instance.json";

pub(super) struct Running {
    child: OwnedProcess,
    backend: Backend,
    backend_port: u16,
    dir: PathBuf,
    receipt: tempfile::TempDir,
    node: PathBuf,
    port: u16,
    pid: Option<u32>,
    logs: [(File, u64); 2],
}

fn reserve(task: &Task<'_>) -> Result<TcpListener> {
    for port in 5601..5681 {
        task.active()?;
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        match web_panel::reserve_listener(addr, addr, []) {
            Ok(Some(listener)) => return Ok(listener),
            Ok(None) => continue,
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(Error::new(
        "dashboardsPortUnavailable",
        "All Dashboards loopback ports from 5601 to 5680 are in use",
    ))
}

fn log(dir: &Path, name: &str) -> Result<(File, u64)> {
    let file = dir.join(name);
    if !file.try_exists()? {
        File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&file)?;
    }
    let handle = files::append_log_handle(&file, dir)?;
    let offset = handle.metadata()?.len();
    Ok((handle, offset))
}

fn metadata(dir: &Path, backend: &Backend, node: &Path, port: u16, pid: Option<u32>) -> Result<()> {
    let item = serde_json::json!({
        "typeFlag":"opensearch","pid":pid.map(|p|p.to_string()).unwrap_or_default(),
        "bin":backend.bin,"version":backend.version,"path":backend.install()?,
        "dashboard":{"version":backend.version,"backendBin":backend.bin,
        "backendPath":backend.install()?,"backendPid":backend.pid.to_string(),"entry":dir.join(ENTRY),"nodeBin":node,
        "configPath":dir.join(CONFIG),"logPath":dir.join("logs"),"pidPath":dir.join(PID),"dataPath":dir.join("data"),"port":port}
    });
    replace(dir, META, item.to_string().as_bytes())
}

fn retire_receipts(dir: &Path, pid: Option<u32>) -> Result<()> {
    let file = dir.join(PID);
    if file.try_exists()? || file.is_symlink() {
        files::checked_private_file(&file, dir)?;
        if let Some(pid) = pid
            && files::import_config(&file)?.trim() != pid.to_string()
        {
            return Err(invalid());
        }
        fs::remove_file(file)?;
    }
    let path = dir.join(META);
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(&path, dir)?;
        fs::remove_file(path)?;
    }
    Ok(())
}

pub(super) fn launch(
    task: &Task<'_>,
    backend: &Backend,
    dir: &Path,
    backend_port: u16,
    package: &brew::Package,
) -> Result<Running> {
    let reserve = reserve(task)?;
    let port = reserve.local_addr()?.port();
    let cfg = dir.join(CONFIG);
    let old = if cfg.try_exists()? || cfg.is_symlink() {
        files::checked_private_file(&cfg, dir)?;
        Some(files::read_config(&cfg, dir)?)
    } else {
        None
    };
    directory(dir, "data")?;
    directory(dir, "logs")?;
    let text = config::build(
        old.as_ref().map_or("", |doc| doc.text.as_str()),
        dir,
        port,
        backend_port,
    )?;
    if let Some(doc) = old {
        files::save_private_config(&cfg, dir, &text, &doc.revision)?;
    } else {
        replace(dir, CONFIG, text.as_bytes())?;
    }
    let cli = serde_json::to_string(&package.cli).map_err(|_| invalid())?;
    let js = format!("process.argv.splice(1, 1, {cli}); require({cli});\n");
    replace(dir, ENTRY, js.as_bytes())?;
    let logs = [log(dir, "start.out.log")?, log(dir, "start.error.log")?];
    let receipt = tempfile::Builder::new()
        .prefix(".launch-")
        .tempdir_in(dir)?;
    let mut cmd = Command::new(&package.node);
    cmd.args([
        "--no-warnings",
        "--max-http-header-size=65536",
        "--unhandled-rejections=warn",
    ])
    .arg(dir.join(ENTRY))
    .arg("-c")
    .arg(&cfg)
    .arg("-p")
    .arg(port.to_string())
    .current_dir(&package.root)
    .env_clear()
    .env("NODE_ENV", "production")
    .env("OSD_PATH_CONF", dir)
    .env("OSD_HOME", &package.root)
    .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
    .env("HOME", dir)
    .env("TMPDIR", receipt.path());
    package.verify()?;
    task.active()?;
    let out = logs[0].0.try_clone()?;
    let err = logs[1].0.try_clone()?;
    // Prior receipts carry no signal authority. The exclusive managed root
    // and supervisor pipe ensure a previous host cannot hand us a live PID.
    retire_receipts(dir, None)?;
    metadata(dir, backend, &package.node, port, None)?;
    drop(reserve);
    let child = match OwnedProcess::start_group(cmd, out, err, &receipt.path().join("pid")) {
        Ok(child) => child,
        Err(e) => {
            retire_receipts(dir, None)?;
            return Err(e.into());
        }
    };
    Ok(Running {
        child,
        backend: backend.clone(),
        backend_port,
        dir: dir.to_owned(),
        receipt,
        node: package.node.clone(),
        port,
        pid: None,
        logs,
    })
}

impl Running {
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    fn listener(&self) -> Result<()> {
        let pid = self.pid.ok_or_else(invalid)?;
        if !self.child.owns_group_member(pid) {
            return Err(invalid());
        }
        let (exe, args) = process_arguments(pid)?;
        if exe != self.node.as_os_str()
            || !args.iter().any(|a| a == self.dir.join(ENTRY).as_os_str())
            || !args
                .windows(2)
                .any(|a| a[0] == "-c" && a[1] == self.dir.join(CONFIG).as_os_str())
        {
            return Err(invalid());
        }
        web_panel::require_ipv4_listener(pid, self.port)
    }
    pub fn reusable(&mut self, backend: &Backend, dir: &Path, backend_port: u16) -> Result<bool> {
        if &self.backend != backend
            || self.dir != dir
            || self.backend_port != backend_port
            || self.pid.is_none()
            || self.child.try_wait()?.is_some()
        {
            return Ok(false);
        }
        for name in [PID, META, CONFIG, ENTRY] {
            files::checked_private_file(&dir.join(name), dir)?;
        }
        let config: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(&files::import_config(&dir.join(CONFIG))?)
                .map_err(|_| invalid())?;
        if config["server.port"].as_u64() != Some(self.port.into())
            || files::import_config(&dir.join(PID))?
                .trim()
                .parse::<u32>()
                .ok()
                != self.pid
        {
            return Err(invalid());
        }
        let response = http::client()?
            .get(format!("{}/api/status", self.url()))
            .timeout(Duration::from_millis(1200))
            .send();
        Ok(
            response.is_ok_and(|r| http::validate(r, &backend.version).is_ok())
                && self.listener().is_ok(),
        )
    }

    fn detail(&self) -> String {
        let mut text = String::new();
        for (file, offset) in &self.logs {
            let Ok(meta) = file.metadata() else { continue };
            let mut bytes = [0u8; 4000];
            let Ok(n) = file.read_at(&mut bytes, meta.len().saturating_sub(4000).max(*offset))
            else {
                continue;
            };
            for line in String::from_utf8_lossy(&bytes[..n]).lines() {
                let lower = line.to_ascii_lowercase();
                if ![
                    "key",
                    "token",
                    "password",
                    "secret",
                    "authorization",
                    "credential",
                    "cookie",
                ]
                .iter()
                .any(|word| lower.contains(word))
                {
                    text.push_str(line);
                    text.push('\n');
                }
            }
        }
        text.chars()
            .rev()
            .take(6000)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }
    fn alive(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            return Err(Error::new(
                "dashboardsStart",
                format!("Dashboards exited ({status})\n{}", self.detail()),
            ));
        }
        Ok(())
    }
    pub fn ready(&mut self, task: &Task<'_>) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            self.alive()?;
            task.active()?;
            if let Ok(raw) = fs::read_to_string(self.receipt.path().join("pid"))
                && let Ok(id) = raw.trim().parse::<u32>()
                && id > 1
                && self.child.owns_group_member(id)
            {
                self.pid = Some(id);
                replace(&self.dir, PID, id.to_string().as_bytes())?;
                metadata(&self.dir, &self.backend, &self.node, self.port, self.pid)?;
                break;
            }
            if Instant::now() >= deadline {
                return Err(invalid());
            }
            task.wait(Duration::from_millis(35))?;
        }
        let http = http::client()?;
        for _ in 0..60 {
            task.active()?;
            self.alive()?;
            if let Ok(response) = http
                .get(format!("{}/api/status", self.url()))
                .timeout(Duration::from_secs(2))
                .send()
                && matches!(response.status().as_u16(), 200 | 401 | 403)
            {
                http::validate(response, &self.backend.version)?;
                self.listener()?;
                return task.active();
            }
            task.wait(Duration::from_millis(500))?;
        }
        Err(Error::new(
            "dashboardsStartTimeout",
            format!("Dashboards startup timed out\n{}", self.detail()),
        ))
    }
    fn stop(&mut self) -> Result<()> {
        if self.child.try_wait()?.is_none() {
            if let Some(pid) = self.pid.filter(|id| self.child.owns_group_member(*id)) {
                self.child.terminate_member(pid)?;
            } else {
                self.child.request_stop(|| Err(invalid()))?;
            }
            let until = Instant::now() + Duration::from_secs(10);
            while self.child.try_wait()?.is_none() {
                if Instant::now() >= until {
                    return Err(Error::new(
                        "dashboardsStopPartial",
                        "Waiting for Dashboards to exit",
                    ));
                }
                thread::sleep(Duration::from_millis(35));
            }
        }
        retire_receipts(&self.dir, self.pid)
    }
}
pub(super) fn retire(state: &mut Option<Running>) -> Result<()> {
    if let Some(child) = state.as_mut() {
        child.stop()?;
    }
    *state = None;
    Ok(())
}
