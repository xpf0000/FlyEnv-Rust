use super::{
    runtime::{Plan, responds},
    *,
};
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::command::check_active;
#[cfg(not(target_os = "linux"))]
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::Error;
use std::{
    fs,
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

impl CaddyModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|_| {
                Err(Error::new("platform", "This engine needs Unix supervision"))
            })?;
        }
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "stopping",
                    format!("Waiting for {} to exit", self.engine.label()),
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }

    // Caddy runs from an isolated JSON snapshot. Watching that file would
    // bypass validation of edits to the actual shared Caddyfile.
    pub(super) fn reload_changed(&self) -> Result<bool> {
        use sha2::{Digest, Sha256};
        let state = self.status()?;
        if state.state != Phase::Running {
            return Ok(false);
        }
        let Some(bin) = state.bin else {
            return Ok(false);
        };
        let expected = {
            let _files = lock(&self.files)?;
            let digest: [u8; 32] = Sha256::digest(self.config_file("Caddyfile")?.text).into();
            let mut runtime = lock(&self.runtime)?;
            let Some(plan) = runtime.as_mut().filter(|p| p.bin == bin) else {
                return Ok(false);
            };
            if digest == plan.observed {
                plan.pending = None;
                return Ok(false);
            }
            // Let the editor's 800 ms save action win and avoid half-written files.
            if plan.pending.replace(digest) != Some(digest) {
                return Ok(false);
            }
            digest
        };
        match self.control_bound(
            ServiceAction::RestartSaved {
                generation: state.generation,
            },
            Some(&bin),
            true,
            Some(expected),
        ) {
            Ok(_) => Ok(true),
            Err(error) if matches!(error.code, "busy" | "superseded") => Ok(false),
            Err(error) => Err(error),
        }
    }

    pub fn apply_sites(
        &self,
        state: ServiceStatus,
        unchanged: impl FnOnce(ServiceStatus),
    ) -> Result<(Vec<String>, bool)> {
        if state.state != Phase::Running {
            let sites = self.registered_sites(false)?;
            return Ok((sites.warnings, !sites.content.is_empty()));
        }
        let file = self.config_file("Caddyfile")?;
        let (_, storage, import) = self.runtime_input(&file.text)?;
        let sites = self.effective_sites(&file.text, storage, import)?;
        if !sites.tls.is_empty()
            && let Some(active) = lock(&self.runtime)?.as_ref()
        {
            tls::check_storage(&active.storage)?;
        }
        let revision = tls::snapshot(&self.owner.path, &sites, self.engine.label())?.revision;
        if lock(&self.runtime)?
            .as_ref()
            .is_some_and(|active| active.site_revision == revision)
        {
            unchanged(state);
        } else {
            self.restart_site_owner(state)?;
        }
        Ok((sites.warnings, false))
    }

    pub fn restart_site_owner(&self, state: ServiceStatus) -> Result<()> {
        let bin = state
            .bin
            .ok_or_else(|| Error::new("service", "Missing Caddy owner identity"))?;
        self.control_bound(
            ServiceAction::RestartSaved {
                generation: state.generation,
            },
            Some(&bin),
            true,
            None,
        )?;
        Ok(())
    }

    /// Only fully running plans can authorize a site link. Reads serialize with plan swaps.
    pub fn active_site_bindings(&self) -> Result<Vec<SiteBinding>> {
        let _operation = lock(&self.operation)?;
        if self.status()?.state != Phase::Running {
            return Ok(Vec::new());
        }
        Ok(lock(&self.runtime)?
            .as_ref()
            .map(|plan| {
                plan.sites
                    .http_bindings
                    .iter()
                    .map(|(id, (name, port))| SiteBinding {
                        id: id.clone(),
                        name: name.clone(),
                        port: *port,
                        https: false,
                    })
                    .chain(plan.sites.tls.iter().map(|site| SiteBinding {
                        id: site.id.clone(),
                        name: site.name.clone(),
                        port: site.port,
                        https: true,
                    }))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn remove_retired_site_logs(&self, ids: &std::collections::BTreeSet<String>) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let _operation = lock(&self.operation)?;
        self.status()?;
        if lock(&self.runtime)?.as_ref().is_some_and(|runtime| {
            runtime
                .sites
                .http_bindings
                .keys()
                .any(|id| ids.contains(id))
                || runtime.sites.tls.iter().any(|site| ids.contains(&site.id))
        }) {
            return Err(Error::new(
                "inUse",
                "The service still owns a removed site's log",
            ));
        }
        let folder = self.owner.path.join("logs");
        if !folder.is_symlink() && !folder.try_exists()? {
            return Ok(());
        }
        let mut names = Vec::new();
        for id in ids {
            if id.is_empty()
                || id.len() > 64
                || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err(Error::new("sites", "Invalid Caddy log owner ID"));
            }
            names.push(format!("{id}.log"));
        }
        flyenv_core::files::remove_private_files(&self.owner.path, Path::new("logs"), &names)
    }

    fn start(&self, plan: Plan, intent: &mut ServiceAction) -> Result<ServiceStatus> {
        self.verified_bin(&plan.bin)?;
        let receipt = plan.directory.path().join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut pending_tls = plan.tls_probes.clone();
        if !pending_tls.is_empty() || plan.storage.ends_with("ssl") {
            tls::check_storage(&plan.storage)?;
        }
        let addresses = plan
            .addresses
            .iter()
            .copied()
            .filter(|address| !pending_tls.iter().any(|probe| probe.address == *address))
            .collect::<Vec<_>>();
        let probe = plan.probe.clone();
        self.check_log_destinations(&plan.logs)?;
        let (output, stdout, stderr) = match plan.policy {
            Some(policy) => {
                let (output, diagnostics) = super::output::Output::open(&self.owner.path, policy)?;
                (Some(output), diagnostics.try_clone()?, diagnostics)
            }
            None => {
                let streams = |kind| {
                    let name = frankenphp::startup_name(&plan.version, kind)?;
                    frankenphp::prepare_log(&self.owner.path, &name)?;
                    super::output::open_append(&self.owner.path, &name)
                };
                (None, streams("out")?, streams("error")?)
            }
        };
        let engine_pid = (self.engine == Engine::FrankenPhp || plan.addresses.is_empty())
            .then(|| plan.directory.path().join("engine.pid"));
        if let Some(file) = &engine_pid
            && file.try_exists()?
        {
            fs::remove_file(file)?;
        }
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(*intent)?;
            check_active()?;
            #[cfg(target_os = "linux")]
            let child = {
                use flyenv_platform::helper::low_port;
                let engine = match self.engine {
                    Engine::Caddy => low_port::Engine::Caddy,
                    Engine::FrankenPhp => low_port::Engine::FrankenPhp,
                };
                low_port::start(
                    engine,
                    plan.addresses.iter().map(|address| address.port()),
                    &plan.command(self, "run"),
                    &stdout,
                    &stderr,
                    &receipt,
                )?
            };
            #[cfg(not(target_os = "linux"))]
            let child =
                OwnedProcess::start_group(plan.command(self, "run"), stdout, stderr, &receipt)?;
            owner.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = intent {
                *generation = owner.observe(self.engine.label())?.generation;
            }
            owner.attach(child);
            *lock(&self.output)? = output;
            *lock(&self.runtime)? = Some(plan);
        }

        let started = Instant::now();
        let deadline = started + Duration::from_secs(6);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*intent)?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    state.error.unwrap_or_else(|| {
                        format!("{} exited before serving HTTP", self.engine.label())
                    }),
                ));
            }
            if (self.engine != Engine::FrankenPhp || started.elapsed() >= Duration::from_secs(2))
                && let Some(pid) = fs::read_to_string(&receipt)
                    .ok()
                    .and_then(|text| text.trim().parse::<u32>().ok())
                    .filter(|pid| *pid > 1)
                && engine_pid.as_ref().is_none_or(|file| {
                    fs::read_to_string(file)
                        .ok()
                        .and_then(|s| s.trim().parse::<u32>().ok())
                        == Some(pid)
                })
                && addresses.iter().all(|address| responds(*address, &probe))
            {
                pending_tls.retain(|tls_probe| !tls_probe.ready(&probe));
                if pending_tls.is_empty() {
                    let mut owner = lock(&self.service)?;
                    owner.require_intent(*intent)?;
                    if owner.observe(self.engine.label())?.state == Phase::Starting {
                        owner.ready(pid);
                        return Ok(owner.observe(self.engine.label())?);
                    }
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "start",
                    format!(
                        "{} did not answer the private site readiness request",
                        self.engine.label()
                    ),
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}

impl CheckProvider for CaddyModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        self.ensure_config()?;
        let plan = Plan::new(self, bin, &self.config_file("Caddyfile")?.text)?;
        Ok(plan
            .addresses
            .into_iter()
            .map(|address| address.to_string())
            .collect::<Vec<_>>()
            .join(", "))
    }
}

