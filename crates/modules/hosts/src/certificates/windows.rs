//! Windows automatic certificates use the application's existing RustCrypto
//! libraries. No executable is looked up through PATH or unpacked as SYSTEM.
use super::{CA, CA_CERT, CA_KEY, Error, Result, issuer_matches};
use flyenv_platform::command::check_active;
use getrandom::{SysRng, rand_core::UnwrapErr};
use rsa::{
    RsaPrivateKey, RsaPublicKey,
    pkcs1::DecodeRsaPrivateKey,
    pkcs1v15::{Signature, SigningKey, VerifyingKey},
    pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey},
    sha2::Sha256,
    signature::Verifier,
};
use std::{
    fs,
    path::Path,
    str::FromStr,
    time::{Duration, SystemTime},
};
use x509_cert::{
    Certificate, SubjectPublicKeyInfo, TbsCertificate,
    builder::{Builder, CertificateBuilder, profile::BuilderProfile},
    der::{
        Encode, EncodePem,
        asn1::{Ia5String, OctetString},
        pem::LineEnding,
    },
    ext::{
        Extension, ToExtension,
        pkix::{
            AuthorityKeyIdentifier, BasicConstraints, ExtendedKeyUsage, KeyUsage, KeyUsages,
            SubjectAltName, SubjectKeyIdentifier, name::GeneralName,
        },
    },
    name::Name,
    serial_number::SerialNumber,
    spki::SubjectPublicKeyInfoRef,
    time::Validity,
};

fn invalid(_: impl std::fmt::Display) -> Error {
    Error::new(
        "certificate",
        "Could not create or validate the FlyEnv site certificate",
    )
}

// A CN-only local CA and a server-only leaf. The OS trust store is accessed
// separately, only after validating the registered site and both pairs.
struct Profile {
    issuer: Name,
    subject: Name,
    root: bool,
}
impl BuilderProfile for Profile {
    fn get_issuer(&self, _: &Name) -> Name {
        self.issuer.clone()
    }
    fn get_subject(&self) -> Name {
        self.subject.clone()
    }
    fn build_extensions(
        &self,
        key: SubjectPublicKeyInfoRef<'_>,
        issuer: SubjectPublicKeyInfoRef<'_>,
        tbs: &TbsCertificate,
    ) -> x509_cert::builder::Result<Vec<Extension>> {
        let mut ext = Vec::new();
        let usage = if self.root {
            KeyUsages::KeyCertSign | KeyUsages::CRLSign
        } else {
            KeyUsages::DigitalSignature | KeyUsages::KeyEncipherment
        };
        ext.push(
            BasicConstraints {
                ca: self.root,
                path_len_constraint: self.root.then_some(0),
            }
            .to_extension(tbs.subject(), &ext)?,
        );
        ext.push(KeyUsage(usage).to_extension(tbs.subject(), &ext)?);
        ext.push(SubjectKeyIdentifier::try_from(key)?.to_extension(tbs.subject(), &ext)?);
        if !self.root {
            let authority = SubjectKeyIdentifier::try_from(issuer)?;
            ext.push(
                AuthorityKeyIdentifier {
                    key_identifier: Some(authority.0),
                    ..Default::default()
                }
                .to_extension(tbs.subject(), &ext)?,
            );
        }
        Ok(ext)
    }
}

