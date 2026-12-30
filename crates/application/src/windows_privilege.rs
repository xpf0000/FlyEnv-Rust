//! A choice is durable before the waiting operation is released. Its owner
//! may disappear while a prompt is open; no worker waits on UI input.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowsElevationMethod {
    Uac,
    Helper,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WindowsPrivilegeSnapshot {
    pub method: Option<WindowsElevationMethod>,
    pub choice_version: u32,
    pub revision: u32,
    pub elevated: bool,
    pub recovery: Option<String>,
    pub choice_id: Option<String>,
}

#[cfg(any(test, windows))]
mod reasons;
#[cfg(any(test, windows))]
mod coordinator {
    use super::*;
    use flyenv_shared::{Error, Result, preferences};
    use std::path::Path;

    const FILE: &str = "windows-privilege.json";
    const VERSION: u32 = 1;

    #[derive(Serialize, Deserialize, Default, Debug, Clone, Copy)]
    #[serde(default, rename_all = "camelCase")]
    struct Saved {
        windows_elevation_method: Option<WindowsElevationMethod>,
        windows_elevation_choice_version: u32,
    }

    impl Saved {
        fn load(root: &Path) -> Result<Self> {
            preferences::read(root, FILE).map_err(|e| Error::new("settings", e))
        }
        fn confirmed(&self) -> Option<WindowsElevationMethod> {
            self.windows_elevation_method
                .filter(|_| self.windows_elevation_choice_version == VERSION)
        }
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Selection {
        method: WindowsElevationMethod,
        choice_id: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Cancel {
        choice_id: String,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct LoginItem {
        enabled: bool,
        choice_id: Option<String>,
    }

    #[derive(Default)]
    pub(crate) struct Coordinator {
        login: Option<(String, bool, u32)>,
        #[cfg(windows)]
        pending_command: Option<CommandTicket<CommandPlan>>,
        picked: picked::Selections,
        revision: u32,
        choice: Option<String>,
        sequence: u64,
    }
    impl Coordinator {
        fn snapshot(
            &mut self,
            root: &Path,
            elevated: bool,
            recovery: Option<String>,
        ) -> Result<WindowsPrivilegeSnapshot> {
            let pref = Saved::load(root)?;
            if recovery.is_some() && !elevated && pref.confirmed().is_none() {
                if self.choice.is_none() {
                    self.sequence += 1;
                    self.choice = Some(format!("data-{}-{}", self.revision, self.sequence));
                }
            } else if elevated
                || pref.confirmed().is_some()
                || self.choice.as_deref().is_none_or(|id| {
                    !id.starts_with("hosts-")
                        && !id.starts_with("file-")
                        && !id.starts_with("login-")
                        && !id.starts_with("path-")
                        && !id.starts_with("certificate-")
                        && !id.starts_with("shell-")
                })
            {
                self.choice = None
            }
            Ok(WindowsPrivilegeSnapshot {
                method: pref.confirmed(),
                choice_version: pref.windows_elevation_choice_version,
                revision: self.revision,
                elevated,
                recovery,
                choice_id: self.choice.clone(),
            })
        }
        fn select(
            &mut self,
            root: &Path,
            selection: Selection,
            elevated: bool,
        ) -> Result<WindowsPrivilegeSnapshot> {
            if selection.choice_id.is_some() && selection.choice_id != self.choice {
                return Err(Error::new("expired", "Authorization choice has expired"));
            }
            let saved = Saved {
                windows_elevation_method: Some(selection.method),
                windows_elevation_choice_version: VERSION,
            };
            preferences::write(root, FILE, saved).map_err(|e| Error::new("settings", e))?;
            #[cfg(windows)]
            if self
                .pending_command
                .as_ref()
                .is_some_and(|i| Some(&i.id) != selection.choice_id.as_ref())
            {
                self.pending_command = None;
            }
            self.picked.confirm(selection.choice_id.as_deref());
            self.revision = self.revision.saturating_add(1);
            self.choice = None;
            Ok(WindowsPrivilegeSnapshot {
                method: saved.confirmed(),
                choice_version: VERSION,
                revision: self.revision,
                elevated,
                recovery: None,
                choice_id: None,
            })
        }
        fn cancel(&mut self, input: Cancel) {
            if self.choice.as_ref() == Some(&input.choice_id) {
                self.choice = None;
                self.login = None;
                #[cfg(windows)]
                {
                    self.pending_command = None;
                }
                self.picked.cancel(&input.choice_id);
            }
        }

        fn login_choice(&mut self, enabled: bool, executable: &Path) -> Error {
            let id = self.choice.get_or_insert_with(|| {
                self.sequence += 1;
                format!("login-{}-{}", self.revision, self.sequence)
            });
            self.login = Some((id.clone(), enabled, self.revision.saturating_add(1)));
            let kind = if enabled {
                "autoStartEnable"
            } else {
                "autoStartDisable"
            };
            Error::new("windowsLoginChoice", serde_json::json!({
                "id": id, "operation": "tools/setAutoStartWin",
                "reason": {"items": [{"kind":kind, "target":format!("FlyEnvStartup → {}", executable.display())}]}
            }).to_string())
        }

        fn take_login(&mut self, request: &LoginItem) -> Result<()> {
            if let Some((id, enabled, revision)) = &self.login
                && self.choice.is_none()
                && request.choice_id.as_ref() == Some(id)
                && request.enabled == *enabled
                && self.revision == *revision
            {
                self.login = None;
                return Ok(());
            }
            Err(Error::new("expired", "Authorization choice has expired"))
        }
    }

    // Queue privilege-bearing work, not user decisions. A settings change
    // remains writable while an earlier UAC request is awaiting consent.
    #[derive(Default)]
    pub(crate) struct Access {
        control: std::sync::Mutex<Coordinator>,
        order: std::sync::Mutex<(u64, u64)>,
        available: std::sync::Condvar,
    }
    struct Lease<'a>(&'a Access);
    impl Drop for Lease<'_> {
        fn drop(&mut self) {
            let mut order = self.0.order.lock().unwrap_or_else(|e| e.into_inner());
            order.0 += 1;
            self.0.available.notify_all();
        }
    }

