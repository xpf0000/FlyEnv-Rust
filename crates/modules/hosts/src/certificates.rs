use crate::store::{SiteAuthority, SiteDraft};
use flyenv_core::files::{self, SiteCredentials};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use sha2::{Digest, Sha256};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use tempfile::TempDir;
use x509_cert::{Certificate, der::Encode, ext::pkix::BasicConstraints};

const CA: &str = "FlyEnv-Root-CA";
const CA_CERT: &str = "FlyEnv-Root-CA.crt";
const CA_KEY: &str = "FlyEnv-Root-CA.key";
const CA_DIR: &str = "certificates/authority";
const ROOT_CONFIG: &str = "[req]\ndistinguished_name=subject\nprompt=no\nx509_extensions=ca\n\
    [subject]\nCN=FlyEnv-Root-CA\n\
    [ca]\nbasicConstraints=critical,CA:TRUE,pathlen:0\n\
    keyUsage=critical,keyCertSign,cRLSign\nsubjectKeyIdentifier=hash\n";

pub(super) struct Leaf {
    pub certificate: PathBuf,
    pub key: PathBuf,
    pub staged: Option<TempDir>,
}

fn openssl(directory: &Path, args: &[&str], action: &str) -> Result<()> {
    let mut command = Command::new("/usr/bin/openssl");
    command
        .current_dir(directory)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .args(args);
    let status = isolated_output(&mut command, Duration::from_secs(8), check_active)?;
    if !status.status.success() {
        return Err(Error::new("certificate", format!("Cannot {action}")));
    }
    Ok(())
}

fn key_file(path: &Path, root: &Path) -> Result<()> {
    if files::checked_private_file(path, root)?
        .metadata()?
        .permissions()
        .mode()
        & 0o077
        != 0
    {
        return Err(Error::new(
            "certificate",
            "The private certificate key is accessible to others",
        ));
    }
    Ok(())
}

pub(super) fn authority(owner: &ManagedDirectory) -> Result<Option<SiteAuthority>> {
    Ok(public_authority(owner)?.map(|(authority, _)| authority))
}

fn public_authority(owner: &ManagedDirectory) -> Result<Option<(SiteAuthority, Vec<u8>)>> {
    let directory = owner.path.join(CA_DIR);
    if !directory.is_symlink() && !directory.try_exists()? {
        return Ok(None);
    }
    let certificate = files::checked_private_file(&directory.join(CA_CERT), &owner.path)?;
    let data = fs::File::open(&certificate)?;
    use std::io::Read;
    let mut encoded = Vec::new();
    data.take(256 * 1024 + 1).read_to_end(&mut encoded)?;
    let invalid = || Error::new("certificate", "Expected the assigned FlyEnv public root CA");
    if encoded.len() > 256 * 1024 {
        return Err(invalid());
    }
    let chain = Certificate::load_pem_chain(&encoded).map_err(|_| invalid())?;
    let [root] = chain.as_slice() else {
        return Err(invalid());
    };
    if root.tbs_certificate().subject().to_string() != format!("CN={CA}")
        || !root
            .tbs_certificate()
            .get_extension::<BasicConstraints>()
            .map_err(|_| invalid())?
            .is_some_and(|(_, constraints)| constraints.ca)
    {
        return Err(invalid());
    }
    let der = root.to_der().map_err(|_| invalid())?;
    let fingerprint = format!("{:x}", Sha256::digest(&der));
    Ok(Some((
        SiteAuthority {
            certificate,
            fingerprint,
        },
        der,
    )))
}

#[cfg(target_os = "macos")]
pub(crate) mod macos;
#[cfg(target_os = "macos")]
pub(crate) mod registered;
#[cfg(target_os = "macos")]
pub(crate) mod trust;

