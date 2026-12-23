use super::*;
use flyenv_core::files::append_log_handle;
use flyenv_module_api::service::Phase;
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::ErrorKind,
    os::unix::fs::{FileExt, OpenOptionsExt},
    process::Command,
    thread,
    time::{Duration, Instant},
};

struct Output {
    file: File,
}
impl Output {
    fn open(module: &KafkaModule, path: &Path) -> Result<Self> {
        module.check_root()?;
        match File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
        {
            Ok(_) => (),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        let file = append_log_handle(path, &module.owner.path)?;
        Ok(Self { file })
    }
    fn appended(&self, limit: usize) -> String {
        let mut buf = vec![0; limit];
        let n = self.file.read_at(&mut buf, 0).unwrap_or_default();
        String::from_utf8_lossy(&buf[..n]).trim().into()
    }
}

impl KafkaModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            if !owner.retry_graceful_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new("platform", "Kafka requires process supervision"))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for Kafka to exit"));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }

    fn launch(
        &self,
        bin: &Path,
        mut action: ServiceAction,
        java: &Path,

        out: Output,
        err: Output,
    ) -> Result<ServiceStatus> {
        self.verified_version(bin)?;
        let i = self.instance(bin, false)?;
        self.check_distribution(bin)?;
        self.format_storage(bin, java, &i)?;
        // Only the two startup outputs are reset. Broker logs rotate separately.
        for (log, path) in [(&out, &i.out), (&err, &i.err)] {
            let file = flyenv_core::files::checked_private_file(path, &self.owner.path)?;
            if identity(&file.metadata()?) != identity(&log.file.metadata()?) {
                return Err(Error::new("ownership", "Kafka startup output changed"));
            }
            log.file.set_len(0)?;
        }
        let config = flyenv_core::files::checked_private_file(&i.config, &self.owner.path)?;
        let tmp = tempfile::Builder::new()
            .prefix(".start-")
            .tempdir_in(&self.owner.path)?;
        let receipt = tmp.path().join("pid");
        let mut command = java_command(bin, bin, java)?;
        // kafka-run-class.sh expands its GC and Log4j options unquoted.
        // Keep a private no-space alias alive for log rotation until JVM exit.
        let mut logs = i.root.join("logs");
        let alias = if logs
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .any(|b| b" \t\n:*?[".contains(b))
        {
            let dir = tempfile::Builder::new()
                .prefix("flyenv-kafka-")
                .tempdir_in("/private/tmp")?;
            let link = dir.path().join("logs");
            std::os::unix::fs::symlink(&logs, &link)?;
            logs = link;
            Some(dir)
        } else {
            None
        };
        command
            .arg(config)
            .env("LOG_DIR", logs)
            .env("KAFKA_HEAP_OPTS", "-Xmx1G -Xms1G");
        self.check_distribution(bin)?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            let child = OwnedProcess::start_group(
                command,
                out.file.try_clone()?,
                err.file.try_clone()?,
                &receipt,
            )?;
            owner.starting(bin);
            owner.attach(child);
            *lock(&self.log_alias)? = alias;
            if let ServiceAction::RestartSaved { ref mut generation } = action {
                *generation = owner.observe("Kafka")?.generation;
            }
        }
        // Original serviceStartSpawn uses a five-second early-exit window.
        let ready = Instant::now() + Duration::from_secs(5);
        loop {
            check_active()?;
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                let status = owner.observe("Kafka")?;
                if status.state != Phase::Starting {
                    let mut message = status
                        .error
                        .unwrap_or_else(|| "Kafka exited during startup".into());
                    for part in [err.appended(64 * 1024), out.appended(8192)] {
                        if !part.is_empty() && !message.contains(&part) {
                            message.push('\n');
                            message.push_str(&part);
                        }
                    }
                    return Err(Error::new("start", message));
                }
                if Instant::now() >= ready {
                    let pid = fs::read_to_string(&receipt)?
                        .trim()
                        .parse::<u32>()
                        .ok()
                        .filter(|&pid| pid > 1 && owner.owns_group_member(pid))
                        .ok_or_else(|| {
                            Error::new("ownership", "Missing supervised Kafka process")
                        })?;
                    owner.ready(pid);
                    return Ok(owner.observe("Kafka")?);
                }
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
}
impl ServiceProvider for KafkaModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let status = owner.observe("Kafka")?;
        if !owner.has_child() {
            lock(&self.log_alias)?.take();
        }
        Ok(status)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Kafka"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "Another Kafka version is running"));
        }

        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Kafka selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && old.state == Phase::Running
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let java = self.java_for_launch(bin)?;
        let _file = lock(&self.files)?;
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Kafka selection changed"));
        }
        let i = self.instance(bin, true)?;
        self.owner.create_subdirectory(
            i.root
                .strip_prefix(&self.owner.path)
                .map_err(|e| Error::new("outsideRoot", e))?
                .join("logs")
                .as_path(),
        )?;
        let (out, err) = (&i.out, &i.err);
        let out = Output::open(self, out)?;
        let err = Output::open(self, err)?;
        if active {
            self.stop(action)?;
        }
        match self.launch(bin, action, &java, out, err) {
            Ok(status) => Ok(status),
            Err(e) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                } else {
                    lock(&self.log_alias)?.take();
                }
                lock(&self.service)?.failed(e.message.clone());
                Err(e)
            }
        }
    }
}

