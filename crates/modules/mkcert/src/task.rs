use super::{
    MkCertModule, Site,
    batch::{self, Batch, Outcome, Target},
};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};
use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf};

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Install,
    Generate,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Plan {
    mode: Mode,
    bin: PathBuf,
    targets: Vec<Selection>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    revision: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Start {
    ticket: u64,
    confirmed: bool,
    cols: u16,
    rows: u16,
    resume_only: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Finish {
    id: u64,
    cancel: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Session {
    id: u64,
}

#[derive(Default)]
pub(super) struct Tasks {
    next: u64,
    pending: Option<Pending>,
    current: Option<Task>,
    receipt: Option<(u64, Vec<Outcome>)>,
}
struct Pending {
    ticket: u64,
    plan: Plan,
    program: Program,
    sites: Vec<Site>,
    failures: Vec<Outcome>,
    batch: Option<Batch>,
}
struct Task {
    id: u64,
    ticket: u64,
    lease: Option<super::provider::Lease>,
    failures: Vec<Outcome>,
    sites: Vec<Site>,
    batch: Option<Batch>,
    results: Option<Vec<Outcome>>,
}

fn terminal(message: String) -> Error {
    Error::new("terminal", message)
}
fn missing() -> Error {
    terminal("terminal.session_missing".into())
}
fn busy() -> Error {
    Error::new("busy", "Finish the current mkcert task first")
}

impl Tasks {
    pub(super) fn prepare(&mut self, module: &MkCertModule, plan: Plan) -> Result<u64> {
        if self.current.is_some() {
            return Err(busy());
        }
        // A later proposal retires any unclaimed ticket, including a lost prepare reply.
        self.pending = None;
        let bin = module.provider.verified_bin(&plan.bin)?;
        let mut sites = Vec::new();
        let mut failures = Vec::new();
        let (program, batch) = match plan.mode {
            Mode::Install if plan.targets.is_empty() => (
                Program::Executable {
                    path: bin,
                    args: vec!["-install".into()],
                },
                None,
            ),
            Mode::Generate if !plan.targets.is_empty() => {
                let ca = module.ca_root(&bin)?;
                let mut available: HashMap<_, _> = (module.load)()?
                    .into_iter()
                    .map(|site| (site.id.clone(), site))
                    .collect();
                for selected in &plan.targets {
                    let Some(site) = available
                        .remove(&selected.id)
                        .filter(|site| site.revision == selected.revision)
                    else {
                        failures.push(Outcome::failed(
                            selected.id.clone(),
                            "Site changed or disappeared. Refresh and retry.",
                        ));
                        continue;
                    };
                    let reserved = |path: &std::path::Path| {
                        let lower = path.to_string_lossy().to_lowercase();
                        let within = |base: &std::path::Path| {
                            std::path::Path::new(&lower)
                                .starts_with(base.to_string_lossy().to_lowercase())
                        };
                        within(&ca)
                            || (within(&module.root)
                                && !within(&module.root.join("CA").join(&site.id)))
                    };
                    if reserved(&site.cert) || reserved(&site.key) {
                        failures.push(Outcome::failed(
                            site.id,
                            "Protected certificate destination",
                        ));
                        continue;
                    }
                    sites.push(site);
                }
                let batch = batch::prepare(
                    &bin,
                    sites
                        .iter()
                        .map(|site| Target {
                            id: site.id.clone(),
                            domains: site.domains.clone(),
                            cert: site.cert.clone(),
                            key: site.key.clone(),
                        })
                        .collect(),
                );
                (
                    Program::Executable {
                        path: "/bin/sh".into(),
                        args: vec!["-c".into(), batch.script()],
                    },
                    Some(batch),
                )
            }
            _ => return Err(Error::new("site", "Invalid mkcert targets")),
        };
        self.next = self
            .next
            .checked_add(1)
            .filter(|id| *id <= flyenv_shared::wire::MAX_INTEGER)
            .ok_or_else(busy)?;
        self.pending = Some(Pending {
            ticket: self.next,
            plan,
            sites,
            failures,
            program,
            batch,
        });
        Ok(self.next)
    }

    pub(super) fn discard(&mut self, session: Session) -> Result<bool> {
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.ticket == session.id)
        {
            self.pending = None;
        }
        Ok(true)
    }

    pub(super) fn open(&mut self, module: &MkCertModule, request: Start) -> Result<Opened> {
        let options = SessionOptions {
            namespace: Some("mkcert".into()),
            key: "mkcert-task".into(),
            cols: request.cols,
            rows: request.rows,
            mode: if request.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let owner = "mkcert";
        if let Some(active) = &self.current {
            if active.ticket != request.ticket || active.results.is_some() {
                return Err(busy());
            }
            return module
                .terminals
                .existing(&options, owner)
                .map_err(terminal)?
                .filter(|opened| opened.id == active.id)
                .ok_or_else(missing);
        }
        if request.resume_only {
            return Err(missing());
        }
        if !request.confirmed {
            return Err(Error::new("confirmation", "Explicit confirmation required"));
        }
        if !self
            .pending
            .as_ref()
            .is_some_and(|p| p.ticket == request.ticket)
        {
            return Err(missing());
        }
        let Pending {
            ticket,
            plan,
            sites,
            failures,
            program,
            batch,
        } = self.pending.take().ok_or_else(missing)?;
        let lease = module.provider.lease(&plan.bin)?;
        let opened = module
            .terminals
            .open_managed(
                options,
                owner,
                CommandSpec {
                    program,
                    cwd: Some(module.root.clone()),
                    env: Default::default(),
                },
                || {
                    module
                        .provider
                        .verified_bin(&plan.bin)
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                },
            )
            .map_err(terminal)?;
        self.current = Some(Task {
            id: opened.id,
            ticket,
            lease: Some(lease),
            failures,
            sites,
            batch,
            results: None,
        });
        Ok(opened)
    }

    pub(super) fn finish(
        &mut self,
        module: &MkCertModule,
        request: Finish,
    ) -> Result<Vec<Outcome>> {
        let task = self
            .current
            .as_mut()
            .filter(|task| task.id == request.id)
            .ok_or_else(missing)?;
        if let Some(results) = &task.results {
            return Ok(results.clone());
        }
        let error = match module.terminals.running(task.id).map_err(terminal)? {
            Some(true) if !request.cancel => return Err(busy()),
            None => Some("terminal.session_missing".into()),
            Some(_) => {
                let output = module.terminals.close(task.id).map_err(terminal)?;
                if request.cancel || output.canceled {
                    Some("terminal.canceled".into())
                } else {
                    output.error.or(output.signal).or_else(|| {
                        output
                            .code
                            .filter(|code| *code != 0)
                            .map(|code| format!("mkcert exit {code}"))
                    })
                }
            }
        };
        task.lease = None;
        let mut results = task
            .batch
            .take()
            .map(|batch| batch.finish(error.as_deref()))
            .unwrap_or_default();
        results.append(&mut task.failures);
        task.results = Some(results.clone());
        Ok(results)
    }

    pub(super) fn confirm(
        &mut self,
        module: &MkCertModule,
        request: Session,
    ) -> Result<Vec<Outcome>> {
        if let Some((_, results)) = self.receipt.as_ref().filter(|(id, _)| *id == request.id) {
            return Ok(results.clone());
        }
        let task = self
            .current
            .as_ref()
            .filter(|task| task.id == request.id)
            .ok_or_else(missing)?;
        let mut results = task.results.clone().ok_or_else(busy)?;
        for (site, outcome) in task.sites.iter().zip(&mut results) {
            if outcome.ok
                && let Err(error) = outcome
                    .check_published()
                    .and_then(|()| (module.enable)(site))
            {
                outcome.error = Some(format!("HTTPS: {error}"));
            }
        }
        self.receipt = Some((task.id, results.clone()));
        self.current = None;
        Ok(results)
    }

    pub(super) fn shutdown(&mut self, module: &MkCertModule) -> Result<()> {
        self.pending = None;
        if let Some(task) = &self.current {
            self.finish(
                module,
                Finish {
                    id: task.id,
                    cancel: true,
                },
            )?;
            self.current = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_module_api::module::InstallationProvider;
    use flyenv_platform::version_cache::VersionCache;
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        sync::Arc,
        time::{Duration, Instant},
    };

    fn start(ticket: u64, resume_only: bool) -> Start {
        Start {
            ticket,
            resume_only,
            confirmed: !resume_only,
            cols: 80,
            rows: 24,
        }
    }

    #[test]
    fn no_launch_after_discard_and_reconnect_is_idempotent() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let dir = root.join("runtime");
        fs::create_dir(&dir).unwrap();
        let bin = dir.join("mkcert");
        fs::write(
            &bin,
            r#"#!/bin/sh
case "$1" in
  --version) echo v1.4.4 ;;
  -CAROOT) echo "$PWD/authority" ;;
  -install) echo test >> marker; sleep 30 ;;
  *) exit 2 ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let module = MkCertModule::new(
            &root,
            Arc::new(VersionCache::new(root.join("cache"))),
            Arc::default(),
            Arc::default(),
            Arc::new(|| Ok(vec![])),
            Arc::new(|_| panic!("Failed site must not be enabled")),
        )
        .unwrap();
        module.provider.scan(&[dir]).unwrap();
        let mut tasks = Tasks::default();
        let install = || Plan {
            mode: Mode::Install,
            bin: bin.clone(),
            targets: vec![],
        };
        let ticket = tasks.prepare(&module, install()).unwrap();
        tasks.discard(Session { id: ticket }).unwrap();
        assert!(tasks.open(&module, start(ticket, false)).is_err());
        let next = tasks.prepare(&module, install()).unwrap();
        assert!(tasks.open(&module, start(ticket, false)).is_err());
        assert!(tasks.open(&module, start(next, true)).is_err());
        assert!(
            tasks
                .open(
                    &module,
                    Start {
                        confirmed: false,
                        ..start(next, false)
                    }
                )
                .is_err()
        );
        let marker = root.join("marker");
        assert!(!marker.exists());
        let id = tasks.open(&module, start(next, false)).unwrap().id;
        let until = Instant::now() + Duration::from_secs(5);
        while !marker.exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(tasks.open(&module, start(next, true)).unwrap().id, id);
        assert!(tasks.prepare(&module, install()).is_err());
        assert!(tasks.finish(&module, Finish { id, cancel: false }).is_err());
        for _ in 0..2 {
            tasks.finish(&module, Finish { id, cancel: true }).unwrap();
        }
        for _ in 0..2 {
            tasks.confirm(&module, Session { id }).unwrap();
        }
        assert_eq!(fs::read_to_string(marker).unwrap(), "test\n");
        assert!(module.terminals.running(id).unwrap().is_none());
        let ticket = tasks
            .prepare(
                &module,
                Plan {
                    mode: Mode::Generate,
                    bin,
                    targets: vec![Selection {
                        id: "gone".into(),
                        revision: "1".into(),
                    }],
                },
            )
            .unwrap();
        let id = tasks.open(&module, start(ticket, false)).unwrap().id;
        let rows = tasks.finish(&module, Finish { id, cancel: true }).unwrap();
        assert_eq!(rows[0].id, "gone");
        assert!(!rows[0].ok);
        tasks.confirm(&module, Session { id }).unwrap();
    }
}