    impl Access {
        fn acquire(
            &self,
            prefs: &Path,
            expected: Option<WindowsElevationMethod>,
        ) -> Result<Lease<'_>> {
            let mut order = flyenv_shared::lock(&self.order)?;
            let ticket = order.1;
            order.1 += 1;
            while order.0 != ticket {
                order = self
                    .available
                    .wait(order)
                    .unwrap_or_else(|e| e.into_inner());
            }
            drop(order);
            let lease = Lease(self);
            flyenv_platform::command::check_active()?;
            let _decision = flyenv_shared::lock(&self.control)?;
            if Saved::load(prefs)?.confirmed() != expected {
                return Err(Error::new(
                    "windows_authorization_required",
                    "Authorization method changed before execution",
                ));
            }
            Ok(lease)
        }
    }

    // Keep the original user's preference writable when the application's
    // local data folder itself requires ACL recovery. Isolated profiles never
    // consult or modify the current user's normal Windows configuration.
    #[cfg(windows)]
    fn settings_root(root: &Path) -> std::path::PathBuf {
        if is_default_root(root)
            && let Some(roaming) = std::env::var_os("APPDATA")
        {
            let base = std::path::PathBuf::from(roaming);
            if base.is_absolute() {
                return base.join("FlyEnv-Native-PoC");
            }
        }
        root.to_owned()
    }
    #[cfg(windows)]
    pub(crate) fn is_default_root(root: &Path) -> bool {
        std::env::var_os("FLYENV_POC_HOME").is_none()
            && std::env::var_os("LOCALAPPDATA")
                .is_some_and(|base| root == Path::new(&base).join("FlyEnv-Native-PoC"))
    }
    mod directory;

    #[cfg(windows)]
    fn permission_denied(root: &Path) -> bool {
        use std::os::windows::fs::OpenOptionsExt;
        if !is_default_root(root) {
            return false;
        }
        // Query directory create rights, without making a probe file.
        const FILE_ADD_FILE: u32 = 2;
        const FILE_ADD_SUBDIRECTORY: u32 = 4;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        let access = |dir: &Path| {
            std::fs::File::options()
                .access_mode(FILE_ADD_FILE | FILE_ADD_SUBDIRECTORY)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                .open(dir)
        };
        directory::denied(
            root,
            |dir| access(dir).map(drop),
            |dir| {
                // Do not follow redirects, create a module or open its private files.
                std::fs::symlink_metadata(dir).map(drop)
            },
        )
    }

