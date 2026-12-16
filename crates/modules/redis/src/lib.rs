//! Redis discovery, private version documents and supervised service ownership.
mod auth;
mod commander;
pub use commander::{NodeBinding, NodeSelection, Opened as CommanderOpened};
mod config;
mod major;
pub use major::DocumentTarget;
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
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File},
    io::Write,
    net::{Ipv4Addr, SocketAddr, TcpListener},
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
    bins: Mutex<BTreeMap<PathBuf, String>>,
    product: bool,
    operation: Mutex<()>,
    files: Mutex<()>,
    service: Mutex<OwnedService>,
    commander: commander::Commander,
    connection: Mutex<Option<std::sync::Arc<commander::Connection>>>,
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
        Self::construct(root, cache, environment, false)
    }

    pub fn with_major_discovery(
        root: &Path,
        cache: std::sync::Arc<VersionCache>,
        environment: std::sync::Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        Self::construct(root, cache, environment, true)
    }

    fn construct(
        root: &Path,
        cache: std::sync::Arc<VersionCache>,
        environment: std::sync::Arc<DiscoveryEnvironment>,
        product: bool,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "redis")?;
        let new_validation_dir = !product && !owner.path.join("instance").try_exists()?;
        let dir = if product {
            owner.path.clone()
        } else {
            owner.create_subdirectory(Path::new("instance"))?
        };
        if !owner.initialized()? || new_validation_dir {
            let path = dir.join("redis.conf");
            if !product && !path.try_exists()? {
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
            product,
            bins: Mutex::default(),
            operation: Mutex::default(),
            files: Mutex::default(),
            service: Mutex::default(),
            commander: commander::Commander::new(root.canonicalize()?),
            connection: Default::default(),
        })
    }

    pub fn with_commander_node(mut self, node: NodeSelection) -> Self {
        self.commander.node = Some(node);
        self
    }

    fn commander_connection(&self) -> Result<std::sync::Arc<commander::Connection>> {
        let status = self.status()?;
        lock(&self.connection)?
            .as_ref()
            .filter(|c| status.state == Phase::Running && status.pid == Some(c.pid))
            .cloned()
            .ok_or_else(|| Error::new("redisStopped", "Start the managed Redis service first"))
    }

    fn executable(&self, candidate: &Path) -> Result<(PathBuf, String)> {
        let binary = candidate.canonicalize()?;
        let known = lock(&self.bins)?
            .get(&binary)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a scanned executable"))?;
        // Recheck the selected program independently of the persisted display value.
        let version = Self::version(&binary)?;
        if version != known {
            return Err(Error::new(
                "selection",
                "Redis executable changed; refresh installations",
            ));
        }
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

    fn spawn(
        &self,
        bin: &Path,
        options: config::Options,
        action: ServiceAction,
        paths: Option<&major::MajorFiles>,
    ) -> Result<()> {
        let selected = self.hold_target(paths, action == ServiceAction::StartVersion)?;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, options.port));
        // Refuse an occupied port before starting our own process.
        drop(TcpListener::bind(address)?);
        let pidfile = paths.map_or_else(|| self.dir.join("server.pid"), |p| p.pid.clone());
        let log = paths.map_or_else(|| self.dir.join("server.log"), |p| p.log.clone());
        let cwd = paths.map_or(self.dir.as_path(), |p| p.data.as_path());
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
            "--dir",
            ".",
            "--pidfile",
        ]
        .map(Into::into)
        .into();
        args.push(pidfile.clone().into());
        args.extend([OsString::from("--logfile"), log.into()]);
        args.extend(options.arguments);
        let proof = auth::Readiness::new()?;
        if options.auth.is_some() {
            args.extend([
                "--unixsocket".into(),
                proof.socket().into(),
                "--unixsocketperm".into(),
                "600".into(),
            ]);
        }
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            owner.starting(bin);
            let config = options
                .auth
                .as_ref()
                .map(|password| password.private_config(&self.dir))
                .transpose()?;
            let child = OwnedProcess::start_with_config(
                bin,
                &args,
                cwd,
                stderr,
                StopSignal::Term,
                config.as_ref(),
                Some(&proof.receipt()),
            )?;
            owner.attach(child);
        }
        drop(selected);
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = self.status()?;
            if state.state == Phase::Error {
                return Err(Error::new("service", state.error.unwrap_or_default()));
            }
            if let Ok(raw) = fs::read_to_string(&pidfile)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && proof.ready(address, pid, options.auth.as_ref())
            {
                lock(&self.service)?.ready(pid);
                if self.product {
                    *lock(&self.connection)? = Some(std::sync::Arc::new(commander::Connection {
                        pid,
                        port: options.port,
                        idle_timeout: options.timeout,
                        private: (options.auth.is_some() && self.commander.node.is_some())
                            .then_some(proof),
                        password: options.auth,
                    }));
                }
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::new("timeout", "Redis readiness timed out"));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn runtime_config(
        &self,
        bin: &Path,
        bound: bool,
    ) -> Result<(Option<major::MajorFiles>, config::Options)> {
        if !self.product {
            return Ok((None, config::parse(&self.read()?.text)?));
        }
        let _guard = lock(&self.files)?;
        let paths = if bound {
            self.major_for(bin.to_owned(), None)?
        } else {
            self.major_files(None)?
        };
        if paths.binary != bin {
            return Err(Error::new("selection", "Redis selection changed"));
        }
        self.prepare(&paths)?;
        paths.check_data(&self.dir)?;
        let doc = files::read_config(&paths.config, &self.dir)?;
        let options = paths.options(&doc.text)?;
        Ok((Some(paths), options))
    }

    fn stop(&self) -> Result<ServiceStatus> {
        self.stop_if_current(ServiceAction::Stop, None)
    }
    fn stop_if_current(
        &self,
        action: ServiceAction,
        paths: Option<&major::MajorFiles>,
    ) -> Result<ServiceStatus> {
        {
            let _selected = self.hold_target(paths, action == ServiceAction::StartVersion)?;
            lock(&self.service)?.check_before_stop(action)?;
            let previous = lock(&self.connection)?.take();
            let stop = (|| {
                if self.product {
                    self.commander.stop()?;
                }
                let mut owner = lock(&self.service)?;
                owner.check_before_stop(action)?;
                owner.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "Native graceful shutdown is only validated on Unix",
                    ))
                })
            })();
            if let Err(error) = stop {
                *lock(&self.connection)? = previous;
                return Err(error);
            }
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
                    components: Default::default(),
                    bin: candidate.bin,
                    install_dir: candidate.install_dir,
                    source: candidate.source.into(),
                    aliases: candidate.aliases,
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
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
        *latest = report
            .items
            .iter()
            .map(|v| (v.bin.clone(), v.version.clone()))
            .collect();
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
        let (paths, options) = self.runtime_config(&bin, action == ServiceAction::StartVersion)?;
        self.status()?;
        if matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) {
            if self.product
                && self
                    .status()?
                    .bin
                    .as_deref()
                    .is_some_and(|running| running != bin)
                && lock(&self.service)?.has_child()
            {
                return Err(Error::new(
                    "inUse",
                    "Stop the currently running Redis installation before switching versions",
                ));
            }
            self.stop_if_current(action, paths.as_ref())?;
        }
        if lock(&self.service)?.has_child() {
            return Err(Error::new("running", "Service already started"));
        }
        if let Err(error) = self.spawn(&bin, options, action, paths.as_ref()) {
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
        let (bin, version) = self.executable(executable)?;
        let (_, options) = self.runtime_config(&bin, false)?;
        Ok(format!("Redis {version} · 127.0.0.1:{}", options.port))
    }
}

