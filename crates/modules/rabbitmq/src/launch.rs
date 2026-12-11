use super::*;
use flyenv_core::{files, web_panel::owned_connection};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// RabbitMQ opens HOME/.erlang.cookie itself. Check the same file attributes
/// that Erlang requires before disturbing a live broker, and again at launch.
fn check_cookie(root: &Path, home: &Path) -> Result<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    // SAFETY: geteuid only returns the effective identity of this process.
    let user = unsafe { libc::geteuid() };
    for dir in [root, home] {
        let fd = File::options()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(dir)?;
        let meta = fd.metadata()?;
        if dir.canonicalize()? != dir
            || meta.uid() != user
            || meta.mode() & 0o022 != 0
            || meta.mode() & 0o100 == 0
        {
            return Err(Error::new(
                "cookie",
                "The RabbitMQ cookie directory must be owned by this user and protected from other writers",
            ));
        }
    }
    let path = home.join(".erlang.cookie");
    let file = match File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if home.metadata()?.mode() & 0o200 == 0 {
                return Err(Error::new(
                    "cookie",
                    "The private RabbitMQ home must allow initial cookie creation",
                ));
            }
            return Ok(());
        }
        Err(_) => {
            return Err(Error::new(
                "cookie",
                "The private RabbitMQ cookie cannot be opened",
            ));
        }
    };
    let meta = file.metadata()?;
    let entry = path.symlink_metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.uid() != user
        || meta.mode() & 0o077 != 0
        || meta.mode() & 0o400 == 0
        || entry.dev() != meta.dev()
        || entry.ino() != meta.ino()
    {
        return Err(Error::new(
            "cookie",
            "The RabbitMQ cookie must be a readable owner-only file belonging to this user",
        ));
    }
    Ok(())
}

