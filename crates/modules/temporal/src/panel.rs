use super::{panel_release::PanelRelease, runtime_config::ui_port};
use flyenv_core::{
    download::managed_zip::{Packages, Publisher},
    service::{OwnedService, Phase},
    service_files as files,
    web_panel::owned_connection,
};
use flyenv_module_api::download::TransferState;
use flyenv_platform::{command::check_active, process::OwnedProcess, version_cache::Fingerprint};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

const SELECTION: &str = "verified-version.json";
const OUT: &str = "temporal-ui-start-out.log";
const ERROR: &str = "temporal-ui-start-error.log";
const CONFIG: &str = "config/temporal-ui.yaml";
const RECEIPT: &str = "foreground.pid";

#[derive(PartialEq, Eq)]
struct Target {
    base: PathBuf,
    port: u16,
    config: Fingerprint,
}

struct Instance {
    target: Target,
    work: tempfile::TempDir,
}

#[derive(Default)]
struct State {
    epoch: u64,
    service: OwnedService,
    instance: Option<Instance>,
}

pub(super) struct Panel {
    parent: PathBuf,
    owner: ManagedDirectory,
    packages: Packages<PanelRelease>,
    opening: Mutex<()>,
    state: Mutex<State>,
}

impl Panel {
    pub(super) fn new(owner: &ManagedDirectory) -> Result<Self> {
        let panel = ManagedDirectory::open(&owner.path, "web-ui")?;
        panel.mark_initialized()?;
        Ok(Self {
            parent: owner.path.clone(),
            owner: panel,
            packages: Default::default(),
            opening: Default::default(),
            state: Default::default(),
        })
    }

    pub(super) fn open(
        &self,
        base: &Path,
        init: impl FnOnce() -> Result<()>,
        parent_ready: impl Fn() -> Result<()>,
    ) -> Result<String> {
        let _opening = self
            .opening
            .try_lock()
            .map_err(|_| Error::new("busy", "Opening Temporal UI"))?;
        check_active()?;
        parent_ready()?;
        let before = lock(&self.state)?.epoch;
        let bin = self.package(before)?;
        let fingerprint = Fingerprint::read(&bin)?;
        lock(&self.state)?.require(before)?;
        parent_ready()?;
        init()?;
        let target = self.target(base)?;
        let (epoch, pid) = {
            let mut state = lock(&self.state)?;
            state.require(before)?;
            parent_ready()?;
            let status = state.service.observe("Temporal UI")?;
            let pid = status.pid.filter(|&pid| {
                status.state == Phase::Running
                    && state.instance.as_ref().is_some_and(|i| i.target == target)
                    && state.service.owns_group_member(pid)
            });
            (state.epoch, pid)
        };
        if let Some(pid) = pid
            && probe(pid, target.port).is_ok()
        {
            let mut state = lock(&self.state)?;
            state.require(epoch)?;
            let status = state.service.observe("Temporal UI")?;
            if status.state == Phase::Running
                && status.pid == Some(pid)
                && state.service.owns_group_member(pid)
            {
                parent_ready()?;
                if self.target(base)? != target {
                    return Err(Error::new(
                        "superseded",
                        "Temporal UI configuration changed",
                    ));
                }
                return Ok(url(target.port));
            }
        }
        let epoch = self.retire(Some(epoch))?;
        let result = self.launch(target, epoch, &parent_ready, bin, fingerprint);
        if let Err(error) = result {
            return match self.retire(Some(epoch)) {
                Ok(_) => Err(error),
                Err(cleanup) if cleanup.code == "superseded" => Err(error),
                Err(cleanup) => Err(Error::new(
                    cleanup.code,
                    format!(
                        "{}; Temporal UI could not be stopped: {}",
                        error.message, cleanup.message
                    ),
                )),
            };
        }
        result
    }

    pub(super) fn stop(&self) -> Result<()> {
        self.retire(None).map(|_| ())
    }

    fn target(&self, base: &Path) -> Result<Target> {
        if (base != self.parent
            && base != flyenv_core::user_config::server_directory(&self.parent)?)
            || base.canonicalize()? != base
        {
            return Err(Error::new(
                "ownership",
                "Temporal UI work directory changed",
            ));
        }
        let path = files::checked_private_file(&base.join(CONFIG), base)?;
        let config = Fingerprint::read(&path)?;
        let file = files::read_config(&path, base)?;
        let port = ui_port(&file.text)?;
        if Fingerprint::read(&path)? != config {
            return Err(Error::new(
                "superseded",
                "Temporal UI configuration changed",
            ));
        }
        Ok(Target {
            base: base.into(),
            port,
            config,
        })
    }

