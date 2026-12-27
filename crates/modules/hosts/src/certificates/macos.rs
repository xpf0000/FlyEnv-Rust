//! Read the System keychain and evaluate SSL trust independently. Both checks
//! use the same public, validated snapshot and never install a certificate.
use super::{CA, public_authority};
use crate::store::SiteCertificateTrust;
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde::Serialize;
use std::{io::Write, process::Command, time::Duration};
use x509_cert::{Certificate, der::Encode};

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Membership {
    Present,
    Absent,
    Other,
}

#[derive(Serialize)]
pub(crate) struct Status {
    // A failed command has no verdict. Never report it as a negative answer.
    trust: Option<SiteCertificateTrust>,
    keychain: Option<Membership>,
}

fn security() -> Command {
    let mut command = Command::new("/usr/bin/security");
    command
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C");
    command
}

fn trust_result(code: Option<i32>, out: &[u8], err: &[u8]) -> Result<SiteCertificateTrust> {
    if code == Some(0) {
        return Ok(SiteCertificateTrust::Trusted);
    }
    if code == Some(1)
        && [out, err].into_iter().any(|output| {
            output
                .split(|byte| *byte == b'\n')
                .any(|line| line == b"Cert Verify Result: CSSMERR_TP_NOT_TRUSTED")
        })
    {
        return Ok(SiteCertificateTrust::Untrusted);
    }
    Err(Error::new(
        "certificateTrust",
        "macOS could not evaluate the FlyEnv certificate trust",
    ))
}

pub(super) fn verify(der: &[u8]) -> Result<SiteCertificateTrust> {
    let mut snapshot = tempfile::NamedTempFile::new()?;
    snapshot.write_all(der)?;
    let result = isolated_output(
        security()
            .args(["verify-cert", "-L", "-l", "-p", "ssl", "-c"])
            .arg(snapshot.path()),
        Duration::from_secs(8),
        check_active,
    )?;
    trust_result(result.status.code(), &result.stdout, &result.stderr)
}

fn membership(code: Option<i32>, pem: &[u8], der: &[u8]) -> Result<Membership> {
    let failure = || {
        Error::new(
            "certificateKeychain",
            "Cannot check the macOS System keychain",
        )
    };
    match code {
        Some(44) => return Ok(Membership::Absent),
        Some(0) if pem.trim_ascii().is_empty() => return Ok(Membership::Absent),
        Some(0) => {}
        _ => return Err(failure()),
    }
    // Multiple applications or data roots can generate the same common name.
    let certificates = Certificate::load_pem_chain(pem).map_err(|_| failure())?;
    if certificates.is_empty() {
        return Err(failure());
    }
    for certificate in certificates {
        if certificate.to_der().map_err(|_| failure())? == der {
            return Ok(Membership::Present);
        }
    }
    Ok(Membership::Other)
}

fn system_keychain(der: &[u8]) -> Result<Membership> {
    let result = isolated_output(
        security().args([
            "find-certificate",
            "-a",
            "-c",
            CA,
            "-p",
            "/Library/Keychains/System.keychain",
        ]),
        Duration::from_secs(20),
        check_active,
    )?;
    membership(result.status.code(), &result.stdout, der)
}

pub(super) fn imported_and_untrusted(der: &[u8]) -> Result<bool> {
    Ok(system_keychain(der)? == Membership::Present
        && matches!(verify(der)?, SiteCertificateTrust::Untrusted))
}

pub(crate) fn system_trust(owner: &ManagedDirectory) -> Result<SiteCertificateTrust> {
    let Some((_, der)) = public_authority(owner)? else {
        return Ok(SiteCertificateTrust::Missing);
    };
    verify(&der)
}

pub(crate) fn inspect(owner: &ManagedDirectory) -> Result<Status> {
    let Some((_, der)) = public_authority(owner)? else {
        return Ok(Status {
            trust: Some(SiteCertificateTrust::Missing),
            keychain: None,
        });
    };
    let keychain = system_keychain(&der).ok();
    check_active()?;
    let trust = verify(&der).ok();
    check_active()?;
    Ok(Status { trust, keychain })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_and_untrusted_are_distinct_from_command_errors() {
        assert_eq!(membership(Some(44), b"", &[]).unwrap(), Membership::Absent);
        assert_eq!(membership(Some(0), b"", &[]).unwrap(), Membership::Absent);
        assert!(membership(Some(1), b"", &[]).is_err());
        assert!(membership(None, b"", &[]).is_err());
        assert!(membership(Some(0), b"malformed", &[]).is_err());
        let untrusted = b"Cert Verify Result: CSSMERR_TP_NOT_TRUSTED\n";
        assert!(matches!(
            trust_result(Some(1), b"", untrusted),
            Ok(SiteCertificateTrust::Untrusted)
        ));
        assert!(matches!(
            trust_result(Some(0), b"", b""),
            Ok(SiteCertificateTrust::Trusted)
        ));
        assert!(trust_result(Some(1), b"", b"verification failed").is_err());
        assert!(trust_result(Some(44), untrusted, b"").is_err());
        assert!(trust_result(None, b"", b"").is_err());
    }

    #[test]
    fn keychain_matches_the_public_certificate_not_just_its_name() {
        let generate = || {
            let home = tempfile::tempdir().unwrap();
            let owner = ManagedDirectory::open(home.path(), "hosts").unwrap();
            let cert = super::super::initialize(&owner).unwrap();
            let (_, der) = public_authority(&owner).unwrap().unwrap();
            (std::fs::read(cert.certificate).unwrap(), der)
        };
        let (mut other, _) = generate();
        let (expected, der) = generate();
        assert_eq!(
            membership(Some(0), &other, &der).unwrap(),
            Membership::Other
        );
        other.extend_from_slice(&expected);
        assert_eq!(
            membership(Some(0), &other, &der).unwrap(),
            Membership::Present
        );
    }
}