    #[cfg(windows)]
    pub(crate) fn path_access(
        root: &Path,
        owner: std::sync::Arc<Access>,
        cache: std::sync::Arc<flyenv_platform::discovery_env::DiscoveryEnvironment>,
    ) -> Option<flyenv_tools::WindowsPathAuthorization> {
        use flyenv_platform::windows_helper::{self as platform, ActionMode};
        if !is_default_root(root) {
            return None;
        }
        let root = root.to_path_buf();
        Some(std::sync::Arc::new(move |paths, expected| {
            // A machine write does not manufacture an ordinary failure.
            let _lease;
            if platform::elevated()? {
                platform::set_machine_path(&root, paths, expected, ActionMode::Local)?;
            } else {
                let prefs = settings_root(&root);
                let mut control = flyenv_shared::lock(&owner.control)?;
                let Some(method) = Saved::load(&prefs)?.confirmed() else {
                    return Err(control.path_choice(paths, expected));
                };
                drop(control);
                _lease = owner.acquire(&prefs, Some(method))?;
                let mode = match method {
                    WindowsElevationMethod::Helper => ActionMode::Helper,
                    WindowsElevationMethod::Uac => ActionMode::Uac,
                };
                platform::set_machine_path(&root, paths, expected, mode)?;
            }
            flyenv_platform::windows_environment::invalidate();
            cache.invalidate();
            Ok(())
        }))
    }
    impl Coordinator {
        fn path_choice(&mut self, paths: &[String], expected: &str) -> Error {
            let id = self.choice.get_or_insert_with(|| {
                self.sequence += 1;
                format!("path-{}-{}", self.revision, self.sequence)
            });
            Error::new(
                "windowsPathChoice",
                serde_json::json!({
                    "id":id,"operation":"tools/setSystemPath",
                    "reason":super::reasons::path_change(paths,expected)
                })
                .to_string(),
            )
        }
    }

    #[cfg(windows)]
    pub(crate) fn certificate_access(
        root: &Path,
        owner: std::sync::Arc<Access>,
    ) -> Option<flyenv_hosts::WindowsSiteAuthorization> {
        use flyenv_platform::windows_helper::{self as platform, ActionMode};
        if !is_default_root(root) {
            return None;
        }
        let root = root.to_path_buf();
        Some(std::sync::Arc::new(move |fingerprint, install| {
            if !install || platform::elevated()? {
                match platform::site_certificate(&root, fingerprint, install, ActionMode::Local) {
                    Err(e)
                        if !install
                            && e.code == "windows_permission_denied"
                            && !platform::elevated()? => {}
                    result => return result,
                }
            }
            let prefs = settings_root(&root);
            let mut control = flyenv_shared::lock(&owner.control)?;
            let Some(method) = Saved::load(&prefs)?.confirmed() else {
                return Err(control.certificate_choice(&root, install));
            };
            drop(control);
            let _lease = owner.acquire(&prefs, Some(method))?;
            let mode = match method {
                WindowsElevationMethod::Helper => ActionMode::Helper,
                WindowsElevationMethod::Uac => ActionMode::Uac,
            };
            platform::site_certificate(&root, fingerprint, install, mode)
        }))
    }
    impl Coordinator {
        fn certificate_choice(&mut self, root: &Path, install: bool) -> Error {
            let id = self.choice.get_or_insert_with(|| {
                self.sequence += 1;
                format!("certificate-{}-{}", self.revision, self.sequence)
            });
            let (method, target) = if install {
                (
                    "sslAddTrustedCert",
                    root.join("hosts")
                        .join("certificates")
                        .join("authority")
                        .join("FlyEnv-Root-CA.crt"),
                )
            } else {
                ("sslFindCertificate", "FlyEnv-Root-CA".into())
            };
            Error::new(
                "windowsCertificateChoice",
                serde_json::json!({
                    "id":id,"operation":format!("host/{method}"),
                    "reason":{"items":[{"kind":method,"target":target}]}
                })
                .to_string(),
            )
        }
    }

