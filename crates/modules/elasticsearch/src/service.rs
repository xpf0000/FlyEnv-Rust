use super::*;
use crate::{
    document::{checked_dir, write_new},
    settings::Settings,
};
use flyenv_core::{files, web_panel::owned_connection};
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use serde_json::Value;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    os::unix::{
        fs::symlink,
        fs::{MetadataExt, OpenOptionsExt},
    },
    thread,
    time::{Duration, Instant},
};

pub(super) struct Plan {
    install: discovery::Install,
    work: tempfile::TempDir,
    profile: PathBuf,
    development: Option<Settings>,
}
fn read_json(pid: u32, port: u16, path: &str) -> Result<Value> {
    let mut socket = owned_connection(pid, port)?;
    write!(
        socket,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )?;
    let mut data = String::new();
    socket.take(256 * 1024).read_to_string(&mut data)?;
    let invalid = || {
        Error::new(
            "ready",
            "Elasticsearch has not confirmed its local node identity",
        )
    };
    let (head, body) = data.split_once("\r\n\r\n").ok_or_else(invalid)?;
    if head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        != Some("200")
        || !head
            .lines()
            .filter_map(|l| l.split_once(':'))
            .any(|(k, v)| {
                k.eq_ignore_ascii_case("x-elastic-product") && v.trim() == "Elasticsearch"
            })
    {
        return Err(invalid());
    }
    serde_json::from_str(body).map_err(|_| invalid())
}
fn safe_tree(root: &Path) -> Result<()> {
    let mut todo = vec![root.to_owned()];
    while let Some(dir) = todo.pop() {
        checked_dir(&dir)?;
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() {
                todo.push(entry.path());
            } else if !metadata.is_file() || metadata.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Unexpected link or special file in Elasticsearch data or logs",
                ));
            }
        }
    }
    Ok(())
}
impl Plan {
    fn prepare(module: &ElasticsearchModule, bin: &Path) -> Result<Arc<Self>> {
        let install = module.installation(bin)?;
        let profile = module.profile(&install)?;
        let work = tempfile::Builder::new()
            .prefix("node-")
            .tempdir_in(module.owner.create_subdirectory(Path::new("runtime"))?)?;
        let w = work.path();
        if profile == install.root {
            distribution::validate(&profile)?;
            for name in ["config", "data", "logs"] {
                let dir = profile.join(name);
                if dir.is_symlink() || dir.try_exists()? {
                    safe_tree(&dir)?;
                }
            }
            for name in ["tmp", "user"] {
                fs::create_dir(w.join(name))?;
            }
            return Ok(Arc::new(Self {
                install,
                work,
                profile,
                development: None,
            }));
        }
        for dir in ["data", "logs"] {
            safe_tree(&profile.join(dir))?;
        }
        let read = |name: &str| -> Result<String> {
            let path = profile.join("config").join(name);
            files::checked_private_file(&path, &profile)?;
            Ok(files::read_config(&path, &profile)?.text)
        };
        let settings = Settings::parse(&read("elasticsearch.yml")?)?;
        let options = settings::jvm_options(&read("jvm.options")?)?;
        let logging = settings::logging(&read("log4j2.properties")?)?;
        for name in [
            "bin",
            "config",
            "config/jvm.options.d",
            "plugins",
            "tmp",
            "user",
            "logs",
        ] {
            fs::create_dir(w.join(name))?;
        }
        for name in ["elasticsearch", "elasticsearch-env", "elasticsearch-cli"] {
            let source = install.root.join("bin").join(name);
            if name == "elasticsearch-cli" && !source.try_exists()? {
                continue;
            }
            if source.canonicalize()? != source {
                return Err(Error::new(
                    "ownership",
                    "Elasticsearch launcher script changed",
                ));
            }
            fs::copy(source, w.join("bin").join(name))?;
        }
        let jdk = if cfg!(target_os = "macos") {
            "jdk.app"
        } else {
            "jdk"
        };
        for name in ["lib", "modules", jdk] {
            let source = install.root.join(name);
            checked_dir(&source)?;
            symlink(source, w.join(name))?;
        }
        write_new(
            &w.join("config/elasticsearch.yml"),
            settings
                .effective(&profile.join("data"), &profile.join("logs"))?
                .as_bytes(),
        )?;
        let tmp = w.join("tmp");
        let user = w.join("user");
        let options = format!(
            "{options}-Djava.io.tmpdir={}\n-Duser.home={}\n-Djdk.net.hosts.file={}/hosts\n-Dhttp.proxyHost=127.0.0.1\n-Dhttp.proxyPort=9\n-Dhttps.proxyHost=127.0.0.1\n-Dhttps.proxyPort=9\n",
            tmp.display(),
            user.display(),
            tmp.display()
        );
        write_new(&tmp.join("hosts"), b"127.0.0.1 localhost\n::1 localhost\n")?;
        write_new(&w.join("config/jvm.options"), options.as_bytes())?;
        write_new(&w.join("config/log4j2.properties"), logging.as_bytes())?;
        install.verify()?;
        Ok(Arc::new(Self {
            install,
            work,
            profile,
            development: Some(settings),
        }))
    }
    fn ports(&self) -> impl Iterator<Item = u16> + '_ {
        self.development.iter().flat_map(|s| [s.http, s.transport])
    }
    fn ready(&self, pid: u32) -> Result<bool> {
        let Some(settings) = &self.development else {
            // A distribution keeps its native authentication. Unix FlyEnv
            // checks the foreground launcher's survival, not an anonymous API.
            return Ok(true);
        };
        let version = read_json(pid, settings.http, "/")?;
        if version["version"]["number"] != self.install.version {
            return Ok(false);
        }
        let node = read_json(
            pid,
            settings.http,
            "/_nodes/_local/process?filter_path=nodes.*.process.id",
        )?;
        let is_owner = node["nodes"].as_object().is_some_and(|map| {
            map.len() == 1
                && map
                    .values()
                    .any(|n| n["process"]["id"].as_u64() == Some(u64::from(pid)))
        });
        if !is_owner {
            return Ok(false);
        }
        drop(owned_connection(pid, settings.transport)?);
        let health = read_json(pid, settings.http, "/_cluster/health?filter_path=status")?;
        Ok(matches!(
            health["status"].as_str(),
            Some("green" | "yellow")
        ))
    }
}

