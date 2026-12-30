use super::*;
// The shell has already been prepared once when Windows asks for a method.
// Hold only the immutable plan, with no open directory lock or running worker.
#[cfg(windows)]
pub(super) type CommandPlan = crate::command_env::windows::Prepared;

pub(super) struct CommandTicket<T> {
    pub(super) id: String,
    revision: u32,
    plan: T,
}
impl<T> CommandTicket<T> {
    fn take(slot: &mut Option<Self>, id: &str, revision: u32, waiting: bool) -> Result<T> {
        if let Some(ticket) = slot.as_ref()
            && (waiting || ticket.id != id || ticket.revision != revision)
        {
            return Err(Error::new("expired", "Authorization choice has expired"));
        }
        slot.take()
            .map(|item| item.plan)
            .ok_or_else(|| Error::new("expired", "Missing command choice"))
    }
}

#[cfg(windows)]
impl Access {
    pub(crate) fn run_command(&self, app: &crate::AppContext, plan: CommandPlan) -> Result<String> {
        use flyenv_platform::windows_helper::{self as platform, ActionMode};
        if platform::elevated()? {
            return plan.commit(app, ActionMode::Local);
        }
        let prefs = settings_root(&app.root);
        let mut owner = flyenv_shared::lock(&self.control)?;
        let Some(method) = Saved::load(&prefs)?.confirmed() else {
            if owner.pending_command.is_some() {
                return Err(Error::new("busy", "A PATH change is awaiting confirmation"));
            }
            let id = match &owner.choice {
                Some(id) => id.clone(),
                None => {
                    owner.sequence += 1;
                    let id = format!("path-{}-{}", owner.revision, owner.sequence);
                    owner.choice = Some(id.clone());
                    id
                }
            };
            let (operation, reason) = plan.reason(&app.root);
            owner.pending_command = Some(CommandTicket {
                id: id.clone(),
                revision: owner.revision.saturating_add(1),
                plan,
            });
            return Err(Error::new(
                "windowsCommandChoice",
                serde_json::json!({"id":id,"operation":operation,"reason":reason}).to_string(),
            ));
        };
        drop(owner);
        let _lease = self.acquire(&prefs, Some(method))?;
        plan.commit(app, method.into())
    }

    pub(crate) fn resume_command(&self, app: &crate::AppContext, id: &str) -> Result<String> {
        let prefs = settings_root(&app.root);
        let mut owner = flyenv_shared::lock(&self.control)?;
        let revision = owner.revision;
        let waiting = owner.choice.is_some();
        let method = Saved::load(&prefs)?
            .confirmed()
            .ok_or_else(|| Error::new("expired", "Missing method"))?;
        let plan = CommandTicket::take(&mut owner.pending_command, id, revision, waiting)?;
        drop(owner);
        let _lease = self.acquire(&prefs, Some(method))?;
        plan.commit(app, method.into())
    }
}

#[cfg(windows)]
impl From<WindowsElevationMethod> for flyenv_platform::windows_helper::ActionMode {
    fn from(method: WindowsElevationMethod) -> Self {
        match method {
            WindowsElevationMethod::Helper => Self::Helper,
            WindowsElevationMethod::Uac => Self::Uac,
        }
    }
}

#[test]
fn one_command_ticket_cannot_be_consumed_early_twice_or_under_a_different_revision() {
    let mut slot = Some(CommandTicket {
        id: "path-0-1".into(),
        revision: 1,
        plan: "already prepared",
    });
    for (id, revision, waiting) in [
        ("path-0-2", 1, false),
        ("path-0-1", 0, false),
        ("path-0-1", 1, true),
        ("path-0-1", 2, false),
    ] {
        assert!(CommandTicket::take(&mut slot, id, revision, waiting).is_err());
    }
    assert_eq!(
        CommandTicket::take(&mut slot, "path-0-1", 1, false).unwrap(),
        "already prepared"
    );
    assert!(CommandTicket::take(&mut slot, "path-0-1", 1, false).is_err());
}
