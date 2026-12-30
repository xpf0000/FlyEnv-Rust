//! One attempt per committed UI registration. No system writes on startup,
//! inspection, import or a legacy save. Retrying always starts with real trust.
use super::{macos, registered::Authority};
use crate::{Sites, store::SiteCertificateTrust};
use flyenv_platform::{command::check_active, elevation, helper::Endpoint};
use flyenv_shared::{Error, Result};

pub(crate) fn ensure(
    sites: &Sites,
    revision: &str,
    id: &str,
    profile: super::LeafProfile,
) -> Result<()> {
    let inspect = || {
        sites
            .registered_for(revision, id, profile)?
            .ok_or_else(|| Error::new("certificate", "The site's automatic certificate changed"))
    };
    let authority = inspect()?;
    trust(
        &authority,
        |der| Ok(matches!(macos::verify(der)?, SiteCertificateTrust::Trusted)),
        || {
            elevation::trust::check_unconfigured(&authority.der)?;
            sites.dns.certificate_helper(sites)
        },
        || Ok(inspect()?.fingerprint),
        |pid, fingerprint| {
            check_active()?;
            elevation::trust::check_unconfigured(&authority.der)?;
            let reply = Endpoint::system()
                .call("host", "trustSiteAuthority", &[fingerprint], Some(pid))
                .map(|(_, reply)| reply == true);
            finish_import(
                reply,
                || {
                    check_active()?;
                    Ok(macos::imported_and_untrusted(&authority.der)?
                        && inspect()?.fingerprint == fingerprint
                        && crate::split_dns::authorized(sites.application_root())? == pid)
                },
                || {
                    check_active()?;
                    elevation::trust::authorize_root(&authority.der)
                },
            )
        },
    )
}

// The existing Helper runs security with a fixed C locale. Only this exact
// noninteractive failure can require a second step in the graphical session.
const NO_INTERACTION: &str = "security: exit status 1: SecTrustSettingsSetTrustSettings: The authorization was denied since no user interaction was possible.";

fn finish_import(
    reply: Result<bool>,
    same_import: impl FnOnce() -> Result<bool>,
    authorize: impl FnOnce() -> Result<()>,
) -> Result<()> {
    match reply {
        Ok(true) => Ok(()),
        Ok(false) => Err(Error::new(
            "certificateTrust",
            "The Helper did not confirm the certificate import",
        )),
        Err(err)
            if err.code == "helperRejected" && err.message == NO_INTERACTION && same_import()? =>
        {
            authorize()
        }
        Err(err) => Err(err),
    }
}

fn trust(
    root: &Authority,
    verify: impl Fn(&[u8]) -> Result<bool>,
    helper: impl FnOnce() -> Result<Option<u32>>,
    current: impl FnOnce() -> Result<String>,
    install: impl FnOnce(u32, &str) -> Result<()>,
) -> Result<()> {
    if verify(&root.der)? {
        return Ok(());
    }
    let Some(pid) = helper()? else { return Ok(()) };
    // A system authorization dialog can stay open while a user edits files.
    // Check the registration again and let the privileged reader independently
    // compare the same DER digest before snapshotting its fixed public file.
    if current()? != root.fingerprint {
        return Err(Error::new(
            "certificateTrust",
            "The FlyEnv root certificate changed",
        ));
    }
    if verify(&root.der)? {
        return Ok(());
    }
    let receipt = install(pid, &root.fingerprint);
    // A lost reply must never replay the write. A positive result from the
    // system trust evaluator is the only evidence that the root is trusted.
    if verify(&root.der)? {
        return Ok(());
    }
    receipt?;
    Err(Error::new(
        "certificateTrust",
        "macOS does not trust the FlyEnv root certificate",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn only_an_authenticated_noninteractive_import_can_request_gui_authorization() {
        let never = || -> Result<()> { panic!("unexpected authorization") };
        let failed = || Err(Error::new("helperRejected", NO_INTERACTION));
        for reply in [
            Ok(false),
            Err(Error::new("helperUncertain", NO_INTERACTION)),
            Err(Error::new("cancelled", NO_INTERACTION)),
            Err(Error::new("helperRejected", "authorization denied")),
            Err(Error::new(
                "helperRejected",
                format!("{NO_INTERACTION} other"),
            )),
        ] {
            assert!(finish_import(reply, || unreachable!(), never).is_err());
        }
        finish_import(Ok(true), || unreachable!(), never).unwrap();
        assert!(finish_import(failed(), || Ok(false), never).is_err());
        assert!(finish_import(failed(), || Err(Error::new("changed", "changed")), never).is_err());
        let calls = Cell::new(0);
        let err = finish_import(
            failed(),
            || Ok(true),
            || {
                calls.set(calls.get() + 1);
                Err(Error::new("cancelled", "cancelled"))
            },
        )
        .unwrap_err();
        assert_eq!(err.code, "cancelled");
        assert_eq!(calls.get(), 1);
        finish_import(failed(), || Ok(true), || Ok(())).unwrap();
    }

    #[test]
    fn no_prompt_or_write_without_a_confirmed_need_and_identity() {
        let root = Authority {
            fingerprint: "expected".into(),
            der: vec![11],
        };
        let fail = || Error::new("cancelled", "cancelled");
        let never = |_, _: &str| -> Result<()> { panic!("unexpected write") };
        trust(
            &root,
            |_| Ok(true),
            || panic!("unexpected enrollment"),
            || unreachable!(),
            never,
        )
        .unwrap();
        assert!(
            trust(
                &root,
                |_| Err(fail()),
                || unreachable!(),
                || unreachable!(),
                never
            )
            .is_err()
        );
        trust(&root, |_| Ok(false), || Ok(None), || unreachable!(), never).unwrap();
        assert!(
            trust(
                &root,
                |_| Ok(false),
                || Err(fail()),
                || unreachable!(),
                never
            )
            .is_err()
        );
        assert!(
            trust(
                &root,
                |_| Ok(false),
                || Ok(Some(10)),
                || Ok("other".into()),
                never
            )
            .is_err()
        );
        assert!(trust(&root, |_| Ok(false), || Ok(Some(10)), || Err(fail()), never).is_err());
        let checked = Cell::new(false);
        trust(
            &root,
            |_| Ok(checked.replace(true)),
            || Ok(Some(10)),
            || Ok(root.fingerprint.clone()),
            never,
        )
        .unwrap();
    }

    #[test]
    fn one_pinned_call_and_independent_verified_outcome_per_attempt() {
        let root = Authority {
            fingerprint: "expected".into(),
            der: vec![11],
        };
        let writes = Cell::new(0);
        let trusted = Cell::new(false);
        let attempt = |imported, reply| {
            trust(
                &root,
                |der| {
                    assert_eq!(der, [11]);
                    Ok(trusted.get())
                },
                || Ok(Some(24)),
                || Ok(root.fingerprint.clone()),
                |pid, fp| {
                    assert_eq!(pid, 24);
                    assert_eq!(fp, "expected");
                    writes.set(writes.get() + 1);
                    trusted.set(imported);
                    if reply {
                        Ok(())
                    } else {
                        Err(Error::new("helperUncertain", "lost"))
                    }
                },
            )
        };
        assert_eq!(attempt(false, false).unwrap_err().code, "helperUncertain");
        assert_eq!(attempt(false, true).unwrap_err().code, "certificateTrust");
        attempt(true, false).unwrap();
        attempt(true, true).unwrap();
        assert_eq!(writes.get(), 3);
    }
}