impl ConfigProvider for RedisModule {
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        if !self.product && target.is_empty() {
            return self.read();
        }
        self.read_major(Some(target), false)
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        self.read_major(Some(target), true).map(|v| Some(v.text))
    }
    fn default_text(&self) -> Result<Option<String>> {
        if self.product {
            self.read_major(None, true).map(|v| Some(v.text))
        } else {
            Ok(None)
        }
    }
    fn read(&self) -> Result<ConfigFile> {
        if self.product {
            return self.read_major(None, false);
        }
        files::read_config(&self.dir.join("redis.conf"), &self.dir)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        if self.product {
            return self.save_major(text, revision);
        }
        let _guard = lock(&self.files)?;
        config::parse(text)?;
        files::save_config(&self.dir.join("redis.conf"), &self.dir, text, revision)
    }
}

impl LogProvider for RedisModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        if self.product {
            if let Some((path, root)) = self.commander.log(kind) {
                return files::read_log(&path, &root, kind, cursor);
            }
            let _guard = lock(&self.files)?;
            let target = self.major_files(Some(kind))?;
            return files::read_log(&target.log, &self.dir, kind, cursor);
        }
        if kind != "server" {
            return Err(Error::new("argument", "Expected server log"));
        }
        files::read_log(&self.dir.join("server.log"), &self.dir, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        self.clear_owned_log(kind, None)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        self.clear_owned_log(kind, Some(id))
    }
}