    fn desktop_bin(&self) -> Result<Option<PathBuf>> {
        let Some(profile) = PanelRelease::desktop_profile(&self.owner.path) else {
            return Ok(None);
        };
        let Some(paths) = PanelRelease::desktop_paths(profile)? else {
            return Ok(None);
        };
        let dir = paths.app.join("temporal-ui");
        let binary = dir.join(PanelRelease::EXECUTABLE);
        if !binary.is_symlink() && !binary.try_exists()? {
            return Ok(None);
        }
        let version = files::checked_private_file(&dir.join("version.txt"), &dir)
            .and_then(|p| files::read_config(&p, &dir))
            .map(|doc| doc.text)
            .unwrap_or_default();
        super::releases::desktop_helper::<PanelRelease>(&self.parent, &dir, version.trim())
            .map(Some)
    }

    fn package(&self, epoch: u64) -> Result<PathBuf> {
        if let Some(bin) = self.desktop_bin()? {
            return Ok(bin);
        }
        let selection = self.owner.path.join(SELECTION);
        if selection.try_exists()? || selection.is_symlink() {
            files::checked_private_file(&selection, &self.owner.path)?;
        }
        let pinned: String = preferences::read(&self.owner.path, SELECTION)
            .map_err(|err| Error::new("preferences", err))?;
        if PanelRelease::valid(&pinned)
            && self
                .packages
                .inspect_release(&self.owner, &pinned)?
                .is_some()
        {
            return Ok(self.binary(&pinned));
        }

        let versions = self.packages.catalog(&self.owner)?;
        let release = versions
            .first()
            .ok_or_else(|| Error::new("source", "No verified Temporal UI release"))?;
        {
            let state = lock(&self.state)?;
            state.require(epoch)?;
            if !release.installed {
                self.packages.install(&self.owner, &release.version)?;
            }
        }
        if !release.installed {
            loop {
                lock(&self.state)?.require(epoch)?;
                let progress = self.packages.transfer.snapshot()?;
                match progress.state {
                    TransferState::Downloading
                    | TransferState::Verifying
                    | TransferState::Installing => thread::sleep(Duration::from_millis(80)),
                    TransferState::Installed => break,
                    _ => {
                        return Err(Error::new(
                            "download",
                            progress
                                .error
                                .as_deref()
                                .unwrap_or("Temporal UI download did not complete"),
                        ));
                    }
                }
            }
        }
        lock(&self.state)?.require(epoch)?;
        if let Some(bin) = self.desktop_bin()? {
            return Ok(bin);
        }
        if self
            .packages
            .inspect_release(&self.owner, &release.version)?
            .is_none()
        {
            return Err(Error::new(
                "ownership",
                "Temporal UI installation could not be verified",
            ));
        }
        preferences::write(&self.owner.path, SELECTION, &release.version)
            .map_err(|err| Error::new("preferences", err))?;
        Ok(self.binary(&release.version))
    }

    fn binary(&self, version: &str) -> PathBuf {
        self.owner
            .path
            .join(PanelRelease::DIRECTORY)
            .join(PanelRelease::dirname(version))
            .join(PanelRelease::EXECUTABLE)
    }

    fn launch(
        &self,
        target: Target,
        epoch: u64,
        parent_ready: &impl Fn() -> Result<()>,
        bin: PathBuf,
        fingerprint: Fingerprint,
    ) -> Result<String> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = tempfile::tempdir_in(&self.owner.path)?;
        let receipt = work.path().join(RECEIPT);
        let mut command = Command::new(&bin);
        command
            .current_dir(
                bin.parent()
                    .ok_or_else(|| Error::new("selection", "Missing Temporal UI directory"))?,
            )
            .env_clear();
        flyenv_platform::process::service_environment(&mut command, &home, work.path())
            .arg("-r")
            .arg(&target.base)
            .args(["-c", "config", "-e", "temporal-ui", "start"]);

