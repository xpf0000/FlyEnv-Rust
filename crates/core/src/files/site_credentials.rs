//! Read and verify a site certificate and private key as immutable snapshots.
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    process::Command,
    time::Duration,
};

pub struct SiteCredentials {
    pub chain: Vec<u8>,
    pub key: Vec<u8>,
}

impl SiteCredentials {
    pub fn read(work: &Path, certificate: &Path, private_key: &Path, engine: &str) -> Result<Self> {
        let chain = pem(certificate, engine)?;
        let key = pem(private_key, engine)?;
        if public_key(work, &chain, false, engine)? != public_key(work, &key, true, engine)? {
            return Err(Error::new(
                "certificate",
                format!("The {engine} site certificate and key do not match"),
            ));
        }
        Ok(Self { chain, key })
    }
}

fn pem(path: &Path, engine: &str) -> Result<Vec<u8>> {
    use std::os::unix::fs::OpenOptionsExt;
    if path.canonicalize()? != path {
        return Err(Error::new(
            "certificate",
            "The saved credentials path changed",
        ));
    }
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Error::new(
            "certificate",
            "Expected a regular credentials file",
        ));
    }
    let mut data = Vec::new();
    file.take(1024 * 1024 + 1).read_to_end(&mut data)?;
    if data.len() > 1024 * 1024 {
        return Err(Error::new(
            "certificate",
            format!("{engine} credential exceeds 1 MiB"),
        ));
    }
    Ok(data)
}
// Some server checks finish before a listener actually loads its private key.
// Verify only public-key output using the OS OpenSSL tool and private PEM snapshots.
fn public_key(root: &Path, pem: &[u8], private: bool, engine: &str) -> Result<Vec<u8>> {
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    file.write_all(pem)?;
    let mut cmd = Command::new("/usr/bin/openssl");
    cmd.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C");
    if private {
        cmd.args(["pkey", "-pubout", "-passin", "pass:"]);
    } else {
        cmd.args(["x509", "-pubkey", "-noout"]);
    }
    cmd.arg("-in").arg(file.path());
    let output = isolated_output(&mut cmd, Duration::from_secs(4), || Ok(())).map_err(|_| {
        Error::new(
            "certificate",
            format!("The system OpenSSL tool could not validate {engine} site credentials"),
        )
    })?;
    if !output.status.success() || !output.stdout.starts_with(b"-----BEGIN PUBLIC KEY-----") {
        return Err(Error::new(
            "certificate",
            if private {
                format!("Invalid or encrypted {engine} site private key")
            } else {
                format!("Invalid {engine} site certificate")
            },
        ));
    }
    Ok(output.stdout)
}