impl RedisModule {
    fn clear_owned_log(&self, kind: &str, expected_id: Option<&str>) -> Result<LogChunk> {
        if self.product {
            if let Some((path, root)) = self.commander.log(kind) {
                return files::clear_module_log(&path, &root, kind, expected_id);
            }
            let _guard = lock(&self.files)?;
            let target = self.major_files(Some(kind))?;
            return files::clear_module_log(&target.log, &self.dir, kind, expected_id);
        }
        if kind != "server" {
            return Err(Error::new("argument", "Expected server log"));
        }
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.dir.join("server.log"), &self.dir, kind, expected_id)
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetArgs {
    bin: Option<PathBuf>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyArgs {}

impl SoftwareModule for RedisModule {
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        if !self.product {
            return Vec::new();
        }
        use flyenv_module_api::module::ModuleOperation;
        vec![
            ModuleOperation::new("commanderOpen", |_: EmptyArgs| {
                self.commander.open(|| self.commander_connection())
            }),
            ModuleOperation::new("commanderStop", |_: EmptyArgs| self.commander.stop()),
            ModuleOperation::new("commanderStatus", |_: EmptyArgs| self.commander.status()),
            ModuleOperation::new("documentTarget", |args: TargetArgs| {
                self.document_target_for(args.bin.as_deref())
            }),
        ]
    }
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(flyenv_module_api::package_catalog::CatalogSpec {
            package: "redis",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
            row_actions: true,
            official_brew: None,
            port_description: "Redis is an open source, advanced key-value store.",
            port_version: None,
            port_companions: None,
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
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let known = bin
            .map(|path| lock(&self.bins).map(|bins| bins.get(path).cloned()))
            .transpose()?
            .flatten();
        if bin.is_some()
            && (known.is_none() || version.is_some_and(|v| Some(v) != known.as_deref()))
        {
            return Err(Error::new("selection", "Redis installation changed"));
        }
        let Some(v) = known.as_deref().or(version) else {
            return Ok(vec![]);
        };
        let major = if v.contains('.') {
            version_components(v).map(|parts| parts[0])
        } else {
            v.parse::<u32>().ok()
        };
        let Some(major) = major.filter(|n| *n > 0) else {
            return Ok(vec![]);
        };
        // The isolated harness has only its original single configuration.
        let name = match (self.product, logs) {
            (true, true) => format!("redis-{major}.log"),
            (true, false) => format!("redis-{major}.conf"),
            (false, true) => "server.log".into(),
            (false, false) => "redis.conf".into(),
        };
        if !logs {
            return Ok(vec![("main".into(), self.dir.join(name))]);
        }
        let mut result = vec![("log".into(), self.dir.join(name))];
        for kind in ["redis-commander-start-out", "redis-commander-start-error"] {
            if let Some((path, _)) = self.commander.log(kind) {
                result.push((kind.into(), path));
            }
        }
        Ok(result)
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

#[test]
fn managed_files_never_prepare_redis_or_commander() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = RedisModule::with_major_discovery(
        &root,
        std::sync::Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?;
    let bin = root.join("redis-server");
    lock(&db.bins)?.insert(bin.clone(), "7.4.3".into());
    assert_eq!(
        db.managed_files(Some("7.4.3"), Some(&bin), false)?,
        vec![("main".into(), root.join("redis/redis-7.conf"))]
    );
    let logs = db.managed_files(Some("7"), None, true)?;
    assert_eq!(logs.len(), 3);
    assert_eq!(logs[0].1, root.join("redis/redis-7.log"));
    assert_eq!(
        logs[2].1,
        root.join("redis-commander/log/redis-commander.start.error.log")
    );
    assert!(db.managed_files(Some("7/../2"), None, false)?.is_empty());
    assert!(db.managed_files(Some("8.0"), Some(&bin), false).is_err());
    for name in [
        "redis/db-7",
        "redis/redis-7.conf",
        "redis/redis-7-default.conf",
        "redis-commander",
    ] {
        assert!(!root.join(name).exists());
    }
    Ok(())
}
