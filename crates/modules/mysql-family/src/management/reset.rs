use super::*;
use std::{thread, time::Instant};
impl Session<'_> {
    // Password recovery must work even if the saved administrator password is
    // incorrect. No grant bypass, TCP listener, or persistent init file.
    pub(super) fn reset(
        &mut self,
        user: String,
        password: String,
        generation: u64,
    ) -> Result<bool> {
        let statement = alter(&user, &password)?;
        let module = self.module;
        module.stop(ServiceAction::RestartSaved { generation })?;
        let outcome = self
            .maintenance(&user, &password, &statement)
            .and_then(|()| {
                self.settings.passwords.insert(user, password);
                self.save().map_err(|e| {
                    Error::new(
                        "save",
                        format!("Password changed but settings not saved: {e}"),
                    )
                })
            });
        let restart = module.runtime(
            ServiceAction::StartVersion,
            &self.doc.bin,
            &self.doc.target.kind,
        );
        if let Err(e) = restart {
            if lock(&module.service)?.has_child() {
                module.stop(ServiceAction::Stop)?;
            }
            let detail = match outcome {
                Ok(_) => "Password changed".into(),
                Err(error) => error.to_string(),
            };
            return Err(Error::new(
                "restart",
                format!("{detail}. Restart failed: {e}"),
            ));
        }
        outcome
    }
    fn maintenance(&mut self, user: &str, password: &str, statement: &str) -> Result<()> {
        let module = self.module;
        let _files = lock(&module.files)?;
        let doc = module.documents(&self.doc.bin)?;
        if doc.target.kind != self.doc.target.kind {
            return Err(Error::new("superseded", "SQL target changed"));
        }
        self.doc.target.socket.clone_from(&doc.target.socket);
        module.ensure_cold(&doc)?;
        module.prepare(&doc)?;
        let stage = tempfile::tempdir_in(module.sockets.path())?;
        let pid = doc.data.join(".flyenv-server.pid");
        let receipt = stage.path().join("child.pid");
        let log = NamedTempFile::new_in(stage.path())?;
        let mut sql = NamedTempFile::new_in(stage.path())?;
        writeln!(sql, "{statement}")?;
        let mut args = module.server_args(&doc, &doc.data, log.path(), &pid, None);
        args.extend([
            "--skip-networking".into(),
            "--skip-log-bin".into(),
            format!("--init-file={}", sql.path().display()).into(),
        ]);
        let mut child = module.launch(&doc, &args, &doc.data, log.reopen()?, &receipt)?;
        let result = (|| {
            let until = Instant::now() + Duration::from_secs(25);
            loop {
                check_active()?;
                if child.try_wait()?.is_some() {
                    return Err(Error::new("reset", "MySQL maintenance exited"));
                }
                if module.probe(&doc, &doc.data, &receipt, &pid, 0)?.is_some() {
                    self.query(user, password, "SELECT 1;")?;
                    return Ok(());
                }
                if Instant::now() > until {
                    return Err(Error::new("timeout", "MySQL maintenance timeout"));
                }
                thread::sleep(Duration::from_millis(70));
            }
        })();
        if child.try_wait()?.is_none() {
            child.request_stop(|| Err(Error::new("platform", "Unix SQL supervision required")))?;
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                if let Some(exit) = child.try_wait()? {
                    if !exit.success() {
                        return Err(Error::new("reset", "Maintenance shutdown failed"));
                    }
                    break;
                }
                if Instant::now() > deadline {
                    return Err(Error::new("timeout", "Maintenance shutdown timeout"));
                }
                thread::sleep(Duration::from_millis(40));
            }
        }
        result
    }
}
