use super::*;
use flyenv_module_api::service::Phase;
use std::sync::atomic::{AtomicUsize, Ordering};
struct TestPeer {
    calls: Arc<AtomicUsize>,
    failure: Option<&'static str>,
}
#[cfg(test)]
impl helper::Helper for TestPeer {
    fn start(&self, bin: &Path, config: &str, users: &str) -> Result<u32> {
        assert!(bin.ends_with("pure-ftpd"));
        assert!(config.contains("PureDB"));
        assert!(users.is_empty());
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(code) = self.failure {
            Err(Error::new(code, "failed start"))
        } else {
            Ok(99999)
        }
    }
    fn stop(&self) -> Result<Option<u32>> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 1 {
            return Err(Error::new("helperUnavailable", "offline"));
        }
        Ok(Some(99999))
    }
    fn refresh(&self, _: &str) -> Result<()> {
        panic!("unexpected refresh")
    }
}
fn fixture(root: &Path) -> Result<PureFtpd> {
    PureFtpd::new(
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
    )
}
#[test]
fn managed_files_lists_only_module_paths_without_initialization() -> Result<()> {
    let home = tempfile::tempdir()?;
    let module = fixture(home.path())?;
    let dir = &module.owner.path;
    let configs = module.managed_files(None, None, false)?;
    assert_eq!(
        configs,
        vec![
            ("pure-ftpd.conf".to_string(), dir.join("pure-ftpd.conf")),
            (
                "pure-ftpd.conf.default".to_string(),
                dir.join("pure-ftpd.conf.default")
            )
        ]
    );
    assert!(configs.iter().all(|(_, path)| !path.exists()));
    assert!(module.managed_files(None, None, true)?.is_empty());
    assert!(module.managed_files(Some("1.0"), None, true)?.is_empty());
    Ok(())
}