pub(super) struct Registry {
    child: OwnedProcess,
    pub pid: u32,
    pub exited_before_broker: bool,
}
impl Registry {
    pub fn launch(
        mut command: Command,
        port: u16,
        work: &Path,
        out: File,
        err: File,
    ) -> Result<Self> {
        command.args(["-address", "127.0.0.1", "-port", &port.to_string()]);
        let receipt = work.join("epmd.pid");
        let child = OwnedProcess::start_group(command, out, err, &receipt)?;
        let mut registry = Registry {
            child,
            pid: 0,
            exited_before_broker: false,
        };
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            check_active()?;
            if !registry.alive()? {
                return Err(Error::new("start", "Private EPMD exited during startup"));
            }
            if let Some(pid) = read_pid(&receipt)
                && registry.child.owns_group_member(pid)
                && owned_connection(pid, port).is_ok()
            {
                registry.pid = pid;
                break;
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Private EPMD did not acquire its listener",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
        Ok(registry)
    }
    pub fn alive(&mut self) -> Result<bool> {
        Ok(self.child.try_wait()?.is_none())
    }
    pub fn stop(&mut self) -> Result<()> {
        self.child.request_stop(|| Ok::<_, Error>(()))?;
        let until = Instant::now() + Duration::from_secs(6);
        while self.alive()? {
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for private EPMD to exit"));
            }
            thread::sleep(Duration::from_millis(30));
        }
        Ok(())
    }
}
impl Drop for Registry {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

pub(super) struct Plan {
    pub install: discovery::Install,
    pub settings: settings::Settings,
    pub docs: document::Documents,
    pub work: tempfile::TempDir,
    home: PathBuf,
}
impl Plan {
    pub fn prepare(module: &RabbitMQModule, install: discovery::Install) -> Result<Self> {
        let root = &module.owner.path;
        let docs = module.documents(&install)?;
        let settings = settings::Settings::parse(
            &files::read_config(&docs.config, root)?.text,
            &docs,
            &install,
        )?;
        let home = module.owner.create_subdirectory(Path::new("home"))?;
        check_cookie(root, &home)?;
        if files::read_config(&docs.plugins, root)?.text.trim() != "[rabbitmq_management]." {
            return Err(Error::new(
                "config",
                "This service requires its private rabbitmq_management plugin list",
            ));
        }
        let work = tempfile::Builder::new()
            .prefix("node-")
            .tempdir_in(module.owner.create_subdirectory(Path::new("runtime"))?)?;
        let p = Self {
            install,
            settings,
            docs,
            work,
            home,
        };
        p.data_identity(false)?;
        fs::write(p.work.path().join("env.conf"), "")?;
        fs::write(
            p.work.path().join("rabbitmq.conf"),
            format!(
                "listeners.tcp.1 = 127.0.0.1:{}\ndistribution.listener.interface = 127.0.0.1\ndistribution.listener.port_range.min = {}\ndistribution.listener.port_range.max = {}\nmanagement.tcp.ip = 127.0.0.1\nmanagement.tcp.port = {}\n",
                p.settings.amqp, p.settings.dist, p.settings.dist, p.settings.web
            ),
        )?;
        Ok(p)
    }
    fn data_identity(&self, claim: bool) -> Result<()> {
        let dir = &self.docs.data;
        if dir.canonicalize()? != *dir {
            return Err(Error::new("ownership", "RabbitMQ data directory changed"));
        }
        let marker = dir.join(".flyenv-broker");
        let value = format!("{}\n{}\n", self.install.version, self.settings.name);
        if marker.try_exists()? || marker.is_symlink() {
            files::checked_private_file(&marker, dir)?;
            if fs::read_to_string(marker)? != value {
                return Err(Error::new(
                    "dataVersion",
                    "The existing RabbitMQ store belongs to a different node or release",
                ));
            }
        } else {
            if fs::read_dir(dir)?.next().is_some() {
                return Err(Error::new(
                    "ownership",
                    "Unidentified RabbitMQ data directory",
                ));
            }
            if claim {
                document::initialize_file(&marker, dir, &value)?;
            }
        }
        for entry in fs::read_dir(dir)? {
            if entry?.file_type()?.is_symlink() {
                return Err(Error::new(
                    "ownership",
                    "Unexpected link in RabbitMQ data directory",
                ));
            }
        }
        Ok(())
    }
    pub fn ready(&self, pid: u32, epmd: u32) -> Result<()> {
        drop(owned_connection(epmd, self.settings.epmd)?);
        drop(owned_connection(pid, self.settings.dist)?);
        let mut amqp = owned_connection(pid, self.settings.amqp)?;
        amqp.write_all(b"AMQP\x00\x00\x09\x01")?;
        let mut frame = [0; 11];
        amqp.read_exact(&mut frame)?;
        if frame[0] != 1 || frame[7..11] != [0, 10, 0, 10] {
            return Err(Error::new("ready", "AMQP negotiation pending"));
        }
        let mut http = owned_connection(pid, self.settings.web)?;
        http.write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")?;
        let mut status = String::new();
        BufReader::new(http).read_line(&mut status)?;
        if status.split_whitespace().nth(1) != Some("200") {
            return Err(Error::new("ready", "RabbitMQ management is starting"));
        }
        Ok(())
    }
    fn command(&self, path: &Path) -> Command {
        let w = self.work.path();
        let mut cmd = Command::new(path);
        cmd.env_clear()
            .current_dir(w)
            .env("HOME", &self.home)
            .env("TMPDIR", w)
            .env("PATH", self.install.path())
            .env("LANG", "en_US.UTF-8")
            .env("ERL_CRASH_DUMP_SECONDS", "0")
            .env("ERL_EPMD_ADDRESS", "127.0.0.1")
            .env("ERL_EPMD_PORT", self.settings.epmd.to_string())
            .env("RABBITMQ_CONF_ENV_FILE", w.join("env.conf"))
            .env("RABBITMQ_CONFIG_FILE", w.join("rabbitmq.conf"))
            .env("RABBITMQ_ADVANCED_CONFIG_FILE", w.join("advanced.config"))
            .env("RABBITMQ_ENABLED_PLUGINS_FILE", &self.docs.plugins)
            .env("RABBITMQ_PLUGINS_DIR", &self.install.plugins)
            .env("RABBITMQ_PLUGINS_EXPAND_DIR", w.join("expanded"))
            .env("RABBITMQ_MNESIA_BASE", &self.docs.data)
            .env("RABBITMQ_LOG_BASE", &self.docs.log_dir)
            .env("RABBITMQ_PID_FILE", w.join("broker.pid"))
            .env("RABBITMQ_NODENAME", &self.settings.name)
            .env("RABBITMQ_NODE_IP_ADDRESS", "127.0.0.1")
            .env("RABBITMQ_DIST_PORT", self.settings.dist.to_string())
            .env("RABBITMQ_SERVER_ADDITIONAL_ERL_ARGS", "-start_epmd false")
            .env("RUNNING_UNDER_SYSTEMD", "true");
        cmd
    }
    pub fn launch(&self, root: &Path) -> Result<(Registry, OwnedProcess)> {
        self.install.recheck()?;
        self.data_identity(true)?;
        let log = self
            .docs
            .log_dir
            .join(format!("{}.log", self.settings.name));
        if log.try_exists()? || log.is_symlink() {
            files::checked_private_file(&log, root)?;
        }
        for dir in [&self.docs.log_dir, &self.home] {
            if dir.canonicalize()? != *dir {
                return Err(Error::new("ownership", "RabbitMQ directory changed"));
            }
        }
        check_cookie(root, &self.home)?;
        let write_log = |p: &Path| -> Result<File> {
            document::initialize_file(p, root, "")?;
            use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
            let file = File::options()
                .write(true)
                .custom_flags(libc::O_NOFOLLOW)
                .open(p)?;
            if file.metadata()?.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Refusing multiply linked startup log",
                ));
            }
            file.set_len(0)?;
            Ok(file)
        };
        let out = write_log(&self.docs.out)?;
        let err = write_log(&self.docs.err)?;
        let registry = Registry::launch(
            self.command(&self.install.epmd),
            self.settings.epmd,
            self.work.path(),
            out.try_clone()?,
            err.try_clone()?,
        )?;
        let broker = OwnedProcess::start_group(
            self.command(&self.install.bin),
            out,
            err,
            &self.work.path().join("launched.pid"),
        )?;
        Ok((registry, broker))
    }
    pub fn broker_pid(&self) -> Option<u32> {
        let pid = read_pid(&self.work.path().join("broker.pid"))?;
        (Some(pid) == read_pid(&self.work.path().join("launched.pid"))).then_some(pid)
    }
}
fn read_pid(file: &Path) -> Option<u32> {
    fs::read_to_string(file)
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|pid| *pid > 1)
}
