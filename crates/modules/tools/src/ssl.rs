//! SSLMake signs local development certificates. Only the root path crosses the bridge.
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::{fs, io::Write, path::Path, process::Command, time::Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    domains: String,
    root: String,
    save_path: String,
}

fn invalid() -> Error {
    Error::new("sslMake", "Cannot generate the certificate")
}

fn prefix() -> Result<String> {
    let mut bytes = [0; 6];
    getrandom::fill(&mut bytes).map_err(|_| invalid())?;
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    Ok(bytes
        .iter()
        .map(|b| alphabet[*b as usize % alphabet.len()] as char)
        .collect())
}

fn openssl(dir: &Path, args: &[&str]) -> Result<()> {
    let output = isolated_output(
        Command::new("/usr/bin/openssl").current_dir(dir).args(args),
        Duration::from_secs(20),
        || Ok(()),
    )?;
    if !output.status.success() {
        return Err(invalid());
    }
    Ok(())
}

// OpenSSL writes only into a private temporary directory. Publish the certificate last.
fn publish(stage: &Path, out: &Path, stem: &str, extensions: &[&str]) -> Result<()> {
    if extensions
        .iter()
        .any(|ext| out.join(format!("{stem}.{ext}")).symlink_metadata().is_ok())
    {
        return Err(invalid());
    }
    for ext in extensions {
        let name = format!("{stem}.{ext}");
        fs::hard_link(stage.join(ext), out.join(name))?;
    }
    Ok(())
}

fn stage_in(dir: &Path) -> Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    Ok(builder.tempdir_in(dir)?)
}

fn create_root(dir: &Path, stem: &str) -> Result<()> {
    if stem.is_empty()
        || !stem
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c))
    {
        return Err(invalid());
    }
    let stage = stage_in(dir)?;
    let path = stage.path();
    fs::write(
        path.join("cnf"),
        "basicConstraints = critical,CA:TRUE\nkeyUsage = critical,keyCertSign,cRLSign\nsubjectKeyIdentifier = hash\nauthorityKeyIdentifier = keyid:always,issuer\n",
    )?;
    openssl(path, &["genrsa", "-out", "key", "2048"])?;
    openssl(
        path,
        &[
            "req",
            "-new",
            "-key",
            "key",
            "-out",
            "csr",
            "-sha256",
            "-subj",
            &format!("/CN=Dev Root CA {stem}"),
        ],
    )?;
    openssl(
        path,
        &[
            "x509", "-req", "-in", "csr", "-signkey", "key", "-out", "crt", "-extfile", "cnf",
            "-sha256", "-days", "3650",
        ],
    )?;
    private_key(path)?;
    publish(path, dir, stem, &["key", "csr", "cnf", "crt"])
}