pub(super) fn java_command(bin: &Path, script: &Path, java: &Path) -> Result<Command> {
    let root = bin
        .ancestors()
        .nth(2)
        .ok_or_else(|| Error::new("selection", "Missing Kafka installation"))?;
    // The launchers use dirname $0 without quoting. Resolve from the
    // distribution working directory even when its parent contains spaces.
    if !script.is_file() || script.canonicalize()? != script {
        return Err(Error::new("ownership", script.display()));
    }
    let relative = script
        .strip_prefix(root)
        .map_err(|e| Error::new("selection", e))?;
    let mut cmd = Command::new(Path::new(".").join(relative));
    let path = std::env::join_paths(std::iter::once(java.join("bin")).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())),
    ))
    .map_err(|e| Error::new("java", e))?;
    cmd.current_dir(root)
        .env("JAVA_HOME", java)
        .env("PATH", path);
    Ok(cmd)
}
fn uuid(text: &str) -> Option<&str> {
    text.lines().rev().map(str::trim).find(|line| {
        line.len() == 22
            && line
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}
pub(super) fn execute(cmd: &mut Command, code: &'static str) -> Result<(String, String)> {
    let result = flyenv_platform::command::isolated_output(cmd, Duration::from_secs(60), || Ok(()))
        .map_err(|e| {
            if code == "topics" && e.kind() == ErrorKind::TimedOut {
                Error::new("topicTimeout", e)
            } else {
                e.into()
            }
        })?;
    let err = String::from_utf8_lossy(&result.stderr).trim().to_owned();
    let out = String::from_utf8_lossy(&result.stdout).into_owned();
    if !result.status.success() {
        return Err(Error::new(
            code,
            format!(
                "{} {}",
                result.status,
                if err.is_empty() { &out } else { &err }
            ),
        ));
    }
    Ok((out, err))
}
impl KafkaModule {
    fn format_storage(&self, bin: &Path, java: &Path, i: &document::Instance) -> Result<()> {
        let meta = i.root.join("data/meta.properties");
        if meta.is_symlink() || meta.try_exists()? {
            flyenv_core::files::checked_private_file(&meta, &self.owner.path)?;
            return Ok(());
        }
        let storage = bin.with_file_name("kafka-storage.sh");
        let (out, err) = execute(
            java_command(bin, &storage, java)?.arg("random-uuid"),
            "kraftUuidFailed",
        )?;
        let id = uuid(&out).ok_or_else(|| {
            if err.is_empty() {
                Error::new("kraftUuidEmpty", "Kafka StorageTool returned no cluster ID")
            } else {
                Error::new("kraftUuidFailed", err)
            }
        })?;
        self.check_distribution(bin)?;
        self.instance(bin, false)?;
        flyenv_core::files::checked_private_file(&i.config, &self.owner.path)?;
        execute(
            java_command(bin, &storage, java)?
                .args(["format", "-t", id, "-c"])
                .arg(&i.config),
            "kraftFormatFailed",
        )?;
        Ok(())
    }
}
#[test]
fn storage_requires_complete_url_safe_uuid_lines() {
    assert_eq!(
        uuid("1234567890123456789012\nWARN\r\n A_-4567890123456789012 \r\nnoise"),
        Some("A_-4567890123456789012")
    );
    assert_eq!(
        uuid("error: 1234567890123456789012\n12345678901234567890=="),
        None
    );
}

#[test]
fn unexpected_exit_drops_log_alias_and_preserves_real_logs() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let module = KafkaModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
        Arc::new(|_| Ok(vec![])),
    )?;
    let real = root.join("actual logs");
    fs::create_dir(&real)?;
    fs::write(real.join("server.log"), "keep")?;
    let alias = tempfile::tempdir_in(&root)?;
    let path = alias.path().to_owned();
    std::os::unix::fs::symlink(&real, path.join("logs"))?;
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exit 7"]);
    let child = OwnedProcess::start_group(
        command,
        File::create(root.join("stdout"))?,
        File::create(root.join("stderr"))?,
        &root.join("pid"),
    )?;
    {
        let mut owner = lock(&module.service)?;
        owner.starting(Path::new("/bin/sh"));
        owner.attach(child);
        *lock(&module.log_alias)? = Some(alias);
    }
    for _ in 0..100 {
        if module.status()?.state != Phase::Starting {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(module.status()?.error.is_some());
    assert!(!path.exists());
    assert_eq!(fs::read_to_string(real.join("server.log"))?, "keep");
    Ok(())
}