    #[cfg(windows)]
    pub(crate) fn hosts_access(
        root: &Path,
        owner: std::sync::Arc<Access>,
    ) -> Option<flyenv_hosts::WindowsHostsAuthorization> {
        use flyenv_platform::windows_helper as platform;
        // Isolated profiles never take ownership of the account's OS file.
        if !is_default_root(root) {
            return None;
        }
        let root = root.to_path_buf();
        Some(std::sync::Arc::new(move |expected, body, closing| {
            let mut control = flyenv_shared::lock(&owner.control)?;
            if platform::elevated()? {
                return Err(Error::new(
                    "permission",
                    "Windows denied this elevated operation",
                ));
            }
            let prefs = settings_root(&root);
            let method = Saved::load(&prefs)?.confirmed();
            if let Some(method) = method {
                drop(control);
                let _lease = owner.acquire(&prefs, Some(method))?;
                return platform::hosts(
                    &root,
                    method == WindowsElevationMethod::Helper,
                    closing,
                    expected,
                    body,
                );
            }
            if closing {
                return Err(Error::new(
                    "closing",
                    "No confirmed Windows authorization method",
                ));
            }
            let target = platform::hosts_path()?;
            let method = if body.is_some() {
                "writeFileByRoot"
            } else {
                "readFileByRoot"
            };
            Err(control.hosts_choice(method, &target))
        }))
    }
    impl Coordinator {
        fn hosts_choice(&mut self, method: &str, target: &Path) -> Error {
            if self.choice.is_none() {
                self.sequence += 1;
                self.choice = Some(format!("hosts-{}-{}", self.revision, self.sequence));
            }
            // Only the ID, fixed path and reason reach the renderer. No
            // script, body, digest or privilege-bearing handle is exported.
            Error::new(
                "windowsHostsChoice",
                serde_json::json!({
                    "id":self.choice,"operation":format!("tools/{method}"),
                    "reason":{"items":[{"kind":method,"target":target}]}
                })
                .to_string(),
            )
        }
    }

    #[cfg(windows)]
    impl crate::AppContext {
        pub(crate) fn windows_login_item(&self, body: &str) -> Result<String> {
            use crate::routes::{encode, parse};
            use flyenv_platform::windows_helper::{self as platform, ActionMode};
            let request: LoginItem = parse(body)?;
            if !is_default_root(&self.root) {
                return Err(Error::new(
                    "permission",
                    "Isolated profiles do not manage Windows login tasks",
                ));
            }
            if request.choice_id.is_none() {
                match platform::set_login_item(&self.root, request.enabled, ActionMode::Local) {
                    Ok(()) => return encode(true),
                    Err(e) if e.code == "windows_permission_denied" && !platform::elevated()? => {}
                    Err(e) => return Err(e),
                }
            }
            let prefs = settings_root(&self.root);
            let mut owner = flyenv_shared::lock(&self.windows_privilege.control)?;
            if request.choice_id.is_some() {
                owner.take_login(&request)?;
            }
            let Some(method) = Saved::load(&prefs)?.confirmed() else {
                return Err(
                    owner.login_choice(request.enabled, &platform::login_executable(&self.root)?)
                );
            };
            drop(owner);
            let _lease = self.windows_privilege.acquire(&prefs, Some(method))?;
            let mode = match method {
                WindowsElevationMethod::Uac => ActionMode::Uac,
                WindowsElevationMethod::Helper => ActionMode::Helper,
            };
            platform::set_login_item(&self.root, request.enabled, mode)?;
            encode(true)
        }