impl ServiceProvider for CaddyModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe(self.engine.label())?;
        let mut output = lock(&self.output)?;
        let problem = output
            .as_ref()
            .map(|writer| writer.failure())
            .transpose()?
            .flatten();
        if owner.has_child() {
            if let Some(error) = problem {
                if status.state != Phase::Stopping {
                    owner.request_stop(|_| {
                        Err(Error::new("platform", "This engine needs Unix supervision"))
                    })?;
                }
                status = owner.observe(self.engine.label())?;
                status.error = Some(format!("Caddy journal failed: {}", error.message));
            }
        } else {
            lock(&self.runtime)?.take();
            if let Some(mut writer) = output.take() {
                let failed = writer.finish().err().or(problem);
                drop(writer);
                if let Some(error) = failed {
                    owner.failed(format!("Caddy journal failed: {}", error.message));
                    status = owner.observe(self.engine.label())?;
                }
            }
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        self.control_bound(action, bin, false, None)
    }
}

impl CaddyModule {
    fn control_bound(
        &self,
        action: ServiceAction,
        bin: Option<&Path>,
        use_current: bool,
        watched: Option<[u8; 32]>,
    ) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| {
            Error::new(
                "selection",
                format!("Select an installed {}", self.engine.label()),
            )
        })?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _files = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                format!(
                    "A different {} installation is running",
                    self.engine.label()
                ),
            ));
        }
        if !use_current
            && !switching
            && action != ServiceAction::StartVersion
            && self.selected()? != bin
        {
            return Err(Error::new(
                "superseded",
                format!("{} installation selection changed", self.engine.label()),
            ));
        }
        if active
            && old.bin.as_deref() == Some(bin)
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        if watched.is_none() {
            let dir = self.vhosts()?;
            let parent = dir
                .parent()
                .ok_or_else(|| Error::new("ownership", "Missing vhost parent"))?;
            if parent.is_symlink() || dir.is_symlink() {
                return Err(Error::new("ownership", "Linked Caddy vhost directory"));
            }
            fs::create_dir_all(dir)?;
            if self.engine == Engine::FrankenPhp
                && self.owner.path.join("Caddyfile").try_exists()?
            {
                frankenphp::prepare_site_logs(self)?;
            }
            self.ensure_config()?;
        }
        let file = self.config_file("Caddyfile")?;
        if let Some(expected) = watched {
            use sha2::{Digest, Sha256};
            let mut runtime = lock(&self.runtime)?;
            let active = runtime
                .as_mut()
                .ok_or_else(|| Error::new("superseded", "Caddy stopped"))?;
            if active.pending != Some(expected)
                || <[u8; 32]>::from(Sha256::digest(&file.text)) != expected
            {
                return Err(Error::new("superseded", "Caddyfile changed during reload"));
            }
            // Only consume a stable revision once the operation and generation are ours.
            active.pending = None;
            active.observed = expected;
        }
        let plan = Plan::new(self, bin, &file.text)?;
        let current = lock(&self.runtime)?
            .as_ref()
            .map(|plan| plan.addresses.clone())
            .unwrap_or_default();
        // Adapt/validate check the exact config but do not bind. Reserve only
        // the new endpoints while the healthy previous instance is still up.
        let mut reservations = Vec::new();
        for address in plan.addresses.difference(&current) {
            match TcpListener::bind(address) {
                Ok(listener) => reservations.push(listener),
                #[cfg(target_os = "linux")]
                Err(e) if flyenv_platform::helper::low_port::denied(address.port(), &e) => continue,
                Err(err) => {
                    return Err(Error::new(
                        "listen",
                        format!("Cannot bind {address}: {err}"),
                    ));
                }
            }
        }
        let previous = if active {
            lock(&self.runtime)?.take()
        } else {
            None
        };
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservations);
        let mut intent = action;
        let destinations = plan
            .addresses
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let error = match self.start(plan, &mut intent) {
            Ok(state) => return Ok(state),
            Err(error) => Error::new(
                error.code,
                format!(
                    "{} {} on {destinations}: {}",
                    self.engine.label(),
                    bin.display(),
                    error.message
                ),
            ),
        };
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        if matches!(error.code, "superseded" | "closing") {
            return Err(error);
        }
        if let Some(previous) = previous {
            let previous_bin = previous.bin.display().to_string();
            match self.start(previous, &mut intent) {
                Ok(state) => {
                    return Err(Error::new(
                        error.code,
                        format!(
                            "{}. Restored {} (PID {}).",
                            error.message,
                            previous_bin,
                            state.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(restore) => {
                    if lock(&self.service)?.has_child() {
                        self.stop(ServiceAction::Stop)?;
                    }
                    if matches!(restore.code, "superseded" | "closing") {
                        return Err(restore);
                    }
                    let message = format!(
                        "{}. Restoring {} also failed: {}",
                        error.message, previous_bin, restore.message
                    );
                    lock(&self.service)?.failed(message.clone());
                    return Err(Error::new("recovery", message));
                }
            }
        }
        lock(&self.service)?.failed(error.message.clone());
        Err(error)
    }
}
