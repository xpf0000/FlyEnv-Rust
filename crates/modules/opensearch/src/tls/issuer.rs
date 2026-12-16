//! Match the two identities in plugins/opensearch/fork/OpenSearch/tls.ts.
//! The private CA path goes to LibreSSL as a single argument. Only the public
//! certificate and the two newly issued pairs leave the private signing area.
use super::exclusive;
use flyenv_core::files::SiteCredentials;
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use x509_cert::{
    Certificate,
    der::DateTime,
    ext::pkix::{BasicConstraints, KeyUsage},
};

pub(super) struct Issued {
    pub root: Vec<u8>,
    pub node: SiteCredentials,
    pub admin: SiteCredentials,
    pub node_dn: String,
    pub admin_dn: String,
}

fn invalid_ca() -> Error {
    Error::new(
        "tlsCAInvalid",
        "Select a valid RSA CA certificate and its matching unencrypted private key",
    )
}

pub(super) fn deadline(pem: &[u8], now: Duration) -> Result<Duration> {
    if !pem.starts_with(b"-----BEGIN CERTIFICATE-----")
        || pem.windows(11).any(|s| s == b"PRIVATE KEY")
    {
        return Err(invalid_ca());
    }
    let chain = Certificate::load_pem_chain(pem).map_err(|_| invalid_ca())?;
    let [cert] = chain.as_slice() else {
        return Err(invalid_ca());
    };
    let issuer = cert.tbs_certificate();
    let end = issuer.validity().not_after.to_unix_duration();
    if issuer.subject_public_key_info().algorithm.oid.to_string() != "1.2.840.113549.1.1.1"
        || issuer.validity().not_before.to_unix_duration() > now
        || end <= now
        || !issuer
            .get_extension::<BasicConstraints>()
            .map_err(|_| invalid_ca())?
            .is_some_and(|(_, v)| v.ca)
        || issuer
            .get_extension::<KeyUsage>()
            .map_err(|_| invalid_ca())?
            .is_some_and(|(_, v)| !v.key_cert_sign())
    {
        return Err(invalid_ca());
    }
    Ok(end.min(now + Duration::from_secs(365 * 86400)))
}

fn utc(unix: Duration) -> Result<String> {
    let d = DateTime::from_unix_duration(unix).map_err(|_| invalid_ca())?;
    Ok(format!(
        "{:02}{:02}{:02}{:02}{:02}{:02}Z",
        d.year() % 100,
        d.month(),
        d.day(),
        d.hour(),
        d.minutes(),
        d.seconds()
    ))
}

fn hostname() -> Result<String> {
    let result = isolated_output(
        &mut Command::new("/bin/hostname"),
        Duration::from_secs(3),
        check_active,
    )?;
    let name = String::from_utf8_lossy(&result.stdout).trim().to_owned();
    if !result.status.success()
        || name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(Error::new(
            "tlsHostname",
            "The host name cannot be used in a DNS certificate",
        ));
    }
    Ok(name)
}

fn openssl(work: &Path, args: &[&str]) -> Result<()> {
    let mut command = Command::new("/usr/bin/openssl");
    command
        .current_dir(work)
        .env_clear()
        .env("LC_ALL", "C")
        .env("PATH", "/usr/bin:/bin")
        .args(args);
    let result = isolated_output(&mut command, Duration::from_secs(12), check_active)?;
    if !result.status.success() {
        return Err(Error::new(
            "tlsIssue",
            format!(
                "OpenSSL {} failed while issuing OpenSearch certificates",
                args[0]
            ),
        ));
    }
    Ok(())
}

struct Authority<'a> {
    root: &'a [u8],
    key: &'a Path,
    start: String,
    end: String,
}