fn initialize(owner: &ManagedDirectory) -> Result<SiteAuthority> {
    if let Some(authority) = authority(owner)? {
        return Ok(authority);
    }
    let folder = owner.create_subdirectory(Path::new("certificates"))?;
    let temporary = tempfile::Builder::new()
        .prefix("authority-")
        .tempdir_in(&folder)?;
    fs::write(temporary.path().join("root.cnf"), ROOT_CONFIG)?;
    openssl(
        temporary.path(),
        &[
            "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "3650", "-config",
            "root.cnf", "-keyout", CA_KEY, "-out", CA_CERT,
        ],
        "generate the private FlyEnv root CA",
    )?;
    let root_key = files::checked_private_file(&temporary.path().join(CA_KEY), &owner.path)?;
    fs::set_permissions(&root_key, fs::Permissions::from_mode(0o600))?;
    SiteCredentials::read(
        temporary.path(),
        &temporary.path().join(CA_CERT),
        &temporary.path().join(CA_KEY),
        "FlyEnv",
    )?;
    fs::remove_file(temporary.path().join("root.cnf"))?;
    fs::rename(temporary.path(), owner.path.join(CA_DIR))?;
    authority(owner)?.ok_or_else(|| Error::new("certificate", "The FlyEnv root CA is missing"))
}

#[derive(PartialEq)]
pub(super) enum LeafProfile {
    Web,
    Tomcat,
}

pub(super) fn leaf(
    owner: &ManagedDirectory,
    id: &str,
    names: &[String],
    previous: Option<&SiteDraft>,
    profile: LeafProfile,
) -> Result<Leaf> {
    let managed = owner.path.join("certificates/sites");
    if let Some(site) = previous
        && !site.cert.starts_with(&managed)
        && !site.key.starts_with(&managed)
        && site
            .names()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .eq(names.iter().map(String::as_str))
        && let (Ok(certificate), Ok(key)) = (site.cert.canonicalize(), site.key.canonicalize())
        && SiteCredentials::read(&owner.path, &certificate, &key, "FlyEnv").is_ok()
    {
        return Ok(Leaf {
            certificate,
            key,
            staged: None,
        });
    }
    let authority = initialize(owner)?;
    let authority_key = authority.certificate.with_file_name(CA_KEY);
    key_file(&authority_key, &owner.path)?;
    let root_chain = SiteCredentials::read(
        &owner.path,
        &authority.certificate,
        &authority_key,
        "FlyEnv",
    )?
    .chain;
    let web = cfg!(target_os = "macos") && profile == LeafProfile::Web;
    let site_dir = owner.create_subdirectory(&Path::new("certificates/sites").join(id))?;
    let label = serde_json::to_vec(&(authority.fingerprint, names))
        .map_err(|error| Error::new("certificate", error))?;
    let path_string = |path: &Path| {
        path.to_str()
            .map(str::to_owned)
            .ok_or_else(|| Error::new("path", "Expected a UTF-8 certificate path"))
    };
    let authority_path = path_string(&authority.certificate)?;
    let authority_key = path_string(&authority_key)?;
    if let Some(site) = previous
        && let Some(directory) = site.cert.parent()
        && directory.parent() == Some(site_dir.as_path())
        && site.cert == directory.join("site.crt")
        && site.key == directory.join("site.key")
        && matches_leaf(
            directory,
            &label,
            &authority_path,
            web.then_some(&root_chain),
        )
    {
        return Ok(Leaf {
            certificate: site.cert.clone(),
            key: site.key.clone(),
            staged: None,
        });
    }

    let directory = tempfile::Builder::new()
        .prefix("leaf-")
        .tempdir_in(site_dir)?;
    let work = directory.path();
    let mut extensions = String::from(
        "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\n\
         extendedKeyUsage=serverAuth\n",
    );
    if web {
        extensions.push_str("authorityKeyIdentifier=keyid,issuer\n");
    }
    extensions.push_str("subjectAltName=@names\n[names]\nIP.1=127.0.0.1\n");
    use std::fmt::Write;
    for (index, name) in names.iter().enumerate() {
        writeln!(extensions, "DNS.{}={name}", index + 1)?;
    }
    fs::write(work.join("leaf.cnf"), extensions)?;
    fs::write(
        work.join("request.cnf"),
        "[req]\ndistinguished_name=dn\nprompt=no\n[dn]\nCN=FlyEnv Local Site\n",
    )?;
    openssl(
        work,
        &[
            "req",
            "-new",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-sha256",
            "-config",
            "request.cnf",
            "-keyout",
            "site.key",
            "-out",
            "site.csr",
        ],
        "generate the site's private key",
    )?;
    let mut serial = [0u8; 16];
    getrandom::fill(&mut serial).map_err(|error| Error::new("random", error))?;
    let serial = format!("0x{:032x}", u128::from_be_bytes(serial) | 1);
    openssl(
        work,
        &[
            "x509",
            "-req",
            "-in",
            "site.csr",
            "-CA",
            &authority_path,
            "-CAkey",
            &authority_key,
            "-set_serial",
            &serial,
            "-out",
            "site.crt",
            "-extfile",
            "leaf.cnf",
            "-sha256",
            "-days",
            "365",
        ],
        "sign the local site certificate",
    )?;
    let certificate = work.join("site.crt");
    let key = work.join("site.key");
    files::checked_private_file(&key, &owner.path)?;
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600))?;
    openssl(
        work,
        &["verify", "-CAfile", &authority_path, "site.crt"],
        "verify the issued local certificate",
    )?;
    fs::write(work.join("certificate.json"), label)?;
    for file in ["request.cnf", "leaf.cnf", "site.csr"] {
        fs::remove_file(work.join(file))?;
    }
    Ok(Leaf {
        certificate,
        key,
        staged: Some(directory),
    })
}

