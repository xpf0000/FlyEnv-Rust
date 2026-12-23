//! Application-owned offline entitlement. Only status crosses the read bridge.
#[cfg(unix)]
mod legacy;
mod machine;
#[cfg(all(test, target_os = "macos"))]
mod market_flow;
#[cfg(all(test, target_os = "macos"))]
mod project_tests;
#[cfg(unix)]
mod storage;
mod verify;

use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

const DIRECTORY: &str = "license";
#[cfg(unix)]
const RECORD: &str = "offline.json";

#[cfg(unix)]
use storage::Storage;

#[cfg(not(unix))]
struct Storage;
#[cfg(not(unix))]
impl Storage {
    fn open(_root: &Path) -> Result<Self> {
        Err(Error::new(
            "unsupported_platform",
            "Private offline license storage is unavailable on this platform",
        ))
    }
    fn read(&self) -> Result<Option<Vec<u8>>> {
        Self::open(Path::new("")).map(|_| None)
    }
    fn save(&self, _bytes: &[u8]) -> Result<()> {
        Self::open(Path::new("")).map(|_| ())
    }
}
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
    owner: Mutex<Option<Storage>>,
    identity: OnceLock<String>,
    machine: fn() -> Option<String>,
    recover: fn(&str) -> Option<verify::Proof>,
}

impl Authority {
    pub(crate) fn new(root: &Path) -> Self {
        Self::with_verifier(root, machine::fingerprint, verify::recover_offline_identity)
    }

    fn with_verifier(
        root: &Path,
        machine: fn() -> Option<String>,
        recover: fn(&str) -> Option<verify::Proof>,
    ) -> Self {
        Self {
            root: root.to_owned(),
            owner: Mutex::new(None),
            identity: OnceLock::new(),
            machine,
            recover,
        }
    }

    pub(crate) fn status(&self) -> Result<Status> {
        let mut owner = lock(&self.owner)?;
        let path = self.root.join(DIRECTORY);
        if owner.is_none() && !path.is_symlink() && !path.try_exists()? {
            return Ok(Status::Inactive);
        }
        let Some(bytes) = self.storage(&mut owner)?.read()? else {
            return Ok(Status::Inactive);
        };
        if bytes.len() > 8192 {
            return Ok(Status::Invalid);
        }
        let Ok(record) = serde_json::from_slice::<Record>(&bytes) else {
            return Ok(Status::Invalid);
        };
        Ok(self
            .validate(&record.code)
            .map_or_else(|status| status, |_| Status::Active))
    }

    pub(crate) fn active(&self) -> Result<bool> {
        Ok(self.status()? == Status::Active)
    }

    pub(crate) fn activate(&self, activation: Activation) -> Result<Status> {
        let code = match self.validate(&activation.code) {
            Ok(code) => code,
            Err(status) => return Ok(status),
        };
        let mut owner = lock(&self.owner)?;
        let bytes = serde_json::to_vec(&Record { code })
            .map_err(|_| Error::new("licenseStore", "Could not encode the offline license"))?;
        self.storage(&mut owner)?.save(&bytes)?;
        Ok(Status::Active)
    }

    pub(crate) fn import_selected(&self, path: &Path) -> Result<Status> {
        #[cfg(unix)]
        {
            self.activate(legacy::selected_code(path)?)
        }
        #[cfg(not(unix))]
        {
            let _ = path;
            Err(Error::new(
                "unsupported_platform",
                "Private offline license import is unavailable on this platform",
            ))
        }
    }

    fn validate(&self, code: &str) -> std::result::Result<String, Status> {
        if code.trim().is_empty() {
            return Err(Status::Inactive);
        }
        let proof = (self.recover)(code).ok_or(Status::Invalid)?;
        if self.identity.get().is_none()
            && let Some(id) = (self.machine)()
        {
            let _ = self.identity.set(id);
        }
        match self.identity.get() {
            Some(id) if id == &proof.identity => Ok(proof.code),
            Some(_) => Err(Status::Invalid),
            None => Err(Status::IdentityUnavailable),
        }
    }

    fn storage<'a>(&self, owner: &'a mut Option<Storage>) -> Result<&'a Storage> {
        if let Some(storage) = owner {
            return Ok(storage);
        }
        Ok(owner.insert(Storage::open(&self.root)?))
    }
}

