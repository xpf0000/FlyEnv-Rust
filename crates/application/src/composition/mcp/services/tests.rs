use super::*;
use flyenv_module_api::{
    download::{Progress, ReleaseInfo, TransferState},
    module::{InstallationProvider, ModuleManifest, ServiceProvider, VersionProvider},
    service::ServiceAction,
};
use flyenv_shared::lock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

#[derive(Default)]
struct Fake {
    flag: &'static str,
    scans: AtomicUsize,
    starts: AtomicUsize,
    installed: AtomicBool,
    owners: Mutex<Vec<ServiceStatus>>,
    before_bin_stop: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}
fn installation(version: &str) -> Installation {
    Installation {
        version: version.into(),
        bin: format!("/fixture/{version}").into(),
        install_dir: "/fixture".into(),
        source: "fixture".into(),
        in_path: false,
        in_environment: false,
        aliases: vec![],
        paths: BTreeMap::from([
            ("phpBin".into(), "/fixture/php".into()),
            ("private".into(), "/private".into()),
        ]),
        components: BTreeMap::from([("rootPassword".into(), "fake".into())]),
    }
}
fn status(v: &str, pid: u32) -> ServiceStatus {
    ServiceStatus {
        state: Phase::Running,
        generation: 3,
        pid: Some(pid),
        bin: Some(installation(v).bin),
        error: None,
    }
}
impl SoftwareModule for Fake {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            type_flag: self.flag,
            capabilities: &["installations", "service", "versions"],
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        Ok(vec![(
            format!("{}:{logs}", version.unwrap_or_default()),
            bin.unwrap_or(Path::new("/fixture/missing")).into(),
        )])
    }
}
impl InstallationProvider for Fake {
    fn scan(&self, _: &[PathBuf]) -> Result<Vec<Installation>> {
        self.scans.fetch_add(1, SeqCst);
        Ok(if self.installed.load(SeqCst) {
            vec![installation("8.4.1"), installation("8.3.3")]
        } else {
            vec![]
        })
    }
}
#[cfg(test)]
impl ServiceProvider for Fake {
    fn status(&self) -> Result<ServiceStatus> {
        Ok(lock(&self.owners)?.first().cloned().unwrap_or_default())
    }
    fn owned_statuses(&self) -> Result<Vec<ServiceStatus>> {
        Ok(lock(&self.owners)?.clone())
    }
    fn supports_upgrade_stop(&self) -> bool {
        self.before_bin_stop.lock().unwrap().is_none()
    }
    fn stop_for_upgrade(&self, bin: &Path, pid: u32, generation: u64) -> Result<()> {
        let mut rows = lock(&self.owners)?;
        if pid == 11 {
            return Err(Error::new("service", "owned stop failed"));
        }
        let index = rows
            .iter()
            .position(|r| {
                r.bin.as_deref() == Some(bin) && r.pid == Some(pid) && r.generation == generation
            })
            .ok_or_else(|| Error::new("superseded", "wrong owner"))?;
        rows.remove(index);
        Ok(())
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        if action == ServiceAction::Stop {
            // Model a provider that only compares the binary inside control().
            let pause = lock(&self.before_bin_stop)?.take().unwrap();
            pause();
            lock(&self.owners)?.retain(|owner| owner.bin.as_deref() != bin);
            return Ok(ServiceStatus::default());
        }
        assert!(matches!(
            action,
            ServiceAction::StartVersion | ServiceAction::Restart
        ));
        self.starts.fetch_add(1, SeqCst);
        let state = ServiceStatus {
            state: Phase::Running,
            generation: 4,
            pid: Some(21),
            bin: bin.map(PathBuf::from),
            error: None,
        };
        let mut owners = lock(&self.owners)?;
        if action == ServiceAction::Restart {
            owners.retain(|owner| owner.bin.as_deref() != bin);
        }
        owners.push(state.clone());
        Ok(state)
    }
}
#[cfg(test)]
impl VersionProvider for Fake {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        Ok(vec![ReleaseInfo {
            version: "8.4.1".into(),
            url: "https://example.invalid/archive".into(),
            installed: self.installed.load(SeqCst),
            managed: true,
            removal_identity: Some("private".into()),
        }])
    }
    fn install(&self, version: &str) -> Result<Progress> {
        assert_eq!(version, "8.4.1");
        assert!(!self.installed.swap(true, SeqCst));
        Ok(Progress {
            state: TransferState::Installed,
            version: version.into(),
            ..Default::default()
        })
    }
    fn progress(&self) -> Result<Progress> {
        unreachable!()
    }
    fn cancel(&self) -> Result<Progress> {
        unreachable!()
    }
    fn uninstall(&self, _: &str) -> Result<()> {
        unreachable!()
    }
}
fn fixture(flag: &'static str, installed: bool) -> Result<(Services, ModuleRegistry, Arc<Fake>)> {
    let fake = Arc::new(Fake {
        flag,
        installed: AtomicBool::new(installed),
        ..Default::default()
    });
    let mut registry = ModuleRegistry::default();
    let provider = fake.clone();
    registry.register(fake.manifest(), move || Ok(provider.clone()))?;
    let services = Services::new(
        PathBuf::new(),
        Arc::new(|bin, start| {
            assert!(bin.starts_with("/fixture"));
            start()
        }),
    );
    Ok((services, registry, fake))
}