fn private_key(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir.join("key"), fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn regular(path: &Path) -> Result<()> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn generate(input: Request) -> Result<String> {
    if !cfg!(target_os = "macos") || !Path::new(&input.save_path).is_absolute() {
        return Err(invalid());
    }
    let out = fs::canonicalize(input.save_path)?;
    let domains: Vec<_> = input
        .domains
        .lines()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .collect();
    let first = domains.first().ok_or_else(invalid)?;
    let stem = format!("{}.{}", prefix()?, first.trim_start_matches("*."));
    let mut ext = String::from(
        "authorityKeyIdentifier=keyid,issuer\nbasicConstraints=CA:FALSE\nkeyUsage=digitalSignature, nonRepudiation, keyEncipherment, dataEncipherment\nsubjectAltName=@alt_names\n\n[alt_names]\n",
    );
    for (i, domain) in domains.iter().enumerate() {
        let dns = domain.strip_prefix("*.").unwrap_or(domain);
        if dns.is_empty()
            || !dns
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        {
            return Err(invalid());
        }
        ext.push_str(&format!("DNS.{} = {domain}\n", i + 1));
    }
    ext.push_str("IP.1 = 127.0.0.1\n");
    let root = if input.root.is_empty() {
        out.join(format!("{}.RootCA.crt", prefix()?))
    } else {
        out.join(input.root)
    };
    let parent = root.parent().ok_or_else(invalid)?.canonicalize()?;
    let ca = root
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(invalid)?;
    let name = ca.strip_suffix(".crt").unwrap_or(ca);
    let cert = parent.join(format!("{name}.crt"));
    let key = cert.with_extension("key");
    let serial = cert.with_extension("srl");
    if !cert.try_exists()? {
        if parent != out || cert.is_symlink() || serial.symlink_metadata().is_ok() {
            return Err(invalid());
        }
        create_root(&out, name)?;
    }
    regular(&cert)?;
    regular(&key)?;
    let lock = fs::File::open(&cert)?;
    lock.try_lock().map_err(|_| invalid())?;
    let stage = stage_in(&out)?;
    let path = stage.path();
    fs::write(path.join("ext"), ext)?;
    let existing = serial.try_exists()? || serial.is_symlink();
    if existing {
        regular(&serial)?;
        let old = fs::read_to_string(&serial)?;
        if old.trim().is_empty() || !old.trim().bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        fs::write(path.join("srl"), old)?;
    }
    let crt = cert.to_str().ok_or_else(invalid)?;
    openssl(
        path,
        &[
            "req",
            "-new",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            "key",
            "-out",
            "csr",
            "-sha256",
            "-subj",
            &format!("/CN={stem}"),
        ],
    )?;
    openssl(
        path,
        &[
            "x509",
            "-req",
            "-in",
            "csr",
            "-out",
            "crt",
            "-extfile",
            "ext",
            "-CA",
            crt,
            "-CAkey",
            key.to_str().ok_or_else(invalid)?,
            "-passin",
            "pass:",
            "-CAcreateserial",
            "-CAserial",
            "srl",
            "-sha256",
            "-days",
            "3650",
        ],
    )?;
    openssl(path, &["verify", "-CAfile", crt, "crt"])?;
    private_key(path)?;
    check_active()?;
    let mut next = tempfile::NamedTempFile::new_in(&parent)?;
    next.write_all(&fs::read(path.join("srl"))?)?;
    if existing {
        next.persist(serial).map_err(|e| e.error)?;
    } else {
        next.persist_noclobber(serial).map_err(|e| e.error)?;
    }
    publish(path, &out, &stem, &["ext", "key", "csr", "crt"])?;
    Ok(crt.into())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn issue(out: &Path, root: &Path, domains: &str) -> Result<String> {
        generate(Request {
            save_path: out.display().to_string(),
            root: root.display().to_string(),
            domains: domains.into(),
        })
    }

    #[test]
    fn unsafe_or_ambiguous_input_does_not_write() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path();
        let ca = path.join("Root.crt");
        for domain in [" \n ", "../foo", "site\nDNS.3 = bad", "$(echo bad)", "a/b"] {
            assert!(issue(path, &ca, domain).is_err());
        }
        assert!(issue(path, &path.join("missing/root.crt"), "localhost").is_err());
        assert_eq!(fs::read_dir(path).unwrap().count(), 0);
        fs::write(path.join("Root.csr"), "keep").unwrap();
        assert!(issue(path, &ca, "localhost").is_err());
        assert_eq!(fs::read_dir(path).unwrap().count(), 1);
        assert_eq!(fs::read(path.join("Root.csr")).unwrap(), b"keep");
    }

    #[test]
    fn reuse_protects_originals_and_recovers() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        let out = dir.join("other space");
        fs::create_dir(&out).unwrap();
        let ca = dir.join("My CA.crt");
        assert!(issue(&out, &ca, "localhost").is_err());
        issue(dir, &ca, "  *.mydomain.tld\r\n\n mydomain.tld ").unwrap();
        let serial = ca.with_extension("srl");
        let key = ca.with_extension("key");
        let old = fs::read(&serial).unwrap();
        let backup = dir.join("saved");
        fs::rename(&key, &backup).unwrap();
        assert!(issue(&out, &ca, "localhost").is_err());
        symlink(&backup, &key).unwrap();
        assert!(issue(&out, &ca, "localhost").is_err());
        fs::remove_file(&key).unwrap();
        let other = fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|f| f.path())
            .find(|p| p.extension().is_some_and(|e| e == "key"))
            .unwrap();
        fs::copy(other, &key).unwrap();
        assert!(issue(&out, &ca, "localhost").is_err());
        fs::rename(backup, &key).unwrap();
        assert_eq!(fs::read(&serial).unwrap(), old);
        fs::remove_file(&serial).unwrap();
        symlink(&key, &serial).unwrap();
        assert!(issue(&out, &ca, "localhost").is_err());
        fs::remove_file(&serial).unwrap();
        fs::write(&serial, &old).unwrap();
        let lock = fs::File::open(&ca).unwrap();
        lock.try_lock().unwrap();
        assert!(issue(&out, &ca, "localhost").is_err());
        drop(lock);
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
        issue(&out, &ca, "localhost").unwrap();
        assert_ne!(fs::read(serial).unwrap(), old);
        assert_eq!(fs::read_dir(out).unwrap().count(), 4);
    }
}
