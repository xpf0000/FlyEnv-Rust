//! Only project saves start this operation. A shared attempt can outlive any
//! one project page, including the ordinary-user to elevated hand-off.
use flyenv_shared::{Result, lock};
use std::sync::{Arc, Mutex, OnceLock, Weak};

type Attempt<T> = OnceLock<Result<T>>;
struct Flight<T>(Mutex<Weak<Attempt<T>>>);

impl<T> Default for Flight<T> {
    fn default() -> Self {
        Self(Mutex::new(Weak::new()))
    }
}
impl<T> Flight<T> {
    fn join(&self) -> Result<Arc<Attempt<T>>> {
        let mut slot = lock(&self.0)?;
        if let Some(active) = slot.upgrade() {
            return Ok(active);
        }
        let active = Arc::new(Attempt::new());
        *slot = Arc::downgrade(&active);
        Ok(active)
    }
}

#[cfg(windows)]
use super::{Access, Error, Path, Saved, WindowsElevationMethod, is_default_root, settings_root};
#[cfg(windows)]
use flyenv_core::language_projects::{ShellStep, StartShell, install_git_bash};
#[cfg(windows)]
use flyenv_platform::{
    windows_environment,
    windows_helper::{self, ActionMode, ShellProfiles},
};

#[cfg(windows)]
pub(crate) fn shell_access(root: &Path, owner: Arc<Access>) -> Option<StartShell> {
    if !is_default_root(root) {
        return None;
    }
    let root = root.to_owned();
    let attempts = Flight::<ShellStep>::default();
    Some(Arc::new(move || {
        let active = attempts.join()?;
        let result = active.get_or_init(|| start(&root, owner.clone())).clone()?;
        Ok(match result {
            ShellStep::Choice { prompt, resume } => ShellStep::Choice {
                prompt,
                resume: Arc::new(move || {
                    // Keep this attempt available while one or more project
                    // registrations wait for the same native choice.
                    let _keep = &active;
                    resume()
                }),
            },
            ready => ready,
        })
    }))
}

#[cfg(windows)]
fn start(root: &Path, owner: Arc<Access>) -> Result<ShellStep> {
    let user = windows_environment::shell_user()?;
    let mut warnings = Vec::new();
    if !user.warning.is_empty() {
        warnings.push(user.warning.clone());
    }
    if let Err(error) = install_git_bash(root, &user.home) {
        warnings.push(format!("Git Bash integration failed: {error}"));
    }
    let files = ShellProfiles::for_user(root, &user)?;
    match files.install(ActionMode::Local) {
        Ok(()) => return Ok(ShellStep::Ready(warnings)),
        Err(error) if error.code == "windows_permission_denied" && !windows_helper::elevated()? => {
        }
        Err(error) => return Err(error),
    }
    let prefs = settings_root(root);
    let prompt = {
        let mut control = lock(&owner.control)?;
        if Saved::load(&prefs)?.confirmed().is_none() {
            if control.choice.is_none() {
                control.sequence += 1;
                control.choice = Some(format!("shell-{}-{}", control.revision, control.sequence));
            }
            Some(Error::new(
                "windowsShellChoice",
                serde_json::json!({
                    "id":control.choice,
                    "operation":"tools/installFlyEnvPowerShellIntegration",
                    "reason":{"items":[
                        {"kind":"shellRuntime","target":files.script},
                        {"kind":"shellProfile","target":files.windows},
                        {"kind":"shellProfile","target":files.pwsh}
                    ]}
                }),
            ))
        } else {
            None
        }
    };
    let dispatched = OnceLock::new();
    let submit = move || {
        dispatched
            .get_or_init(|| {
                let method = Saved::load(&prefs)?.confirmed().ok_or_else(|| {
                    Error::new(
                        "windows_authorization_required",
                        "No confirmed authorization method",
                    )
                })?;
                let _lease = owner.acquire(&prefs, Some(method))?;
                let route = match method {
                    WindowsElevationMethod::Helper => ActionMode::Helper,
                    WindowsElevationMethod::Uac => ActionMode::Uac,
                };
                files.install(route)?;
                Ok(warnings.clone())
            })
            .clone()
    };
    if let Some(prompt) = prompt {
        Ok(ShellStep::Choice {
            prompt,
            resume: Arc::new(submit),
        })
    } else {
        submit().map(ShellStep::Ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_pages_share_only_the_active_attempt_and_allow_new_retries() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let attempts = Flight::<u32>::default();
        let first = attempts.join().unwrap();
        let other = attempts.join().unwrap();
        let calls = AtomicUsize::new(0);
        let invoke = || {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(5)
        };
        std::thread::scope(|scope| {
            for active in [&first, &other] {
                scope.spawn(move || assert_eq!(*active.get_or_init(invoke).as_ref().unwrap(), 5));
            }
        });
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        drop(first);
        assert!(Arc::ptr_eq(&other, &attempts.join().unwrap()));
        drop(other);
        let retry = attempts.join().unwrap();
        assert!(retry.get().is_none());
        retry.get_or_init(invoke).as_ref().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
