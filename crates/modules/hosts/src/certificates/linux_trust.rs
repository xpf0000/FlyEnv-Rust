//! The site registration has already committed. Pin both reads and the
//! optional single import to the same enrolled Helper and public DER.
use super::*;
use crate::{Sites, split_dns::linux::certificate_helper};
use flyenv_platform::helper::Endpoint;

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
    let root = sites.application_root().canonicalize()?;
    let authority = inspect()?;
    let pid = certificate_helper(&root)?;
    let endpoint = Endpoint::system();
    let directory = root.join("hosts").join(CA_DIR);
    let directory = directory
        .to_str()
        .ok_or_else(|| Error::new("path", "Expected a UTF-8 certificate path"))?;
    let call = |operation, name| {
        check_active()?;
        endpoint
            .call(
                "host",
                operation,
                &[directory, name, &authority.fingerprint],
                Some(pid),
            )
            .map(|(_, reply)| reply)
    };
    let trusted = || {
        let result = call("sslFindCertificate", CA)?;
        match result["stdout"].as_str() {
            Some(CA) => Ok(true),
            Some("") => Ok(false),
            _ => Err(Error::new(
                "certificateTrust",
                "Invalid certificate query result",
            )),
        }
    };
    if trusted()? {
        return Ok(());
    }
    if inspect()?.fingerprint != authority.fingerprint {
        return Err(Error::new(
            "certificateTrust",
            "The FlyEnv root certificate changed",
        ));
    }
    let receipt = call("sslAddTrustedCert", CA_CERT);
    // An interrupted import is never repeated. A new query of the generated
    // trust bundle can independently prove that this exact root is trusted.
    let result = trusted();
    if matches!(result, Ok(true)) {
        return Ok(());
    }
    receipt?;
    result?;
    Err(Error::new(
        "certificateTrust",
        "Linux does not trust the FlyEnv root certificate",
    ))
}
