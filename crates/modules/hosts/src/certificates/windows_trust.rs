//! Only an explicit UI registration arms a Windows certificate request.
//! The authorization dialog never owns the site edit or supplies a CA path.
#[cfg(windows)]
use super::{LeafProfile, registered::Authority};
#[cfg(windows)]
use crate::{SiteList, Sites};
#[cfg(windows)]
use flyenv_shared::lock;
use flyenv_shared::{Error, Result};
#[cfg(windows)]
use std::sync::{Arc, Mutex};

#[cfg(windows)]
pub type Authorize = Arc<dyn Fn(Option<&str>, bool) -> Result<bool> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    FindByName,
    Import,
    VerifyImport,
}
#[cfg(windows)]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    ticket: String,
    #[serde(default)]
    cancel: bool,
}

#[cfg(windows)]
struct Enrollment {
    ticket: String,
    revision: String,
    id: String,
    fingerprint: String,
    profile: LeafProfile,
}

#[cfg(windows)]
#[derive(Default)]
pub struct Trust {
    access: Option<Authorize>,
    pending: Mutex<Option<Enrollment>>,
}

fn changed() -> Error {
    Error::new(
        "certificate",
        "The registered automatic certificate changed",
    )
}
#[cfg(windows)]
fn authority(sites: &Sites, revision: &str, id: &str, profile: LeafProfile) -> Result<Authority> {
    sites
        .registered_for(revision, id, profile)?
        .ok_or_else(changed)
}

#[cfg(windows)]
impl Trust {
    pub fn new(access: Option<Authorize>) -> Self {
        Self {
            access,
            pending: Default::default(),
        }
    }

    // Both front ends use the same committed site document. The ticket
    // selects the registered profile, never a caller-supplied credential.
    pub(crate) fn prepare(
        &self,
        sites: &Sites,
        list: &mut SiteList,
        requested: bool,
    ) -> Result<()> {
        if requested && let Some(id) = list.automatic_leaf.as_deref() {
            list.certificate_request =
                Some(self.submit(sites, &list.revision, id, LeafProfile::Web)?);
        } else {
            *lock(&self.pending)? = None;
        }
        Ok(())
    }

    pub fn prepare_tomcat(&self, sites: &Sites, revision: &str, id: u64) -> Result<String> {
        self.submit(sites, revision, &id.to_string(), LeafProfile::Tomcat)
    }

    fn submit(
        &self,
        sites: &Sites,
        revision: &str,
        id: &str,
        profile: LeafProfile,
    ) -> Result<String> {
        if self.access.is_none() {
            return Err(Error::new(
                "certificateTrust",
                "A private data directory cannot change system trust",
            ));
        }
        let mut state = lock(&self.pending)?;
        let fingerprint = authority(sites, revision, id, profile)?.fingerprint;
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|e| Error::new("random", e))?;
        let ticket = format!("{:032x}", u128::from_be_bytes(bytes));
        *state = Some(Enrollment {
            ticket: ticket.clone(),
            revision: revision.to_owned(),
            id: id.to_owned(),
            profile,
            fingerprint,
        });
        Ok(ticket)
    }

    pub(crate) fn finish(&self, sites: &Sites, request: Request) -> Result<bool> {
        let access = self.access.as_ref().ok_or_else(changed)?;
        let mut state = lock(&self.pending)?;
        let intent = state
            .as_ref()
            .filter(|value| value.ticket == request.ticket)
            .ok_or_else(changed)?;
        if request.cancel {
            *state = None;
            return Ok(false);
        }
        let validate = || {
            let current = authority(sites, &intent.revision, &intent.id, intent.profile)?;
            if current.fingerprint != intent.fingerprint {
                return Err(changed());
            }
            Ok(())
        };
        let result = ensure(validate, |step| match step {
            Step::FindByName => access(None, false),
            Step::Import => access(Some(&intent.fingerprint), true),
            Step::VerifyImport => access(Some(&intent.fingerprint), false),
        });
        if !matches!(&result,Err(e) if e.code=="windowsCertificateChoice") {
            *state = None;
        }
        result
    }
}

fn ensure(validate: impl Fn() -> Result<()>, call: impl Fn(Step) -> Result<bool>) -> Result<bool> {
    validate()?;
    // The original fixed-name lookup must not install a second local
    // authority just because this machine has a different FlyEnv root.
    if call(Step::FindByName)? {
        return Ok(true);
    }
    validate()?;
    let receipt = call(Step::Import);
    // Only a pre-dispatch request for the method may retain the ticket.
    if let Err(error) = &receipt
        && error.code == "windowsCertificateChoice"
    {
        return receipt;
    }
    let readback = call(Step::VerifyImport);
    if matches!(readback, Ok(true)) {
        return Ok(true);
    }
    if !receipt? {
        return Err(Error::new(
            "helperUncertain",
            "No confirmed certificate import result",
        ));
    }
    if let Err(error) = readback
        && error.code != "windowsCertificateChoice"
    {
        return Err(error);
    }
    Err(Error::new(
        "certificateTrust",
        "Windows does not trust the registered FlyEnv root certificate",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Step::*;
    use std::cell::{Cell, RefCell};
    #[test]
    fn query_errors_never_add_and_only_pre_dispatch_choices_can_resume() {
        let attempts = RefCell::new(vec![]);
        let error = ensure(
            || Ok(()),
            |step| {
                attempts.borrow_mut().push(step);
                Err(Error::new("query", "unavailable"))
            },
        )
        .unwrap_err();
        assert_eq!(error.code, "query");
        assert_eq!(*attempts.borrow(), [FindByName]);
        attempts.borrow_mut().clear();
        let error = ensure(
            || Ok(()),
            |step| {
                attempts.borrow_mut().push(step);
                if step == Import {
                    Err(Error::new("windowsCertificateChoice", "select"))
                } else {
                    Ok(false)
                }
            },
        )
        .unwrap_err();
        assert_eq!(error.code, "windowsCertificateChoice");
        assert_eq!(*attempts.borrow(), [FindByName, Import]);
        let checks = Cell::new(0);
        assert!(
            ensure(
                || {
                    checks.set(checks.get() + 1);
                    if checks.get() > 1 {
                        Err(changed())
                    } else {
                        Ok(())
                    }
                },
                |step| {
                    assert_eq!(step, FindByName);
                    Ok(false)
                }
            )
            .is_err()
        );
    }
    #[test]
    fn readback_only_after_import_including_missing_reply_no_replay() {
        for (confirmed, visible, ok) in [
            (true, true, true),
            (false, true, true),
            (false, false, false),
            (true, false, false),
        ] {
            let calls = RefCell::new(vec![]);
            let result = ensure(
                || Ok(()),
                |step| {
                    let mut record = calls.borrow_mut();
                    record.push(step);
                    if step == Import && !confirmed {
                        return Err(Error::new("helperUncertain", "no reply"));
                    }
                    Ok(step == Import || (step == VerifyImport && visible))
                },
            );
            assert_eq!(result.is_ok(), ok);
            assert_eq!(*calls.borrow(), [FindByName, Import, VerifyImport]);
        }
        assert!(
            ensure(
                || Ok(()),
                |step| {
                    assert_eq!(step, FindByName);
                    Ok(true)
                }
            )
            .unwrap()
        );
    }
}