#[test]
fn cold_factories_stay_cold_and_empty_results_are_hits() -> Result<()> {
    let (s, mut r, f) = fixture("php", false)?;
    r.register(
        ModuleManifest {
            type_flag: "apache",
            capabilities: &[],
        },
        || panic!("unexpected factory"),
    )?;
    for args in [json!({}), json!({"flags":[]})] {
        assert_eq!(s.invoke(&r, "list_services", &args, true)?, json!({}));
    }
    assert!(
        s.invoke(
            &r,
            "list_services",
            &json!({"flags":["php","invalid"]}),
            true
        )
        .is_err()
    );
    assert_eq!(f.scans.load(SeqCst), 0);
    for args in [
        json!({"flags":["php","php"]}),
        json!({"flags":["php"]}),
        json!({}),
    ] {
        assert_eq!(
            s.invoke(&r, "list_services", &args, true)?["php"]["versions"],
            json!([])
        );
    }
    r.invalidate_lists()?;
    assert_eq!(s.invoke(&r, "list_services", &json!({}), true)?, json!({}));
    assert_eq!(f.scans.load(SeqCst), 1);
    Ok(())
}
#[test]
fn owned_bin_drives_status_and_managed_file_choice() -> Result<()> {
    let (s, r, f) = fixture("php", true)?;
    lock(&f.owners)?.push(status("8.3.3", 12));
    let args = json!({"flag":["php","unrelated"]});
    let result = s.invoke(&r, "service_status", &args, true)?;
    assert_eq!(result["installed"], 2);
    assert_eq!(result["runningVersions"], json!(["8.3.3"]));
    assert_eq!(result["versions"][0]["num"], 84);
    assert_eq!(result["versions"][0]["run"], false);
    assert_eq!(result["versions"][1]["run"], true);
    assert!(!result.to_string().contains("private"));
    assert!(!result.to_string().contains("rootPassword"));
    assert_eq!(
        s.invoke(&r, "service_status", &args, false)?["versions"][0]["rootPassword"],
        "fake"
    );
    assert_eq!(
        s.invoke(&r, "list_log_files", &json!({"flag":"php"}), true)?[0]["name"],
        "8.3.3:true"
    );
    assert_eq!(
        s.invoke(
            &r,
            "list_config_files",
            &json!({"flag":"php","version":"7.4"}),
            true
        )?[0]["name"],
        "7.4:false"
    );
    assert!(
        s.invoke(
            &r,
            "list_config_files",
            &json!({"flag":"php","version":"../x"}),
            true
        )
        .is_err()
    );
    Ok(())
}
#[test]
fn php_instances_are_independent_and_failed_stops_remain_owned() -> Result<()> {
    let (s, r, f) = fixture("php", true)?;
    lock(&f.owners)?.push(status("8.3.3", 11));
    let args = json!({"flag":"php"});
    assert_eq!(s.invoke(&r, "start_service", &args, true)?, "php started");
    assert_eq!(
        s.invoke(&r, "restart_service", &args, true)?,
        "php restarted"
    );
    assert_eq!(lock(&f.owners)?.len(), 2);
    assert_eq!(
        s.invoke(&r, "stop_service", &args, true)?,
        json!({"flag":"php","stopped":["8.4.1"],"failed":["8.3.3"]})
    );
    assert_eq!(f.status()?.pid, Some(11));
    Ok(())
}
#[test]
fn failed_switch_or_package_gate_prevents_start() -> Result<()> {
    let (mut s, r, f) = fixture("mysql", true)?;
    lock(&f.owners)?.push(status("8.3.3", 11));
    let args = json!({"flag":"mysql","version":"8.4.1"});
    assert!(s.invoke(&r, "start_service", &args, true).is_err());
    assert_eq!(f.status()?.pid, Some(11));
    s.gate = Arc::new(|_, _| Err(Error::new("busy", "package operation")));
    lock(&f.owners)?[0].pid = Some(12);
    assert!(s.invoke(&r, "restart_service", &args, true).is_err());
    assert_eq!(f.status()?.pid, Some(12));
    assert_eq!(f.starts.load(SeqCst), 0);
    Ok(())
}
#[test]
fn provider_install_uses_exact_release_refreshes_and_never_starts() -> Result<()> {
    let (s, r, f) = fixture("php", false)?;
    let args = json!({"flag":"php","version":"8.4.1"});
    let online = s.invoke(&r, "list_online_versions", &args, true)?;
    assert!(online[0].get("removalIdentity").is_none());
    assert!(
        s.invoke(
            &r,
            "install_service",
            &json!({"flag":"php","version":"8.4","url":"file:///unexpected"}),
            true
        )
        .is_err()
    );
    assert!(!f.installed.load(SeqCst));
    assert!(s.invoke(&r, "start_service", &args, true).is_err());
    for _ in 0..2 {
        let result = s.invoke(&r, "install_service", &args, true)?;
        assert_eq!(result["installed"], "8.4.1");
        assert_eq!(result["versions"][0]["version"], "8.4.1");
    }
    assert_eq!(f.starts.load(SeqCst), 0);
    Ok(())
}