        let port = target.port;
        let stderr;
        {
            let mut state = lock(&self.state)?;
            state.require(epoch)?;
            if self.target(&target.base)? != target {
                return Err(Error::new(
                    "superseded",
                    "Temporal UI configuration changed",
                ));
            }
            TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                .map_err(|err| Error::new("port", format!("Temporal UI port {port}: {err}")))?;
            let records =
                flyenv_core::service::DesktopPidFiles::companion(&self.parent, "temporal-ui")?;
            let out = self.open_log(&target.base, OUT)?;
            let err = self.open_log(&target.base, ERROR)?;
            stderr = super::document::StartupStderr::capture(&err);
            // Parent Stop and version changes can retire the panel while a
            // download is in flight. Recheck the parent under the panel lock
            // just before publishing a child that Stop can then take over.
            parent_ready()?;
            if Fingerprint::read(&bin)? != fingerprint || bin.canonicalize()? != bin {
                return Err(Error::new("ownership", "Temporal UI executable changed"));
            }
            // A background shell job inherits ignored SIGINT. Keep the
            // panel in the foreground so that its original stop signal works.
            let child = {
                let child = OwnedProcess::start_foreground_group(command, out, err)?;
                let pid = child
                    .group_id()
                    .ok_or_else(|| Error::new("ownership", "Missing Temporal UI group"))?;
                fs::write(&receipt, format!("{pid}\n"))?;
                child
            };
            state.service.starting(&bin);
            state.service.attach_with_pid_files(child, records);
            state.instance = Some(Instance { target, work });
        }
        self.wait_ready(epoch, port, &receipt, parent_ready)
            .map_err(|e| stderr.explain(e))
    }

    fn open_log(&self, base: &Path, name: &str) -> Result<File> {
        let path = base.join(name);
        if !path.try_exists()? && !path.is_symlink() {
            let staged = tempfile::NamedTempFile::new_in(base)?;
            if let Err(err) = staged.persist_noclobber(&path)
                && err.error.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(err.error.into());
            }
        }
        files::append_log_handle(&path, base)
    }

    fn wait_ready(
        &self,
        epoch: u64,
        port: u16,
        receipt: &Path,
        parent_ready: &impl Fn() -> Result<()>,
    ) -> Result<String> {
        let launched = Instant::now();
        let deadline = launched + Duration::from_secs(25);
        while Instant::now() < deadline {
            let pid = {
                let mut state = lock(&self.state)?;
                state.require(epoch)?;
                let status = state.service.observe("Temporal UI")?;
                if status.state != Phase::Starting {
                    return Err(Error::new(
                        "start",
                        status
                            .error
                            .as_deref()
                            .unwrap_or("Temporal UI exited during launch"),
                    ));
                }
                read_pid(receipt)?.filter(|&pid| state.service.owns_group_member(pid))
            };
            if launched.elapsed() >= Duration::from_secs(2)
                && let Some(pid) = pid
                && probe(pid, port).is_ok()
            {
                let mut state = lock(&self.state)?;
                state.require(epoch)?;
                if state.service.owns_group_member(pid) {
                    parent_ready()?;
                    let instance = state.instance.as_ref().ok_or_else(|| {
                        Error::new("ownership", "Temporal UI startup record is missing")
                    })?;
                    if self.target(&instance.target.base)? != instance.target {
                        return Err(Error::new(
                            "superseded",
                            "Temporal UI configuration changed",
                        ));
                    }
                    state.service.ready(pid);
                    return Ok(url(port));
                }
            }
            thread::sleep(Duration::from_millis(80));
        }
        Err(Error::new(
            "start",
            "Temporal UI did not open its owned loopback HTTP listener. Review the startup logs.",
        ))
    }

    fn retire(&self, expected: Option<u64>) -> Result<u64> {
        let epoch = {
            let mut state = lock(&self.state)?;
            if let Some(epoch) = expected {
                state.require_epoch(epoch)?;
            }
            state.epoch = state.epoch.wrapping_add(1);
            self.packages.transfer.cancel()?;
            let status = state.service.observe("Temporal UI")?;
            // Startup can be cancelled before it publishes readiness. Accept
            // only the foreground PID emitted by our own private supervisor.
            if status.state == Phase::Starting
                && let Some(instance) = &state.instance
                && let Ok(Some(pid)) = read_pid(&instance.work.path().join(RECEIPT))
                && state.service.owns_group_member(pid)
            {
                state.service.ready(pid);
            }
            #[cfg(windows)]
            state.service.stop_owned_job()?;
            #[cfg(unix)]
            if !state.service.begin_interrupt_stop()? {
                state.service.request_stop::<std::io::Error>(|_| {
                    Err(std::io::Error::other("Temporal UI is not supervised"))
                })?;
            }
            state.epoch
        };
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            {
                let mut state = lock(&self.state)?;
                state.require_epoch(epoch)?;
                state.service.observe("Temporal UI")?;
                if !state.service.has_child() {
                    state.instance = None;
                    break;
                }
            }
            if Instant::now() >= deadline {
                let mut state = lock(&self.state)?;
                state.require_epoch(epoch)?;
                return Err(state.service.stop_timeout("Temporal UI has not exited"));
            }
            thread::sleep(Duration::from_millis(50));
        }
        self.packages.transfer.shutdown(Duration::from_secs(4))?;
        Ok(epoch)
    }
}

impl State {
    fn require_epoch(&self, epoch: u64) -> Result<()> {
        if self.epoch != epoch {
            return Err(Error::new(
                "superseded",
                "Temporal UI operation was replaced",
            ));
        }
        Ok(())
    }

    fn require(&self, epoch: u64) -> Result<()> {
        check_active()?;
        self.require_epoch(epoch)
    }
}

fn read_pid(path: &Path) -> Result<Option<u32>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text.trim().parse::<u32>().ok().filter(|pid| *pid > 1)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn probe(pid: u32, port: u16) -> Result<()> {
    let mut stream = owned_connection(pid, port)?;
    write!(
        stream,
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )?;
    let mut status = String::new();
    BufReader::new(stream).take(1024).read_line(&mut status)?;
    let mut words = status.split_whitespace();
    if matches!(words.next(), Some("HTTP/1.0" | "HTTP/1.1"))
        && words
            .next()
            .and_then(|value| value.parse::<u16>().ok())
            .is_some_and(|status| (200..400).contains(&status))
    {
        return Ok(());
    }
    Err(Error::new(
        "start",
        "Temporal UI HTTP endpoint is not ready",
    ))
}

fn url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/")
}
