//! Opt-in validation slice. All mutable files belong to one private root.
mod config;
mod preferences;
use flyenv_core::{files, service::OwnedService};
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ServiceProvider, SoftwareModule,
    },
    service::{Installation, Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::discovery::{discover, version_components};
use flyenv_platform::process::{OwnedProcess, StopSignal, version_output};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::{self, File},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "redis",
    capabilities: &[
        "installations",
        "packageCatalog",
        "check",
        "service",
        "config",
        "logs",
        "terminal",
    ],
};

pub struct RedisModule {
    cache: std::sync::Arc<VersionCache>,
    environment: std::sync::Arc<DiscoveryEnvironment>,
    scans: flyenv_platform::scan::ScanControl,
    owner: ManagedDirectory,
    dir: PathBuf,
    bins: Mutex<BTreeSet<PathBuf>>,
    operation: Mutex<()>,
    files: Mutex<()>,
    service: Mutex<OwnedService>,
}

impl RedisModule {
    pub fn open(root: &Path) -> Result<Self> {
        let cache = std::sync::Arc::new(VersionCache::new(root.to_owned()));
        Self::with_cache(root, cache)
    }

    pub fn with_cache(root: &Path, cache: std::sync::Arc<VersionCache>) -> Result<Self> {
        Self::with_discovery(root, cache, Default::default())
    }

    pub fn with_discovery(
        root: &Path,
        cache: std::sync::Arc<VersionCache>,
        environment: std::sync::Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "redis")?;
        let dir = owner.create_subdirectory(Path::new("instance"))?;
        if !owner.initialized()? {
            let path = dir.join("redis.conf");
            if !path.try_exists()? {
                let mut file = tempfile::NamedTempFile::new_in(&dir)?;
                file.write_all(config::template()?.as_bytes())?;
                file.persist_noclobber(path).map_err(|e| e.error)?;
            }
            owner.mark_initialized()?;
        }
        Ok(Self {
            cache,
            environment,
            scans: Default::default(),
            owner,
            dir,
            bins: Mutex::default(),
            operation: Mutex::default(),
            files: Mutex::default(),
            service: Mutex::default(),
        })
    }

    fn executable(&self, candidate: &Path) -> Result<(PathBuf, String)> {
        let binary = candidate.canonicalize()?;
        if !lock(&self.bins)?.contains(&binary) {
            return Err(Error::new("selection", "Select a scanned executable"));
        }
        // Recheck the selected program independently of the persisted display value.
        let version = Self::version(&binary)?;
        Ok((binary, version))
    }

    fn valid_version(value: &str) -> bool {
        version_components(value).is_some()
    }

    fn version(bin: &Path) -> Result<String> {
        Self::parse_version(version_output(bin, "-v")?)
    }

    fn parse_version((ok, output): (bool, String)) -> Result<String> {
        let banner = output.trim_start().strip_prefix("Redis server ");
        if ok
            && let Some(version) = banner
                .and_then(|banner| {
                    banner
                        .split_whitespace()
                        .find_map(|field| field.strip_prefix("v="))
                        .or_else(|| banner.strip_prefix("version ")?.split_whitespace().next())
                })
                .and_then(|s| s.split('-').next())
                .filter(|v| Self::valid_version(v))
        {
            return Ok(version.into());
        }
        Err(Error::new("version", output))
    }

    fn spawn(&self, bin: &Path, options: config::Options, action: ServiceAction) -> Result<()> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, options.port));
        // Refuse an occupied port before starting our own process.
        drop(TcpListener::bind(address)?);
        let pidfile = self.dir.join("server.pid");
        let log = self.dir.join("server.log");
        for path in [&pidfile, &log] {
            if path.is_symlink() || path.try_exists()? {
                files::checked_private_file(path, &self.dir)?;
            }
        }
        if pidfile.try_exists()? {
            return Err(Error::new(
                "inUse",
                "The validation prefix still contains a PID file",
            ));
        }
        let stderr = File::options().create(true).append(true).open(&log)?;
        // Only validated values are passed to Redis. Includes, modules and
        // arbitrary output paths cannot be injected through the editable file.
        let mut args: Vec<OsString> = [
            "--bind",
            "127.0.0.1",
            "--port",
            &options.port.to_string(),
            "--timeout",
            &options.timeout.to_string(),
            "--protected-mode",
            "yes",
            "--daemonize",
            "no",
            "--save",
            "",
            "--appendonly",
            "no",
            "--dir",
            ".",
            "--pidfile",
        ]
        .map(Into::into)
        .into();
        args.push(pidfile.clone().into());
        args.extend([OsString::from("--logfile"), log.into()]);
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            owner.starting(bin);
            let child = OwnedProcess::start(bin, &args, &self.dir, stderr, StopSignal::Term)?;
            owner.attach(child);
        }
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = self.status()?;
            if state.state == Phase::Error {
                return Err(Error::new("service", state.error.unwrap_or_default()));
            }
            if let Ok(raw) = fs::read_to_string(&pidfile)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && ping(address)
            {
                lock(&self.service)?.ready(pid);
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::new("timeout", "Redis readiness timed out"));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn stop(&self) -> Result<ServiceStatus> {
        self.stop_if_current(ServiceAction::Stop)
    }
    fn stop_if_current(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|_| {
                Err(Error::new(
                    "platform",
                    "Native graceful shutdown is only validated on Unix",
                ))
            })?;
        }
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for Redis to stop"));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