pub(super) fn generate(
    directory: &Path,
    names: Option<&[String]>,
    issuer: Option<&RsaPrivateKey>,
) -> Result<()> {
    check_active()?;
    let root = names.is_none();
    let private = RsaPrivateKey::new(&mut UnwrapErr(SysRng), 2048).map_err(invalid)?;
    check_active()?;
    let signing = SigningKey::<Sha256>::new(issuer.unwrap_or(&private).clone());
    let subject = if root { CA } else { "FlyEnv Local Site" };
    let profile = Profile {
        issuer: Name::from_str(&format!("CN={CA}")).map_err(invalid)?,
        subject: Name::from_str(&format!("CN={subject}")).map_err(invalid)?,
        root,
    };
    let mut serial = [0u8; 16];
    getrandom::fill(&mut serial).map_err(invalid)?;
    serial[15] |= 1;
    let number = SerialNumber::new(&serial).map_err(invalid)?;
    let validity = Validity::from_now(Duration::from_secs(3650 * 86400)).map_err(invalid)?;
    let public = private
        .to_public_key()
        .to_public_key_der()
        .map_err(invalid)?;
    let subject_key = SubjectPublicKeyInfo::try_from(public.as_bytes()).map_err(invalid)?;
    let mut builder =
        CertificateBuilder::new(profile, number, validity, subject_key).map_err(invalid)?;
    if let Some(names) = names {
        let mut san = vec![GeneralName::IpAddress(
            OctetString::new([127, 0, 0, 1]).map_err(invalid)?,
        )];
        for name in names {
            san.push(GeneralName::DnsName(Ia5String::new(name).map_err(invalid)?))
        }
        builder
            .add_extension(&SubjectAltName(san))
            .map_err(invalid)?;
        builder
            .add_extension(&ExtendedKeyUsage(vec![server_auth()]))
            .map_err(invalid)?;
    }
    let cert = builder.build(&signing).map_err(invalid)?;
    let pem = cert.to_pem(LineEnding::LF).map_err(invalid)?;
    let secret = private.to_pkcs8_pem(LineEnding::LF).map_err(invalid)?;
    let (file, key) = if root {
        (CA_CERT, CA_KEY)
    } else {
        ("site.crt", "site.key")
    };
    check_active()?;
    write_secret(&directory.join(key), secret.as_bytes())?;
    fs::write(directory.join(file), pem)?;
    Ok(())
}

fn server_auth() -> x509_cert::der::asn1::ObjectIdentifier {
    x509_cert::der::asn1::ObjectIdentifier::new_unwrap("1.3.6.1.5.5.7.3.1")
}

fn parse(pem: &[u8]) -> Result<Certificate> {
    let mut chain = Certificate::load_pem_chain(pem).map_err(invalid)?;
    if chain.len() != 1 {
        return Err(invalid("chain"));
    }
    chain.pop().ok_or_else(|| invalid("missing"))
}

fn public(cert: &Certificate) -> Result<RsaPublicKey> {
    let der = cert
        .tbs_certificate()
        .subject_public_key_info()
        .to_der()
        .map_err(invalid)?;
    RsaPublicKey::from_public_key_der(&der).map_err(invalid)
}

fn verify_signed(certificate: &Certificate, issuer: &Certificate) -> Result<()> {
    let tbs = certificate.tbs_certificate();
    let now = SystemTime::now();
    if tbs.issuer() != issuer.tbs_certificate().subject()
        || tbs.signature() != certificate.signature_algorithm()
        || certificate.signature_algorithm().oid.to_string() != "1.2.840.113549.1.1.11"
        || now < tbs.validity().not_before.to_system_time()
        || now > tbs.validity().not_after.to_system_time()
    {
        return Err(invalid("issuer or validity"));
    }
    let sig = Signature::try_from(
        certificate
            .signature()
            .as_bytes()
            .ok_or_else(|| invalid("signature"))?,
    )
    .map_err(invalid)?;
    let bytes = tbs.to_der().map_err(invalid)?;
    VerifyingKey::<Sha256>::new(public(issuer)?)
        .verify(&bytes, &sig)
        .map_err(invalid)
}

pub(super) fn verify(leaf: &[u8], ca: &[u8]) -> Result<()> {
    let root = parse(ca)?;
    let site = parse(leaf)?;
    if !issuer_matches(leaf, ca)
        || root.tbs_certificate().subject().to_string() != format!("CN={CA}")
        || !root
            .tbs_certificate()
            .get_extension::<BasicConstraints>()
            .map_err(invalid)?
            .is_some_and(|(_, ext)| ext.ca)
        || !site
            .tbs_certificate()
            .get_extension::<BasicConstraints>()
            .map_err(invalid)?
            .is_some_and(|(_, ext)| !ext.ca)
        || !site
            .tbs_certificate()
            .get_extension::<ExtendedKeyUsage>()
            .map_err(invalid)?
            .is_some_and(|(_, ext)| ext.0.contains(&server_auth()))
    {
        return Err(invalid("certificate profile"));
    }
    verify_signed(&root, &root)?;
    verify_signed(&site, &root)
}

pub(super) struct SiteCredentials {
    pub(super) chain: Vec<u8>,
    pub(super) key: RsaPrivateKey,
}

