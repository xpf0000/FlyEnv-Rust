//! Application-owned offline entitlement. Only status crosses the read bridge.
mod machine;
mod verify;

use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

const DIRECTORY: &str = "license";
const RECORD: &str = "offline.json";
pub(crate) const MAX_ACTIVATION_BODY: usize = 25_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Inactive,
    Active,
    Invalid,
    IdentityUnavailable,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Record {
    code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Activation {
    pub(crate) code: String,
}

pub(crate) struct Authority {
    root: PathBuf,
    owner: Mutex<Option<ManagedDirectory>>,
    identity: OnceLock<String>,
    machine: fn() -> Option<String>,
    verify: fn(&str, &str) -> bool,
}

impl Authority {
    pub(crate) fn new(root: &Path) -> Self {
        Self::with_verifier(root, machine::fingerprint, verify::matches_offline_code)
    }

    fn with_verifier(
        root: &Path,
        machine: fn() -> Option<String>,
        verify: fn(&str, &str) -> bool,
    ) -> Self {
        Self {
            root: root.to_owned(),
            owner: Mutex::new(None),
            identity: OnceLock::new(),
            machine,
            verify,
        }
    }

    pub(crate) fn status(&self) -> Result<Status> {
        let mut owner = lock(&self.owner)?;
        let path = self.root.join(DIRECTORY);
        if owner.is_none() && !path.is_symlink() && !path.try_exists()? {
            return Ok(Status::Inactive);
        }
        let path = self.record_path(&mut owner)?;
        let Some(path) = path else {
            return Ok(Status::Inactive);
        };
        let mut bytes = Vec::new();
        File::open(path)?.take(8193).read_to_end(&mut bytes)?;
        if bytes.len() > 8192 {
            return Ok(Status::Invalid);
        }
        let Ok(record) = serde_json::from_slice::<Record>(&bytes) else {
            return Ok(Status::Invalid);
        };
        Ok(self.evaluate(&record.code))
    }

    pub(crate) fn active(&self) -> bool {
        matches!(self.status(), Ok(Status::Active))
    }

    pub(crate) fn activate(&self, activation: Activation) -> Result<Status> {
        let status = self.evaluate(&activation.code);
        if status != Status::Active {
            return Ok(status);
        }
        let mut owner = lock(&self.owner)?;
        self.record_path(&mut owner)?;
        let directory = owner.as_ref().expect("record_path obtains the directory");
        preferences::write(
            &directory.path,
            RECORD,
            Record {
                code: activation.code,
            },
        )
        .map_err(|_| Error::new("licenseStore", "Could not save the offline license"))?;
        Ok(status)
    }

    fn evaluate(&self, code: &str) -> Status {
        if code.trim().is_empty() {
            return Status::Inactive;
        }
        if code.len() > 4096 {
            return Status::Invalid;
        }
        if self.identity.get().is_none()
            && let Some(id) = (self.machine)()
        {
            let _ = self.identity.set(id);
        }
        match self.identity.get() {
            Some(id) if (self.verify)(code, id) => Status::Active,
            Some(_) => Status::Invalid,
            None => Status::IdentityUnavailable,
        }
    }

    fn record_path(&self, owner: &mut Option<ManagedDirectory>) -> Result<Option<PathBuf>> {
        if owner.is_none() {
            let directory = ManagedDirectory::open(&self.root, DIRECTORY)?;
            directory.mark_initialized()?;
            *owner = Some(directory);
        }
        let directory = owner.as_ref().expect("initialized directory");
        if directory.path.canonicalize()? != directory.path {
            return Err(Error::new("licenseStore", "Offline license folder moved"));
        }
        let path = directory.path.join(RECORD);
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(None);
        }
        flyenv_core::files::checked_private_file(&path, &directory.path).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AppContext;
    use serde_json::{Value, json};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    const PROOF: &str = include_str!("../../tests/fixtures/license/synthetic-code.txt");
    static IDENTITY_READS: AtomicUsize = AtomicUsize::new(0);

    fn mock_machine() -> Option<String> {
        IDENTITY_READS.fetch_add(1, Ordering::Relaxed);
        Some("test-machine-only".into())
    }

    fn call(app: &AppContext, route: &str, body: Value) -> Result<Value> {
        let encoded = app.request(route, &body.to_string())?;
        Ok(serde_json::from_str(&encoded).unwrap())
    }

    #[test]
    fn only_verified_persisted_codes_authorize_additional_cron_jobs_and_groups() {
        let root = tempfile::tempdir().unwrap();
        let authority = || {
            Arc::new(Authority::with_verifier(
                root.path(),
                mock_machine,
                verify::synthetic,
            ))
        };
        let app = AppContext::open_with_license(root.path().to_owned(), authority()).unwrap();
        assert_eq!(
            call(&app, "settings.licenseStatus", json!({})).unwrap(),
            "inactive"
        );
        assert_eq!(IDENTITY_READS.load(Ordering::Relaxed), 0);
        assert!(!root.path().join(DIRECTORY).exists());
        assert!(call(&app, "settings.licenseStatus", json!({"active": true})).is_err());
        let groups = call(&app, "startup-group.ext.groups", json!({})).unwrap();
        let jobs = call(&app, "cron.ext.jobs", json!({})).unwrap();
        let group_args = |data: &Value, name: &str| {
            json!({
                "revision": data["revision"], "draft": {"name": name, "items": []}
            })
        };
        let job_args = |data: &Value, name: &str| {
            json!({
                "revision": data["revision"],
                "draft": {"name":name,"command":"echo private","schedule":"* * * * *","enabled":false}
            })
        };
        let groups = call(
            &app,
            "startup-group.ext.saveGroup",
            group_args(&groups, "First"),
        )
        .unwrap();
        let jobs = call(&app, "cron.ext.saveJob", job_args(&jobs, "First")).unwrap();
        assert_eq!(
            call(
                &app,
                "startup-group.ext.saveGroup",
                group_args(&groups, "Second")
            )
            .unwrap_err()
            .code,
            "license"
        );
        assert_eq!(
            call(&app, "cron.ext.saveJob", job_args(&jobs, "Second"))
                .unwrap_err()
                .code,
            "license"
        );
        assert_eq!(IDENTITY_READS.load(Ordering::Relaxed), 0);

        assert_eq!(
            call(
                &app,
                "settings.activateOfflineLicense",
                json!({"code":"wrong"})
            )
            .unwrap(),
            "invalid"
        );
        assert!(!root.path().join(DIRECTORY).exists());
        let malformed = call(
            &app,
            "settings.activateOfflineLicense",
            json!({"submitted-code-must-stay-private": true}),
        )
        .unwrap_err();
        assert_eq!(malformed.message, "Invalid offline license submission");
        assert_eq!(
            call(
                &app,
                "settings.activateOfflineLicense",
                json!({"code":PROOF.trim()})
            )
            .unwrap(),
            "active"
        );
        assert_eq!(
            call(
                &app,
                "settings.activateOfflineLicense",
                json!({"code":"wrong again"})
            )
            .unwrap(),
            "invalid"
        );
        assert_eq!(
            call(&app, "settings.licenseStatus", json!({})).unwrap(),
            "active"
        );

        let groups = call(
            &app,
            "startup-group.ext.saveGroup",
            group_args(&groups, "Second"),
        )
        .unwrap();
        let jobs = call(&app, "cron.ext.saveJob", job_args(&jobs, "Second")).unwrap();
        assert_eq!(groups["groups"].as_array().unwrap().len(), 2);
        assert_eq!(jobs["jobs"].as_array().unwrap().len(), 2);
        assert_eq!(IDENTITY_READS.load(Ordering::Relaxed), 1);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let record = root.path().join(DIRECTORY).join(RECORD);
            assert_eq!(
                record.metadata().unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        drop(app);
        let reopened = AppContext::open_with_license(root.path().to_owned(), authority()).unwrap();
        assert_eq!(
            call(&reopened, "settings.licenseStatus", json!({})).unwrap(),
            "active"
        );
        assert_eq!(
            call(&reopened, "startup-group.ext.groups", json!({})).unwrap(),
            groups
        );
        assert_eq!(
            call(&reopened, "cron.ext.jobs", json!({})).unwrap()["jobs"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn late_identity_and_bad_records_cannot_grant_an_entitlement() {
        let root = tempfile::tempdir().unwrap();
        let without_identity = Authority::with_verifier(root.path(), || None, verify::synthetic);
        let code = PROOF.trim().to_owned();
        assert_eq!(
            without_identity
                .activate(Activation { code: code.clone() })
                .unwrap(),
            Status::IdentityUnavailable
        );
        let old = Authority::with_verifier(
            root.path(),
            || Some("test-machine-only".into()),
            verify::synthetic,
        );
        assert_eq!(old.activate(Activation { code }).unwrap(), Status::Active);
        drop(old);
        assert_eq!(
            without_identity.status().unwrap(),
            Status::IdentityUnavailable
        );
        drop(without_identity);
        let record = root.path().join(DIRECTORY).join(RECORD);
        std::fs::write(&record, " ".repeat(8193)).unwrap();
        let reopened = Authority::new(root.path());
        assert_eq!(reopened.status().unwrap(), Status::Invalid);
        assert!(!reopened.active());
        #[cfg(unix)]
        {
            let foreign = root.path().join("foreign.json");
            std::fs::write(&foreign, "keep").unwrap();
            std::fs::remove_file(&record).unwrap();
            std::os::unix::fs::symlink(&foreign, &record).unwrap();
            assert!(reopened.status().is_err());
            assert_eq!(std::fs::read_to_string(foreign).unwrap(), "keep");
        }
    }
}