impl Authority<'_> {
    fn issue(&self, common_name: &str, dns: Option<&str>) -> Result<SiteCredentials> {
        let work = tempfile::tempdir()?;
        let dir = work.path().canonicalize()?;
        let extensions = match dns {
            None => "extendedKeyUsage=clientAuth".to_owned(),
            Some(name) => {
                let extra = if name == "localhost" {
                    String::new()
                } else {
                    format!(",DNS:{name}")
                };
                format!(
                    "extendedKeyUsage=clientAuth,serverAuth\nsubjectAltName=DNS:localhost{extra},IP:127.0.0.1,IP:::1"
                )
            }
        };
        let config = format!(
            "[ca]
default_ca=issuer
[issuer]
database=index
new_certs_dir=.
serial=serial
certificate=ca.pem
default_md=sha256
policy=policy
[policy]
commonName=supplied
[req]
distinguished_name=dn
prompt=no
[dn]
CN={common_name}
[leaf]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
subjectKeyIdentifier=hash
{extensions}
"
        );
        exclusive(&dir.join("issuer.conf"), config.as_bytes(), 0o600)?;
        exclusive(&dir.join("index"), b"", 0o600)?;
        let mut serial = [0; 16];
        getrandom::fill(&mut serial).map_err(|_| invalid_ca())?;
        let serial = format!("01{:032x}\n", u128::from_be_bytes(serial));
        exclusive(&dir.join("serial"), serial.as_bytes(), 0o600)?;
        exclusive(&dir.join("ca.pem"), self.root, 0o600)?;
        openssl(
            &dir,
            &[
                "req",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-sha256",
                "-config",
                "issuer.conf",
                "-keyout",
                "private.pem",
                "-out",
                "leaf.csr",
            ],
        )?;
        openssl(
            &dir,
            &[
                "pkcs8",
                "-topk8",
                "-nocrypt",
                "-in",
                "private.pem",
                "-out",
                "key.pem",
            ],
        )?;
        if self.key.canonicalize()? != self.key || !self.key.symlink_metadata()?.is_file() {
            return Err(invalid_ca());
        }
        openssl(
            &dir,
            &[
                "ca",
                "-batch",
                "-notext",
                "-config",
                "issuer.conf",
                "-extensions",
                "leaf",
                "-keyfile",
                self.key.to_str().ok_or_else(invalid_ca)?,
                "-startdate",
                &self.start,
                "-enddate",
                &self.end,
                "-in",
                "leaf.csr",
                "-out",
                "leaf.pem",
            ],
        )?;
        let pair = SiteCredentials::read(
            &dir,
            &dir.join("leaf.pem"),
            &dir.join("key.pem"),
            "OpenSearch",
        )?;
        work.close()?;
        Ok(pair)
    }
}

pub(super) fn issue(ca_cert: &Path, ca_key: &Path) -> Result<Issued> {
    let work = tempfile::tempdir()?;
    if !ca_cert.try_exists()? || !ca_key.try_exists()? {
        return Err(Error::new(
            "tlsCAMissing",
            "CA certificate or private key file not found.",
        ));
    }
    let root =
        SiteCredentials::read(work.path(), ca_cert, ca_key, "OpenSearch CA").map_err(|error| {
            if error.code == "certificate" {
                invalid_ca()
            } else {
                error
            }
        })?;
    if root.key.windows(9).any(|w| w == b"ENCRYPTED") {
        return Err(invalid_ca());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| invalid_ca())?;
    let authority = Authority {
        root: &root.chain,
        key: ca_key,
        start: utc(now.saturating_sub(Duration::from_secs(60)))?,
        end: utc(deadline(&root.chain, now)?)?,
    };
    let id = getrandom::u64().map_err(|_| invalid_ca())?;
    let node = format!("FlyEnv-OpenSearch-Node-{id:016x}");
    let admin = format!("FlyEnv-OpenSearch-Admin-{id:016x}");
    let node_pair = authority.issue(&node, Some(&hostname()?))?;
    let admin_pair = authority.issue(&admin, None)?;
    let current = SiteCredentials::read(work.path(), ca_cert, ca_key, "OpenSearch CA")?;
    work.close()?;
    if current.chain != root.chain || current.key != root.key {
        return Err(invalid_ca());
    }
    Ok(Issued {
        root: root.chain,
        node: node_pair,
        admin: admin_pair,
        node_dn: format!("CN={node}"),
        admin_dn: format!("CN={admin}"),
    })
}