#[test]
fn single_switch_leaves_an_independent_group_using_same_executable() -> Result<()> {
    let (s, r, f) = fixture("mysql", true)?;
    lock(&f.owners)?.extend([status("8.3.3", 12), status("8.3.3", 11)]);
    let args = json!({"flag":"mysql","version":"8.4.1"});
    assert_eq!(s.invoke(&r, "start_service", &args, true)?, "mysql started");
    let owners = lock(&f.owners)?;
    assert_eq!(owners.len(), 2);
    assert_eq!(owners[0].pid, Some(11));
    assert_eq!(owners[1].pid, Some(21));
    Ok(())
}

#[test]
fn desktop_same_bin_restart_cannot_replace_a_pending_mcp_stop() -> Result<()> {
    use std::{sync::mpsc, thread, time::Duration};
    let timeout = Duration::from_secs(5);
    for (operation, version) in [
        ("stop_service", None),
        ("stop_service", Some("8.4.1")),
        ("restart_service", Some("8.4.1")),
    ] {
        let (services, mut registry, fake) = fixture("memcached", true)?;
        let other = Arc::new(Fake {
            flag: "mailpit",
            ..Default::default()
        });
        registry.register(other.manifest(), move || Ok(other.clone()))?;
        let tmp = tempfile::tempdir()?;
        let app = crate::AppContext::with_registry(tmp.path().to_owned(), registry);
        lock(&fake.owners)?.push(status("8.4.1", 12));
        let (entered, stopping) = mpsc::channel();
        let (resume, wait) = mpsc::channel();
        *lock(&fake.before_bin_stop)? = Some(Box::new(move || {
            entered.send(()).unwrap();
            wait.recv_timeout(timeout).unwrap();
        }));
        thread::scope(|scope| -> Result<()> {
            let action = scope.spawn(|| {
                services.invoke(
                    &app.modules,
                    operation,
                    &json!({"flag":"memcached","version":version}),
                    true,
                )
            });
            stopping.recv_timeout(timeout).unwrap();
            let (sent, started) = mpsc::channel();
            let (tx, done) = mpsc::channel();
            let gui = &app;
            scope.spawn(move || {
                sent.send(()).unwrap();
                tx.send(gui.request("memcached.restart", r#"{"bin":"/fixture/8.4.1"}"#))
                    .unwrap();
            });
            started.recv_timeout(timeout).unwrap();
            // An unrelated provider still runs while the same-bin restart waits.
            app.request("mailpit.startVersion", r#"{"bin":"/fixture/8.4.1"}"#)?;
            let early = done.recv_timeout(Duration::from_millis(100));
            resume.send(()).unwrap();
            assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
            action.join().unwrap()?;
            done.recv_timeout(timeout).unwrap()?;
            Ok(())
        })?;
        let current = fake.status()?;
        assert_eq!((current.pid, current.generation), (Some(21), 4));
        assert_eq!(lock(&fake.owners)?.len(), 1);
        app.shutdown()?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[path = "roadrunner_tests.rs"]
mod roadrunner;