        pub(crate) fn windows_privilege(&self, operation: &str, body: &str) -> Result<String> {
            use crate::{
                licensing::Empty,
                routes::{encode, parse},
            };
            use WindowsElevationMethod::{Helper, Uac};
            use flyenv_platform::windows_helper as platform;
            let mut owner = flyenv_shared::lock(&self.windows_privilege.control)?;
            flyenv_platform::command::check_active()?;
            let prefs = settings_root(&self.root);
            match operation {
                "windowsPrivilege" => {
                    parse::<Empty>(body)?;
                    let recovery =
                        permission_denied(&self.root).then(|| self.root.display().to_string());
                    return encode(owner.snapshot(
                        &prefs,
                        platform::elevated().unwrap_or(false),
                        recovery,
                    )?);
                }
                "selectWindowsPrivilege" => {
                    return encode(owner.select(
                        &prefs,
                        parse(body)?,
                        platform::elevated().unwrap_or(false),
                    )?);
                }
                "cancelWindowsPrivilege" => {
                    owner.cancel(parse(body)?);
                    return encode(());
                }
                _ => {
                    parse::<Empty>(body)?;
                }
            }
            let method = Saved::load(&prefs)?.confirmed();
            drop(owner);
            let _lease = self.windows_privilege.acquire(&prefs, method)?;
            match operation {
                "helperCheck" => {
                    platform::check(&self.root)?;
                    encode(true)
                }
                "disableWindowsHelper" if method == Some(Uac) => {
                    platform::disable(&self.root)?;
                    encode(true)
                }
                "helperRepair" if method == Some(Helper) && !platform::elevated()? => {
                    encode(platform::repair(&self.root)?)
                }
                "windowsRecoverDataDirectory" if !permission_denied(&self.root) => encode(false),
                "windowsRecoverDataDirectory" if method.is_some() || platform::elevated()? => {
                    let use_helper = method == Some(Helper) && !platform::elevated()?;
                    platform::restore_data_directory(&self.root, use_helper)?;
                    if permission_denied(&self.root) {
                        return Err(Error::new(
                            "permission",
                            "FlyEnv data folder is still inaccessible",
                        ));
                    }
                    encode(true)
                }
                _ => Err(Error::new(
                    "windows_authorization_required",
                    "Choose a Windows authorization method",
                )),
            }
        }
    }