#[cfg(all(test, unix))]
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

    #[cfg(test)]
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
        assert_eq!(IDENTITY_READS.load(Ordering::Relaxed), 0);
        let malformed = call(
            &app,
            "settings.activateOfflineLicense",
            json!({"submitted-code-must-stay-private": true}),
        )
        .unwrap_err();
        assert_eq!(malformed.message, "Invalid offline license submission");
        let decorated = format!("{}{}", "\0".repeat(1500), PROOF.trim());
        assert_eq!(
            call(
                &app,
                "settings.activateOfflineLicense",
                json!({"code":decorated})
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
            let stored: Record = serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
            assert_eq!(stored.code, PROOF.trim());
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
    fn selected_legacy_settings_only_publish_a_verified_license() {
        let private = tempfile::tempdir().unwrap();
        let original = tempfile::tempdir().unwrap();
        let selected = original.path().join("user.json");
        let open_app = || {
            AppContext::open_with_license(
                private.path().to_owned(),
                Arc::new(Authority::with_verifier(
                    private.path(),
                    || Some("test-machine-only".into()),
                    verify::synthetic,
                )),
            )
            .unwrap()
        };
        let app = open_app();
        assert_eq!(
            call(&app, "settings.licenseStatus", json!({})).unwrap(),
            "inactive"
        );
        assert!(app.request("settings.importLegacyLicense", "{}").is_err());
        assert!(!private.path().join(DIRECTORY).exists());
        let saved = serde_json::to_vec(&json!({
            "setup": {"license": PROOF.trim(), "theme":"dark"},
            "account": {"name":"fixture metadata must stay private"}
        }))
        .unwrap();
        std::fs::write(&selected, &saved).unwrap();
        assert_eq!(app.import_legacy_license(&selected).unwrap(), r#""active""#);
        assert_eq!(std::fs::read(&selected).unwrap(), saved);
        let record = private.path().join(DIRECTORY).join(RECORD);
        let active_bytes = std::fs::read(&record).unwrap();
        let active_record: serde_json::Value = serde_json::from_slice(&active_bytes).unwrap();
        assert_eq!(active_record, json!({"code": PROOF.trim()}));
        for (fixture, expected) in [
            (
                json!({"setup":{"license":"wrong"},"active":true}),
                r#""invalid""#,
            ),
            (
                json!({"license":PROOF.trim(),"account":{"active":true}}),
                r#""inactive""#,
            ),
            (json!({"setup":{"license":null}}), r#""inactive""#),
        ] {
            let content = serde_json::to_vec(&fixture).unwrap();
            std::fs::write(&selected, &content).unwrap();
            assert_eq!(app.import_legacy_license(&selected).unwrap(), expected);
            assert_eq!(std::fs::read(&selected).unwrap(), content);
            assert_eq!(std::fs::read(&record).unwrap(), active_bytes);
        }
        for malformed in [
            "{private-field",
            r#"{"setup":{"license":42}}"#,
            r#"[{"license":"positional"}]"#,
            r#"{"setup":["positional"]}"#,
        ] {
            std::fs::write(&selected, malformed).unwrap();
            let failure = app.import_legacy_license(&selected).unwrap_err();
            assert_eq!(failure.code, "licenseImport");
            assert!(!failure.message.contains("private-field"));
            assert_eq!(std::fs::read(&record).unwrap(), active_bytes);
            assert_eq!(std::fs::read_to_string(&selected).unwrap(), malformed);
        }
        std::fs::write(&selected, &saved).unwrap();
        let other = tempfile::tempdir().unwrap();
        let on_other_machine = Authority::with_verifier(
            other.path(),
            || Some("another-test-machine".into()),
            verify::synthetic,
        );
        assert_eq!(
            on_other_machine.import_selected(&selected).unwrap(),
            Status::Invalid
        );
        assert!(!other.path().join(DIRECTORY).exists());
        let unavailable = Authority::with_verifier(other.path(), || None, verify::synthetic);
        assert_eq!(
            unavailable.import_selected(&selected).unwrap(),
            Status::IdentityUnavailable
        );
        assert!(!other.path().join(DIRECTORY).exists());

        let parked = private.path().join("old-license-directory");
        std::fs::rename(private.path().join(DIRECTORY), &parked).unwrap();
        std::fs::create_dir(private.path().join(DIRECTORY)).unwrap();
        assert!(app.import_legacy_license(&selected).is_err());
        assert_eq!(std::fs::read(parked.join(RECORD)).unwrap(), active_bytes);
        assert_eq!(std::fs::read(&selected).unwrap(), saved);
        assert!(!record.exists());
        std::fs::remove_dir(private.path().join(DIRECTORY)).unwrap();
        std::fs::rename(parked, private.path().join(DIRECTORY)).unwrap();
        drop(app);
        assert_eq!(
            call(&open_app(), "settings.licenseStatus", json!({})).unwrap(),
            "active"
        );
    }

    #[test]
    fn retained_lease_rejects_replaced_directories_and_lock_entries() {
        let root = tempfile::tempdir().unwrap();
        let owner = Authority::with_verifier(
            root.path(),
            || Some("test-machine-only".into()),
            verify::synthetic,
        );
        let license = root.path().join(DIRECTORY);
        let parked = root.path().join("original");
        let activation = || Activation {
            code: PROOF.trim().into(),
        };
        assert_eq!(owner.activate(activation()).unwrap(), Status::Active);
        std::fs::rename(&license, &parked).unwrap();
        std::fs::create_dir(&license).unwrap();
        assert!(owner.status().is_err());
        assert!(owner.activate(activation()).is_err());
        assert!(!license.join(RECORD).exists());
        std::fs::remove_dir(&license).unwrap();
        std::fs::rename(&parked, &license).unwrap();
        assert_eq!(owner.status().unwrap(), Status::Active);
        std::fs::rename(license.join("instance.lock"), license.join("renamed.lock")).unwrap();
        std::fs::File::create(license.join("instance.lock")).unwrap();
        assert!(owner.status().is_err());
        assert!(owner.activate(activation()).is_err());
    }

    #[test]
    fn late_identity_and_bad_records_cannot_grant_an_entitlement() {
        let root = tempfile::tempdir().unwrap();
        let without_identity = Authority::with_verifier(root.path(), || None, verify::synthetic);
        let code = PROOF.trim().to_owned();
        assert_eq!(
            without_identity
                .activate(Activation {
                    code: "unreadable".into()
                })
                .unwrap(),
            Status::Invalid
        );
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
        assert!(!reopened.active().unwrap());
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