impl ElasticsearchModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            if !owner.begin_graceful_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "Elasticsearch requires Unix process-group ownership",
                    ))
                })?;
            }
        }
        // Keep the existing JVM drain budget. In 8.19 a closing node can
        // wait 30s for its deprecation index batch after it logs "stopped".
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(lock(&self.service)?
                    .stop_timeout("Waiting for Elasticsearch processes to exit"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.installation(&plan.install.bin)?.verify()?;
        plan.install.verify()?;
        if self.profile(&plan.install)? != plan.profile {
            return Err(Error::new(
                "ownership",
                "Elasticsearch profile identity changed",
            ));
        }
        let w = plan.work.path();
        let receipt = w.join("launcher.pid");
        let server = w.join("server.pid");
        for path in [&receipt, &server] {
            if path.try_exists()? {
                files::checked_private_file(path, w)?;
                fs::remove_file(path)?;
            }
        }
        let direct = plan.development.is_none();
        let cmd = if direct {
            distribution::validate(&plan.profile)?;
            let mut command = plan.install.command(
                &w.join("user"),
                &plan.profile.join("config"),
                &w.join("tmp"),
            );
            command
                .current_dir(plan.profile.join("bin"))
                .env("ES_HOME", &plan.profile)
                .arg("-p")
                .arg(distribution::pid_path(&self.owner.path)?);
            command
        } else {
            let mut cmd = std::process::Command::new(w.join("bin/elasticsearch"));
            cmd.current_dir(w)
                .env_clear()
                .env("HOME", w.join("user"))
                .env("PATH", "/usr/bin:/bin")
                .env("TMPDIR", w.join("tmp"))
                .env("ES_TMPDIR", w.join("tmp"))
                .env("ES_PATH_CONF", w.join("config"))
                .env("LANG", "en_US.UTF-8")
                .arg("-p")
                .arg(&server);
            cmd
        };
        let log = fs::File::options()
            .create(true)
            .write(true)
            .truncate(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .mode(0o600)
            .open(w.join("launcher.log"))?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(*action)?;
            check_active()?;
            let child = OwnedProcess::start_group(cmd, log.try_clone()?, log, &receipt)?;
            owner.starting(&plan.install.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owner.observe("Elasticsearch")?.generation;
            }
            owner.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let started = Instant::now();
        let identity = if direct { &receipt } else { &server };
        let until = started + Duration::from_secs(90);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    state.error.unwrap_or_else(|| {
                        "Elasticsearch exited before its local node became ready".into()
                    }),
                ));
            }
            if (!direct || started.elapsed() >= Duration::from_secs(5))
                && let Ok(text) = fs::read_to_string(identity)
                && let Ok(pid) = text.trim().parse::<u32>()
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).unwrap_or(false)
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Elasticsearch")?.state == Phase::Starting
                    && owner.owns_group_member(pid)
                {
                    owner.ready(pid);
                    return Ok(owner.observe("Elasticsearch")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Elasticsearch did not confirm its HTTP and transport listeners and usable cluster",
                ));
            }
            thread::sleep(Duration::from_millis(150));
        }
    }
}
impl CheckProvider for ElasticsearchModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _files = lock(&self.files)?;
        let plan = Plan::prepare(self, bin).map_err(|e| {
            Error::new(
                e.code,
                format!("Elasticsearch profile preflight: {}", e.message),
            )
        })?;
        Ok(match &plan.development {
            Some(settings) => format!(
                "Elasticsearch {} · HTTP {} · transport {}",
                plan.install.version, settings.http, settings.transport
            ),
            None => format!(
                "Elasticsearch {} · {}",
                plan.install.version,
                plan.profile.join("config").display()
            ),
        })
    }
}
impl ServiceProvider for ElasticsearchModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Elasticsearch")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let _files = lock(&self.files)?;
        let bin =
            bin.ok_or_else(|| Error::new("selection", "Select an Elasticsearch installation"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different Elasticsearch installation is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Elasticsearch selection changed"));
        }
        self.installation(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let plan = Plan::prepare(self, bin).map_err(|e| {
            Error::new(
                e.code,
                format!("Elasticsearch profile preflight: {}", e.message),
            )
        })?;
        let previous = lock(&self.runtime)?.clone();
        let mut reservations = Vec::new();
        for port in plan.ports() {
            if !previous
                .as_ref()
                .is_some_and(|p| p.ports().any(|p| p == port))
            {
                reservations.push(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(
                    |_| {
                        Error::new(
                            "listen",
                            format!("Elasticsearch port {port} is unavailable"),
                        )
                    },
                )?);
            }
        }
        if active {
            self.stop(action).map_err(|e| {
                Error::new(
                    e.code,
                    format!("Stopping the prior Elasticsearch JVM: {}", e.message),
                )
            })?;
        }
        drop(reservations);
        let mut intent = action;
        let failure = match self.start(plan, &mut intent) {
            Ok(s) => return Ok(s),
            Err(e) => e,
        };
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        if matches!(failure.code, "closing" | "superseded") {
            return Err(failure);
        }
        if let Some(prior) = previous {
            match self.start(prior, &mut intent) {
                Ok(_) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored the previous Elasticsearch node.",
                            failure.message
                        ),
                    ));
                }
                Err(e) => {
                    if lock(&self.service)?.has_child() {
                        self.stop(ServiceAction::Stop)?;
                    }
                    if matches!(e.code, "closing" | "superseded") {
                        return Err(e);
                    }
                    let msg = format!(
                        "{}. Restoring Elasticsearch also failed: {}",
                        failure.message, e.message
                    );
                    lock(&self.service)?.failed(msg.clone());
                    return Err(Error::new("recovery", msg));
                }
            }
        }
        lock(&self.service)?.failed(failure.message.clone());
        Err(failure)
    }
}
