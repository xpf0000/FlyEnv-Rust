//! Validate a registered automatic leaf without signing or importing anything.
//! A persisted path, marker or a common name is not a certificate identity.
use super::*;
use crate::Site;
use std::{collections::BTreeSet, io::Read};
use x509_cert::ext::pkix::{SubjectAltName, name::GeneralName};

pub(crate) struct Authority {
    pub fingerprint: String,
    #[cfg(any(test, target_os = "macos"))]
    pub der: Vec<u8>,
}

fn invalid() -> Error {
    Error::new(
        "certificate",
        "The registered automatic certificate no longer matches its FlyEnv root or site",
    )
}

// External credentials can survive an edit of an older automatic registration.
// They continue to work as before but can never select a CA for this operation.
pub(crate) fn assigned_directory<'a>(
    owner: &ManagedDirectory,
    id: &str,
    draft: &'a SiteDraft,
) -> Option<&'a Path> {
    let dir = draft.cert.parent()?;
    let generation = dir.file_name()?.to_str()?.strip_prefix("leaf-")?;
    (draft.use_ssl
        && draft.auto_ssl == Some(true)
        && !generation.is_empty()
        && dir.parent()? == owner.path.join("certificates/sites").join(id)
        && draft.cert == dir.join("site.crt")
        && draft.key == dir.join("site.key"))
    .then_some(dir)
}

fn check_names(pem: &[u8], expected: &BTreeSet<&str>) -> Result<()> {
    let chain = Certificate::load_pem_chain(pem).map_err(|_| invalid())?;
    let [leaf] = chain.as_slice() else {
        return Err(invalid());
    };
    let (_, san) = leaf
        .tbs_certificate()
        .get_extension::<SubjectAltName>()
        .map_err(|_| invalid())?
        .ok_or_else(invalid)?;
    let mut local_ip = false;
    let mut names = BTreeSet::new();
    for name in &san.0 {
        match name {
            GeneralName::DnsName(dns) => {
                names.insert(dns.as_str());
            }
            GeneralName::IpAddress(ip) if ip.as_bytes() == [127, 0, 0, 1] => local_ip = true,
            _ => return Err(invalid()),
        }
    }
    if !local_ip || names.is_empty() || names != *expected {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn check(owner: &ManagedDirectory, site: &Site) -> Result<Option<Authority>> {
    if site.legacy_review {
        return Ok(None);
    }
    let Some(dir) = assigned_directory(owner, &site.id, &site.draft) else {
        return Ok(None);
    };
    let (authority, der) = public_authority(owner)?.ok_or_else(invalid)?;
    let names: BTreeSet<_> = site.draft.names().collect();
    let label = serde_json::to_vec(&(&authority.fingerprint, &names))
        .map_err(|error| Error::new("certificate", error))?;
    let marker = files::checked_private_file(&dir.join("certificate.json"), &owner.path)?;
    let mut bytes = Vec::new();
    fs::File::open(marker)?
        .take(label.len() as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes != label {
        return Err(invalid());
    }

    let root_key = authority.certificate.with_file_name(CA_KEY);
    key_file(&root_key, &owner.path)?;
    key_file(&site.draft.key, &owner.path)?;
    files::checked_private_file(&site.draft.cert, &owner.path)?;
    // Verify only immutable copies of the actual public pair. SiteCredentials
    // checks the two key matches in private files, never passing keys to a caller.
    let temp = TempDir::new()?;
    let work = temp.path();
    let root = SiteCredentials::read(work, &authority.certificate, &root_key, "FlyEnv")?;
    let parsed = Certificate::load_pem_chain(&root.chain).map_err(|_| invalid())?;
    let [ca] = parsed.as_slice() else {
        return Err(invalid());
    };
    if ca.tbs_certificate().issuer() != ca.tbs_certificate().subject()
        || ca.to_der().map_err(|_| invalid())? != der
    {
        return Err(invalid());
    }
    let leaf = SiteCredentials::read(work, &site.draft.cert, &site.draft.key, "FlyEnv")?;
    check_names(&leaf.chain, &names)?;
    #[cfg(windows)]
    windows::verify(&leaf.chain, &root.chain)?;
    #[cfg(unix)]
    {
        fs::write(work.join("ca.crt"), root.chain)?;
        fs::write(work.join("site.crt"), leaf.chain)?;
        openssl(
            work,
            &[
                "verify",
                "-purpose",
                "sslserver",
                "-check_ss_sig",
                "-CAfile",
                "ca.crt",
                "-CApath",
                ".",
                "site.crt",
            ],
            "verify the registered automatic certificate",
        )?;
    }
    Ok(Some(Authority {
        fingerprint: authority.fingerprint,
        #[cfg(any(test, target_os = "macos"))]
        der,
    }))
}

#[cfg(all(test, unix))]
mod tests;