pub(super) fn unchanged_leaf(directory: &Path, label: &[u8], authority: &str) -> bool {
    matches_leaf(directory, label, authority, None)
}

// Older native leaves lack AKI. Only a managed Web save can replace them.
// Keep the original ownership check for Tomcat's cleanup and rollback.
fn matches_leaf(directory: &Path, label: &[u8], authority: &str, web_root: Option<&[u8]>) -> bool {
    let files_match = || -> Result<bool> {
        let marker = files::checked_private_file(&directory.join("certificate.json"), directory)?;
        let certificate = directory.join("site.crt");
        let key = directory.join("site.key");
        if marker.metadata()?.len() != label.len() as u64 || fs::read(marker)? != label {
            return Ok(false);
        }
        key_file(&key, directory)?;
        let pair = SiteCredentials::read(directory, &certificate, &key, "FlyEnv")?;
        if let Some(root) = web_root
            && !issuer_matches(&pair.chain, root)
        {
            return Ok(false);
        }
        openssl(
            directory,
            &["verify", "-CAfile", authority, "site.crt"],
            "verify the saved local certificate",
        )?;
        Ok(true)
    };
    files_match().unwrap_or(false)
}

fn issuer_matches(leaf: &[u8], root: &[u8]) -> bool {
    use x509_cert::ext::pkix::{AuthorityKeyIdentifier, SubjectKeyIdentifier};
    let (Ok(leaves), Ok(roots)) = (
        Certificate::load_pem_chain(leaf),
        Certificate::load_pem_chain(root),
    ) else {
        return false;
    };
    let ([leaf], [root]) = (leaves.as_slice(), roots.as_slice()) else {
        return false;
    };
    let Ok(Some((_, aki))) = leaf
        .tbs_certificate()
        .get_extension::<AuthorityKeyIdentifier>()
    else {
        return false;
    };
    match root
        .tbs_certificate()
        .get_extension::<SubjectKeyIdentifier>()
    {
        Ok(Some((_, ski))) => aki.key_identifier.as_ref() == Some(&ski.0),
        Ok(None) => {
            aki.authority_cert_serial_number.as_ref()
                == Some(root.tbs_certificate().serial_number())
        }
        Err(_) => false,
    }
}
