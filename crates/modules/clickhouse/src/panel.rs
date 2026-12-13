use super::{ClickHouseModule, panel_release::PanelRelease};
use flyenv_core::{
    download::{Progress, managed_zip::Packages},
    files,
    service::OwnedService,
    web_panel::require_ipv4_listener,
};
use flyenv_module_api::{download::TransferState, module::ServiceProvider, service::Phase};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use std::{
    fs,
    io::Write,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const PORT: u16 = 3488;
const URL: &str = "http://127.0.0.1:3488";
const CONNECTION: &str = "FlyEnv ClickHouse";
const SELECTION: &str = "verified-version.json";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Parent {
    pid: u32,
    generation: u64,
    port: u16,
}

#[derive(Default)]
struct State {
    service: OwnedService,
    parent: Option<Parent>,
    work: Option<tempfile::TempDir>,
}

pub(super) struct Panel {
    owner: ManagedDirectory,
    packages: Packages<PanelRelease>,
    opening: Mutex<()>,
    state: Mutex<State>,
    epoch: AtomicU64,
}

impl Panel {
    pub(super) fn new(owner: &ManagedDirectory) -> Result<Self> {
        let child_root = owner.create_subdirectory(Path::new("ch-ui"))?;
        let owner = ManagedDirectory::open(
            child_root
                .parent()
                .ok_or_else(|| Error::new("path", "Missing ClickHouse directory"))?,
            "ch-ui",
        )?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            packages: Default::default(),
            opening: Default::default(),
            state: Default::default(),
            epoch: Default::default(),
        })
    }

    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }

    fn check(&self, epoch: u64) -> Result<()> {
        check_active()?;
        if self.epoch.load(Ordering::Acquire) != epoch {
            return Err(Error::new(
                "superseded",
                "The ClickHouse server changed while opening CH-UI",
            ));
        }
        Ok(())
    }

    fn package(&self, epoch: u64) -> Result<PathBuf> {
        let selection = self.owner.path.join(SELECTION);
        if selection.try_exists()? || selection.is_symlink() {
            files::checked_private_file(&selection, &self.owner.path)?;
        }
        let known: String = preferences::read(&self.owner.path, SELECTION)
            .map_err(|err| Error::new("preferences", err))?;
        if !known.is_empty()
            && self
                .packages
                .inspect_release(&self.owner, &known)?
                .is_some()
        {
            return Ok(self
                .owner
                .path
                .join("packages")
                .join(format!("ch-ui-{known}/ch-ui")));
        }
        let versions = self.packages.catalog(&self.owner)?;
        let current = versions
            .first()
            .ok_or_else(|| Error::new("source", "No verified CH-UI release"))?;
        {
            let _state = lock(&self.state)?;
            self.check(epoch)?;
            if !current.installed {
                self.packages.install(&self.owner, &current.version)?;
            }
        }
        if !current.installed {
            loop {
                self.check(epoch)?;
                let status = self.progress()?;
                match status.state {
                    TransferState::Downloading
                    | TransferState::Verifying
                    | TransferState::Installing => {
                        thread::sleep(Duration::from_millis(80));
                    }
                    TransferState::Installed => break,
                    _ => {
                        return Err(Error::new(
                            "download",
                            status
                                .error
                                .as_deref()
                                .unwrap_or("CH-UI download did not complete"),
                        ));
                    }
                }
            }
        }
        self.check(epoch)?;
        if self
            .packages
            .inspect_release(&self.owner, &current.version)?
            .is_none()
        {
            return Err(Error::new(
                "ownership",
                "CH-UI installation could not be verified",
            ));
        }
        preferences::write(&self.owner.path, SELECTION, &current.version)
            .map_err(|err| Error::new("preferences", err))?;
        Ok(self
            .owner
            .path
            .join("packages")
            .join(format!("ch-ui-{}/ch-ui", current.version)))
    }

    fn config(&self, url: &str) -> Result<PathBuf> {
        let home = &self.owner.path;
        let database = self
            .owner
            .create_subdirectory(Path::new("data"))?
            .join("ch-ui.db");
        if database.try_exists()? || database.is_symlink() {
            files::checked_private_file(&database, home)?;
        }
        let config = home.join("server.yaml");
        if config.try_exists()? || config.is_symlink() {
            return files::checked_private_file(&config, home);
        }
        let mut staged = tempfile::NamedTempFile::new_in(home)?;
        write!(
            staged,
            "port: {PORT}\napp_url: {URL:?}\ndatabase_path: {}\nclickhouse_url: {url:?}\nconnection_name: {CONNECTION:?}\n",
            serde_json::to_string(&database).map_err(|err| Error::new("config", err))?
        )?;
        staged.persist_noclobber(&config).map_err(|err| err.error)?;
        Ok(config)
    }

    fn stop(&self) -> Result<()> {
        self.epoch.fetch_add(1, Ordering::AcqRel);
        {
            let mut state = lock(&self.state)?;
            let _ = self.packages.transfer.cancel()?;
            if !state.service.begin_graceful_stop()? {
                state.service.request_stop(|_| {
                    Err(Error::new(
                        "ownership",
                        "CH-UI has no owned foreground process",
                    ))
                })?;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            {
                let mut state = lock(&self.state)?;
                state.service.observe("CH-UI")?;
                if !state.service.has_child() {
                    state.parent = None;
                    state.work = None;
                    return Ok(());
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "CH-UI has not exited"));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl ClickHouseModule {
    fn panel_parent(&self) -> Result<Parent> {
        let status = self.status()?;
        let port = lock(&self.runtime)?
            .as_ref()
            .and_then(|runtime| runtime.ports.http);
        let (Some(pid), Some(port)) = (status.pid.filter(|_| status.state == Phase::Running), port)
        else {
            return Err(Error::new(
                "service",
                "Start ClickHouse with a configured HTTP port before opening CH-UI",
            ));
        };
        if !lock(&self.service)?.owns_group_member(pid) {
            return Err(Error::new(
                "ownership",
                "ClickHouse no longer owns its server process",
            ));
        }
        Ok(Parent {
            pid,
            port,
            generation: status.generation,
        })
    }

    pub(super) fn open_panel(&self) -> Result<String> {
        let panel = &self.panel;
        let _opening = panel
            .opening
            .try_lock()
            .map_err(|_| Error::new("busy", "Opening CH-UI"))?;
        let parent = self.panel_parent()?;
        {
            let mut state = lock(&panel.state)?;
            let status = state.service.observe("CH-UI")?;
            if state.parent == Some(parent)
                && let Some(pid) = status.pid.filter(|_| status.state == Phase::Running)
                && state.service.owns_group_member(pid)
                && require_ipv4_listener(pid, PORT).is_ok()
            {
                return Ok(URL.into());
            }
        }
        panel.stop()?;
        let epoch = panel.epoch.load(Ordering::Acquire);
        let bin = panel.package(epoch)?;
        let endpoint = format!("http://127.0.0.1:{}", parent.port);
        let yaml = panel.config(&endpoint)?;
        let home = panel.owner.create_subdirectory(Path::new("home"))?;
        panel.owner.create_subdirectory(Path::new("log"))?;
        let work = tempfile::tempdir_in(&panel.owner.path)?;
        let receipt = work.path().join("launched.pid");
        let mut command = Command::new(&bin);
        command
            .current_dir(&panel.owner.path)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &home)
            .env("TMPDIR", work.path())
            .env("DATABASE_PATH", panel.owner.path.join("data/ch-ui.db"))
            .args([
                "desktop",
                "--host",
                "127.0.0.1",
                "--no-browser",
                "--port",
                "3488",
                "--config",
            ])
            .arg(yaml)
            .args([
                "--clickhouse-url",
                &endpoint,
                "--connection-name",
                CONNECTION,
            ]);
        {
            // Database stop and version changes hold this guard through
            // companion retirement. Do not recreate a companion in that gap.
            let _database = self
                .operation
                .try_lock()
                .map_err(|_| Error::new("busy", "ClickHouse service operation in progress"))?;
            let mut state = lock(&panel.state)?;
            panel.check(epoch)?;
            if self.panel_parent()? != parent {
                return Err(Error::new(
                    "superseded",
                    "ClickHouse changed before CH-UI could start",
                ));
            }
            TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))
                .map_err(|err| Error::new("port", format!("CH-UI port {PORT}: {err}")))?;
            let child = OwnedProcess::start_group(
                command,
                self.open_log("ch-ui-start-out")?,
                self.open_log("ch-ui-start-error")?,
                &receipt,
            )?;
            state.service.starting(&bin);
            state.service.attach(child);
            state.parent = Some(parent);
            state.work = Some(work);
        }
        let result = self.wait_for_panel(epoch, parent, &receipt);
        if result.is_err() && panel.epoch.load(Ordering::Acquire) == epoch {
            panel.stop()?;
        }
        result
    }

    fn wait_for_panel(&self, epoch: u64, parent: Parent, receipt: &Path) -> Result<String> {
        let deadline = Instant::now() + Duration::from_secs(25);
        while Instant::now() < deadline {
            self.panel.check(epoch)?;
            let mut state = lock(&self.panel.state)?;
            let status = state.service.observe("CH-UI")?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .as_deref()
                        .unwrap_or("CH-UI stopped during launch"),
                ));
            }
            if let Ok(text) = fs::read_to_string(receipt)
                && let Ok(pid) = text.trim().parse::<u32>()
                && state.service.owns_group_member(pid)
                && require_ipv4_listener(pid, PORT).is_ok()
            {
                self.panel.check(epoch)?;
                if self.panel_parent()? != parent {
                    return Err(Error::new(
                        "superseded",
                        "ClickHouse changed while starting CH-UI",
                    ));
                }
                state.service.ready(pid);
                return Ok(URL.into());
            }
            drop(state);
            thread::sleep(Duration::from_millis(80));
        }
        Err(Error::new(
            "start",
            "CH-UI did not open its loopback listener. Review its startup logs.",
        ))
    }

    pub(super) fn stop_panel(&self) -> Result<()> {
        self.panel.stop()
    }
}