fn ping(address: SocketAddr) -> bool {
    let Ok(mut socket) = TcpStream::connect_timeout(&address, Duration::from_millis(150)) else {
        return false;
    };
    let mut response = [0; 7];
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .is_ok()
        && socket.write_all(b"*1\r\n$4\r\nPING\r\n").is_ok()
        && socket.read_exact(&mut response).is_ok()
        && response == *b"+PONG\r\n"
}

impl InstallationProvider for RedisModule {
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>> {
        let deadline = flyenv_platform::scan::deadline();
        flyenv_platform::scan::with_deadline(deadline, || {
            self.environment.generation();
            self.scan_in_batch(directories, &Default::default())
        })
    }
    fn scan_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(directories, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
    ) -> Result<flyenv_module_api::service::InstallationScan> {
        let permit = self.scans.start()?;
        let candidates = discover(
            "redis-server",
            "redis",
            None,
            directories,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut report = flyenv_module_api::service::InstallationScan::default();
        for candidate in candidates {
            permit.check()?;
            let version = self.cache.version(
                &candidate.bin,
                "redis/-v/1",
                || permit.check(),
                Self::valid_version,
                |path| Self::parse_version(permit.version_output(path, "-v")?),
            );
            report.record(
                Installation {
                    bin: candidate.bin,
                    install_dir: candidate.install_dir,
                    source: candidate.source.into(),
                    aliases: candidate.aliases,
                    in_path: candidate.in_path,
                    version: String::new(),
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|v| std::cmp::Reverse(version_components(&v.version)));
        let mut latest = lock(&self.bins)?;
        permit.check()?;
        *latest = report.items.iter().map(|v| v.bin.clone()).collect();
        Ok(report)
    }
}

impl ServiceProvider for RedisModule {
    fn status(&self) -> Result<ServiceStatus> {
        Ok(lock(&self.service)?.observe("Redis")?)
    }

    fn control(&self, action: ServiceAction, executable: Option<&Path>) -> Result<ServiceStatus> {
        let _operation =
            OwnedService::operation(&self.service, &self.operation, action, executable)?;
        if action == ServiceAction::Stop {
            return self.stop();
        }
        if !cfg!(unix) {
            return Err(Error::new(
                "platform",
                "Validation slice requires a Unix supervisor",
            ));
        }
        let (bin, _) = self.executable(executable.ok_or_else(|| Error::new("argument", "bin"))?)?;
        let options = config::parse(&self.read()?.text)?;
        self.status()?;
        if matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) {
            self.stop_if_current(action)?;
        }
        if lock(&self.service)?.has_child() {
            return Err(Error::new("running", "Service already started"));
        }
        if let Err(error) = self.spawn(&bin, options, action) {
            if matches!(error.code, "superseded" | "closing") {
                return Err(error);
            }
            self.stop()?;
            lock(&self.service)?.failed(error.message.clone());
            return Err(error);
        }
        self.status()
    }
}

impl CheckProvider for RedisModule {
    fn check(&self, executable: &Path) -> Result<String> {
        let (_, version) = self.executable(executable)?;
        let options = config::parse(&self.read()?.text)?;
        Ok(format!("Redis {version} · 127.0.0.1:{}", options.port))
    }
}

impl ConfigProvider for RedisModule {
    fn read(&self) -> Result<ConfigFile> {
        files::read_config(&self.dir.join("redis.conf"), &self.dir)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        config::parse(text)?;
        files::save_config(&self.dir.join("redis.conf"), &self.dir, text, revision)
    }
}

impl LogProvider for RedisModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        if kind != "server" {
            return Err(Error::new("argument", "Expected server log"));
        }
        files::read_log(&self.dir.join("server.log"), &self.dir, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        if kind != "server" {
            return Err(Error::new("argument", "Expected server log"));
        }
        let _guard = lock(&self.files)?;
        files::clear_log(&self.dir.join("server.log"), &self.dir, kind)
    }
}

impl SoftwareModule for RedisModule {
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(flyenv_module_api::package_catalog::CatalogSpec {
            package: "redis",
            brew_versioned: true,
            port_description: "Redis is an open source, advanced key-value store.",
        })
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(
        &self,
    ) -> Option<&dyn flyenv_module_api::preferences::VersionPreferencesProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        self.stop().map(|_| ())
    }
}

impl Drop for RedisModule {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            tracing::warn!("Redis shutdown: {error}");
        }
    }
}