#[test]
fn private_config_keeps_default_and_rejects_superseded_revision() -> Result<()> {
    let home = tempfile::tempdir()?;
    let module = fixture(home.path())?;
    let initial = module.read()?;
    assert!(!initial.text.contains("##DIR##"));
    assert!(
        initial
            .text
            .contains(&module.owner.path.join("pureftpd.pdb").display().to_string())
    );
    assert_eq!(module.port()?, 21);
    let edit = "Bind 127.0.0.1,2211\n";
    module.save(edit, &initial.revision)?;
    assert_eq!(module.port()?, 2211);
    assert!(module.save("stale", &initial.revision).is_err());
    assert_eq!(module.default_text()?, Some(initial.text));
    assert_eq!(module.read()?.text, edit);
    Ok(())
}
#[test]
fn probe_does_not_execute_and_observes_replacement() -> Result<()> {
    let home = tempfile::tempdir()?;
    let module = fixture(home.path())?;
    let root = home.path().canonicalize()?.join("fixture");
    fs::create_dir(&root)?;
    let bin = root.join("pure-ftpd");
    let sentinel = home.path().join("executed");
    fs::write(
        &bin,
        format!(
            "#!/bin/sh\ntouch '{}'\n#Software: Pure-FTPd 1.0.52\n",
            sentinel.display()
        ),
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let dirs = [root];
    let scanned = module.scan_report_in_batch(&dirs, &Default::default())?;
    assert!(
        scanned
            .items
            .iter()
            .any(|v| v.bin == bin && v.version == "1.0.52")
    );
    assert!(!sentinel.exists());
    fs::write(&bin, b"missing")?;
    assert!(module.verify(&bin).is_err());
    let again = module.scan_report_in_batch(&dirs, &Default::default())?;
    assert!(again.issues.iter().any(|v| v.bin == bin));
    assert!(!sentinel.exists());
    Ok(())
}
#[test]
fn stop_failure_retains_owner_and_ambiguous_start_never_implicitly_replays() -> Result<()> {
    for failure in [
        Some("helperUncertain"),
        Some("helperRejected"),
        Some("helperConflict"),
        Some("helperInput"),
        None,
    ] {
        let lost = failure.is_some();
        let home = tempfile::tempdir()?;
        let mut module = fixture(home.path())?;
        let root = home.path().canonicalize()?.join("fixture");
        fs::create_dir(&root)?;
        let bin = root.join("pure-ftpd");
        fs::write(&bin, b"test")?;
        lock(&module.verified)?.insert(
            bin.clone(),
            discovery::Installed {
                version: "1.0.52".into(),
                install_dir: root.clone(),
                fingerprint: Fingerprint::read(&bin)?,
            },
        );
        let calls = Arc::new(AtomicUsize::default());
        module.helper = Box::new(TestPeer {
            calls: calls.clone(),
            failure,
        });
        module.inspect_job = || {
            Ok(Some(service::Job {
                pid: Some(76543),
                program: "/other".into(),
            }))
        };
        assert!(
            module
                .control(ServiceAction::StartVersion, Some(&bin))
                .is_err()
        );
        assert_eq!(
            module
                .update(&bin, |_, _| panic!("must not write"))
                .unwrap_err()
                .code,
            "superseded"
        );
        assert!(!module.owner.path.join("pureftpd.json").exists());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        module.inspect_job = || Ok(None);
        let result = module.control(ServiceAction::StartVersion, Some(&bin));
        if matches!(failure, Some("helperConflict" | "helperInput")) {
            assert!(result.is_err());
            module.shutdown()?;
            assert_eq!(calls.load(Ordering::SeqCst), 1);
            continue;
        }
        if lost {
            assert!(result.is_err());
            assert!(
                module
                    .control(ServiceAction::StartVersion, Some(&bin))
                    .is_err()
            );
        } else {
            assert_eq!(result?.pid, Some(99999));
            let replacement = root.join("other/pure-ftpd");
            fs::create_dir_all(replacement.parent().unwrap())?;
            fs::write(&replacement, b"other")?;
            lock(&module.verified)?.insert(
                replacement.clone(),
                discovery::Installed {
                    version: "1.0.53".into(),
                    install_dir: root.join("other"),
                    fingerprint: Fingerprint::read(&replacement)?,
                },
            );
            assert_eq!(
                module
                    .control(ServiceAction::Start, Some(&replacement))
                    .unwrap_err()
                    .code,
                "superseded"
            );
            fs::write(&bin, b"new installation")?;
            lock(&module.verified)?.get_mut(&bin).unwrap().fingerprint = Fingerprint::read(&bin)?;
            assert!(module.control(ServiceAction::Restart, Some(&bin)).is_err());
            assert!(module.account_guard(&bin).is_err());
            assert!(
                module
                    .control(ServiceAction::Restart, Some(Path::new("/other")))
                    .is_err()
            );
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        module.inspect_job = || {
            Ok(Some(service::Job {
                pid: Some(76543),
                program: "/other".into(),
            }))
        };
        assert!(module.shutdown().is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        module.inspect_job = || Ok(None);
        assert!(module.shutdown().is_err());
        let pending = module.status()?;
        assert_eq!(pending.state, Phase::Stopping);
        assert_eq!(pending.pid, (!lost).then_some(99999));
        module.shutdown()?;
        let last = module.status()?;
        assert_eq!(last.state, Phase::Stopped);
        assert!(last.pid.is_none());
        module.shutdown()?;
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }
    Ok(())
}

#[test]
fn saving_an_account_only_offers_installation_for_a_confirmed_missing_helper() {
    for (cause, code) in [
        ("helperUnavailable", "helperUnavailable"),
        ("helperUncertain", "ftpRefresh"),
        ("helperRejected", "ftpRefresh"),
        ("superseded", "ftpRefresh"),
        ("directory", "ftpRefresh"),
    ] {
        let error = refresh_failure(Error::new(cause, "private input"));
        assert_eq!(error.code, code);
        assert!(error.message.contains("saved locally"));
        assert!(!error.message.contains("private input"));
    }
}