fn pem(path: &Path, private: bool) -> Result<Vec<u8>> {
    use std::io::Read;
    if path.canonicalize()? != path {
        return Err(invalid("redirected credentials"));
    }
    #[cfg(windows)]
    let file = flyenv_platform::windows_private::open(path, private)?;
    #[cfg(not(windows))]
    let file = {
        let _ = private;
        fs::File::open(path)?
    };
    if !file.metadata()?.is_file() {
        return Err(invalid("file type"));
    }
    let mut result = vec![];
    file.take(1024 * 1024 + 1).read_to_end(&mut result)?;
    if result.len() > 1024 * 1024 {
        return Err(invalid("size"));
    }
    Ok(result)
}
impl SiteCredentials {
    // Imported legacy leaf keys are not created under the managed key ACL.
    // They may keep their original paths, but can never authorize a root.
    pub(super) fn external(certificate: &Path, private_key: &Path) -> Result<()> {
        let chain = pem(certificate, false)?;
        let certificates = Certificate::load_pem_chain(&chain).map_err(invalid)?;
        let leaf = certificates.first().ok_or_else(|| invalid("missing"))?;
        let private = zeroize::Zeroizing::new(pem(private_key, false)?);
        let text = std::str::from_utf8(&private).map_err(invalid)?;
        let key = RsaPrivateKey::from_pkcs8_pem(text)
            .or_else(|_| RsaPrivateKey::from_pkcs1_pem(text))
            .map_err(invalid)?;
        if key.to_public_key() != public(leaf)? {
            return Err(invalid("key mismatch"));
        }
        Ok(())
    }

    pub(super) fn read(_: &Path, certificate: &Path, private_key: &Path, _: &str) -> Result<Self> {
        let chain = pem(certificate, false)?;
        let private = zeroize::Zeroizing::new(pem(private_key, true)?);
        let key = RsaPrivateKey::from_pkcs8_pem(std::str::from_utf8(&private).map_err(invalid)?)
            .map_err(invalid)?;
        if key.to_public_key() != public(&parse(&chain)?)? {
            return Err(invalid("key mismatch"));
        }
        Ok(Self { chain, key })
    }
}

fn write_secret(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    #[cfg(windows)]
    let mut file = flyenv_platform::windows_private::create(path)?;
    #[cfg(unix)]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?
    };
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_automatic_ca_and_leaf_interoperate_and_reject_mixed_files() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().canonicalize().unwrap();
        generate(&path, None, None).unwrap();
        let root = SiteCredentials::read(&path, &path.join(CA_CERT), &path.join(CA_KEY), "FlyEnv")
            .unwrap();
        let names = vec!["local.test".to_owned(), "alias.local.test".to_owned()];
        generate(&path, Some(&names), Some(&root.key)).unwrap();
        let leaf = SiteCredentials::read(
            &path,
            &path.join("site.crt"),
            &path.join("site.key"),
            "FlyEnv",
        )
        .unwrap();
        verify(&leaf.chain, &root.chain).unwrap();
        {
            use rsa::pkcs1::EncodeRsaPrivateKey;
            let previous = path.join("legacy.key");
            let cert = path.join("legacy.crt");
            fs::write(&cert, [leaf.chain.as_slice(), &root.chain].concat()).unwrap();
            fs::write(
                &previous,
                leaf.key.to_pkcs1_pem(LineEnding::LF).unwrap().as_bytes(),
            )
            .unwrap();
            SiteCredentials::external(&cert, &previous).unwrap();
            assert!(SiteCredentials::external(&cert, &path.join(CA_KEY)).is_err());
            assert!(SiteCredentials::read(&path, &cert, &previous, "FlyEnv").is_err());
        }
        assert!(verify(&root.chain, &leaf.chain).is_err());
        assert!(
            SiteCredentials::read(&path, &path.join("site.crt"), &path.join(CA_KEY), "FlyEnv")
                .is_err()
        );
        assert!(write_secret(&path.join(CA_KEY), b"must not replace").is_err());
        let mut forged = parse(&leaf.chain).unwrap().to_der().unwrap();
        *forged.last_mut().unwrap() ^= 1;
        let changed = <Certificate as x509_cert::der::Decode>::from_der(&forged).unwrap();
        assert!(
            verify(
                changed.to_pem(LineEnding::LF).unwrap().as_bytes(),
                &root.chain
            )
            .is_err()
        );
        #[cfg(unix)]
        super::super::openssl(
            &path,
            &[
                "verify",
                "-purpose",
                "sslserver",
                "-check_ss_sig",
                "-CAfile",
                CA_CERT,
                "site.crt",
            ],
            "verify Windows chain",
        )
        .unwrap();
    }
}