    mod commands;
    mod picked;
    #[cfg(windows)]
    pub(crate) use picked::preview_access;
    mod documents;
    #[cfg(windows)]
    pub(crate) use documents::{php_access, tomcat_access};
    mod shell;
    #[cfg(windows)]
    use commands::{CommandPlan, CommandTicket};
    #[cfg(windows)]
    pub(crate) use shell::shell_access;

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn machine_path_choice_shares_the_pending_id_and_is_cancelable() {
            let root = tempfile::tempdir().unwrap();
            let mut state = Coordinator::default();
            let error = state.path_choice(&["new".into(), "old".into()], "old");
            assert_eq!(error.code, "windowsPathChoice");
            let message: serde_json::Value = serde_json::from_str(&error.message).unwrap();
            assert_eq!(message["operation"], "tools/setSystemPath");
            assert_eq!(message["reason"]["items"][0]["target"], "new");
            let id = state
                .snapshot(root.path(), false, None)
                .unwrap()
                .choice_id
                .unwrap();
            assert_eq!(message["id"], id);
            let login = state.login_choice(true, Path::new("FlyEnv.exe"));
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&login.message).unwrap()["id"],
                id
            );
            state.cancel(Cancel { choice_id: id });
            assert!(state.choice.is_none());
            assert!(state.login.is_none());
            assert!(!root.path().join(FILE).exists());
        }

        #[test]
        fn login_requires_ordinary_denial_and_same_choice_direction_and_revision() {
            let dir = tempfile::tempdir().unwrap();
            let mut state = Coordinator::default();
            let target = Path::new(r"C:\Program Files\FlyEnv\FlyEnv.exe");
            let denied = state.login_choice(true, target);
            let prompt: serde_json::Value = serde_json::from_str(&denied.message).unwrap();
            assert_eq!(denied.code, "windowsLoginChoice");
            assert_eq!(prompt["operation"], "tools/setAutoStartWin");
            assert_eq!(prompt["reason"]["items"][0]["kind"], "autoStartEnable");
            let id = prompt["id"].as_str().unwrap().to_owned();
            assert_eq!(
                state
                    .snapshot(dir.path(), false, None)
                    .unwrap()
                    .choice_id
                    .as_ref(),
                Some(&id)
            );
            let mut request = LoginItem {
                enabled: true,
                choice_id: Some(id.clone()),
            };
            assert!(state.take_login(&request).is_err());
            state
                .select(
                    dir.path(),
                    Selection {
                        method: WindowsElevationMethod::Helper,
                        choice_id: Some(id),
                    },
                    false,
                )
                .unwrap();
            request.enabled = false;
            assert!(state.take_login(&request).is_err());
            request.enabled = true;
            state.take_login(&request).unwrap();
            assert!(state.take_login(&request).is_err());
            let _ = state.login_choice(false, target);
            let choice_id = state.choice.clone().unwrap();
            state.cancel(Cancel {
                choice_id: choice_id.clone(),
            });
            assert!(
                state
                    .take_login(&LoginItem {
                        enabled: false,
                        choice_id: Some(choice_id)
                    })
                    .is_err()
            );
            for payload in [
                r#"{"enabled":"yes"}"#,
                r#"{"enabled":true,"exe":"foo"}"#,
                r#"{"enabled":false,"taskName":"Other"}"#,
            ] {
                assert!(serde_json::from_str::<LoginItem>(payload).is_err());
            }
        }
        #[test]
        fn queued_work_cannot_reuse_or_silently_switch_a_saved_decision() {
            use WindowsElevationMethod::{Helper, Uac};
            let root = tempfile::tempdir().unwrap();
            let owner = Access::default();
            let save = |method| {
                owner
                    .control
                    .lock()
                    .unwrap()
                    .select(
                        root.path(),
                        Selection {
                            method,
                            choice_id: None,
                        },
                        false,
                    )
                    .unwrap()
            };
            save(Helper);
            let first = owner.acquire(root.path(), Some(Helper)).unwrap();
            let wait_for_ticket = |ticket| {
                let start = std::time::Instant::now();
                while owner.order.lock().unwrap().1 < ticket {
                    assert!(
                        start.elapsed().as_secs() < 5,
                        "request did not enter the queue"
                    );
                    std::thread::yield_now();
                }
            };
            std::thread::scope(|scope| {
                let stale = scope.spawn(|| {
                    owner
                        .acquire(root.path(), Some(Helper))
                        .err()
                        .map(|e| e.code)
                });
                wait_for_ticket(2);
                // Saving is independent of a prompt already in progress.
                save(Uac);
                let fresh = scope.spawn(|| {
                    let _lease = owner.acquire(root.path(), Some(Uac)).unwrap();
                    assert_eq!(owner.order.lock().unwrap().0, 2);
                });
                wait_for_ticket(3);
                drop(first);
                assert_eq!(
                    stale.join().unwrap(),
                    Some("windows_authorization_required")
                );
                fresh.join().unwrap();
            });
            assert_eq!(*owner.order.lock().unwrap(), (3, 3));
        }

        #[test]
        fn certificate_and_path_prompts_share_only_the_method_and_fixed_target() {
            let root = Path::new("profile");
            let mut owner = Coordinator::default();
            let decode =
                |error: Error| serde_json::from_str::<serde_json::Value>(&error.message).unwrap();
            let query = decode(owner.certificate_choice(root, false));
            assert_eq!(query["operation"], "host/sslFindCertificate");
            assert_eq!(query["reason"]["items"][0]["target"], "FlyEnv-Root-CA");
            let import = decode(owner.certificate_choice(root, true));
            assert_eq!(query["id"], import["id"]);
            assert_eq!(import["operation"], "host/sslAddTrustedCert");
            assert_eq!(
                import["reason"]["items"][0]["target"],
                root.join("hosts/certificates/authority/FlyEnv-Root-CA.crt")
                    .to_str()
                    .unwrap()
            );
            assert_eq!(decode(owner.path_choice(&[], ""))["id"], query["id"]);
        }

        #[test]
        fn ordinary_hosts_denials_share_one_expiring_choice() {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let mut state = Coordinator::default();
            let target = Path::new(r"C:\Windows\System32\drivers\etc\hosts");
            let denied = |owner: &mut Coordinator, method: &str| {
                let error = owner.hosts_choice(method, target);
                assert_eq!(error.code, "windowsHostsChoice");
                let event: serde_json::Value = serde_json::from_str(&error.message).unwrap();
                assert_eq!(event["operation"], format!("tools/{method}"));
                assert_eq!(
                    event["reason"]["items"][0]["target"],
                    target.to_str().unwrap()
                );
                assert_eq!(event.as_object().unwrap().len(), 3);
                event["id"].as_str().unwrap().to_owned()
            };
            let first = denied(&mut state, "readFileByRoot");
            assert!(first.starts_with("hosts-"));
            assert_eq!(first, denied(&mut state, "writeFileByRoot"));
            let view = state.snapshot(root, false, None).unwrap();
            assert_eq!(view.choice_id.as_ref(), Some(&first));
            assert_eq!(view.method, None);
            state.cancel(Cancel {
                choice_id: first.clone(),
            });
            let second = denied(&mut state, "writeFileByRoot");
            assert_ne!(first, second);
            state.cancel(Cancel {
                choice_id: first.clone(),
            });
            assert_eq!(state.choice.as_ref(), Some(&second));
            let choose = |id| Selection {
                method: WindowsElevationMethod::Helper,
                choice_id: Some(id),
            };
            assert_eq!(
                state.select(root, choose(first), false).unwrap_err().code,
                "expired"
            );
            assert!(!root.join(FILE).exists());
            let result = state.select(root, choose(second.clone()), false).unwrap();
            assert_eq!((result.revision, result.choice_id), (1, None));
            assert_eq!(
                state.select(root, choose(second), false).unwrap_err().code,
                "expired"
            );
            assert_eq!(
                Saved::load(root).unwrap().confirmed(),
                Some(WindowsElevationMethod::Helper)
            );
        }

        #[test]
        fn older_default_is_not_a_choice_and_concurrent_owners_merge() {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            std::fs::write(root.join(FILE), r#"{"windowsElevationMethod":"helper"}"#).unwrap();
            let mut state = Coordinator::default();
            let ask = |s: &mut Coordinator| s.snapshot(root, false, Some("data".into())).unwrap();
            let first = ask(&mut state);
            assert!(first.method.is_none() && first.choice_id.is_some());
            assert_eq!(first.choice_id, ask(&mut state).choice_id);
            state.cancel(Cancel {
                choice_id: first.choice_id.clone().unwrap(),
            });
            let second = ask(&mut state);
            assert_ne!(first.choice_id, second.choice_id);
            assert!(
                state
                    .select(
                        root,
                        Selection {
                            method: WindowsElevationMethod::Helper,
                            choice_id: first.choice_id
                        },
                        false
                    )
                    .is_err()
            );
            let s = state
                .select(
                    root,
                    Selection {
                        method: WindowsElevationMethod::Uac,
                        choice_id: second.choice_id,
                    },
                    false,
                )
                .unwrap();
            assert_eq!((s.revision, s.choice_version), (1, 1));
            let next = ask(&mut Coordinator::default());
            assert!(next.choice_id.is_none());
            assert_eq!(next.method, Some(WindowsElevationMethod::Uac));
            assert!(
                serde_json::from_str::<Selection>(r#"{"method":"uac","disable":false}"#).is_err()
            );
        }
        #[test]
        fn no_prompt_when_elevated_or_no_denial_and_failed_save_keeps_waiter() {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let mut state = Coordinator::default();
            assert!(
                state
                    .snapshot(root, true, Some("data".into()))
                    .unwrap()
                    .choice_id
                    .is_none()
            );
            assert!(
                state
                    .snapshot(root, false, None)
                    .unwrap()
                    .choice_id
                    .is_none()
            );
            let prompt = state
                .snapshot(root, false, Some("data".into()))
                .unwrap()
                .choice_id;
            std::fs::create_dir(root.join(FILE)).unwrap();
            assert!(
                state
                    .select(
                        root,
                        Selection {
                            method: WindowsElevationMethod::Helper,
                            choice_id: prompt.clone()
                        },
                        false
                    )
                    .is_err()
            );
            assert_eq!(state.choice, prompt);
            assert_eq!(state.revision, 0);
        }
    }
}
#[cfg(windows)]
pub(crate) use coordinator::{
    Access, certificate_access, hosts_access, is_default_root, path_access, php_access,
    preview_access, shell_access, tomcat_access,
};
#[cfg(windows)]
pub(crate) use reasons::path_and_home as path_reason;
