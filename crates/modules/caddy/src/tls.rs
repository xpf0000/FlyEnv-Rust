//! Admit TLS only for the selected Site registrations and their staged credentials.
use super::{SiteConfiguration, document::quote};
use flyenv_core::files::SiteCredentials;
use flyenv_platform::command::command_output;
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    net::{Ipv4Addr, SocketAddr},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub(super) type Revision = [u8; 32];

pub(super) struct Snapshots {
    files: BTreeMap<String, SiteCredentials>,
    pub revision: Revision,
}

pub(super) fn snapshot(root: &Path, sites: &SiteConfiguration, engine: &str) -> Result<Snapshots> {
    let mut files = BTreeMap::new();
    let mut digest = Sha256::new();
    digest.update(sites.content.as_bytes());
    for site in &sites.tls {
        if let Some((chain, key)) = &site.credentials {
            let pair = SiteCredentials::read(root, chain, key, engine)?;
            digest.update(Sha256::digest(&pair.chain));
            digest.update(Sha256::digest(&pair.key));
            files.insert(site.id.clone(), pair);
        }
    }
    Ok(Snapshots {
        files,
        revision: digest.finalize().into(),
    })
}

pub(super) struct Tls {
    pub probes: Vec<Probe>,
    pub names: BTreeMap<SocketAddr, BTreeSet<String>>,
    explicit: BTreeSet<(PathBuf, PathBuf)>,
    supplied: BTreeSet<String>,
    internal: BTreeSet<String>,
}

#[derive(Clone)]
pub(super) struct Probe {
    pub address: SocketAddr,
    host: String,
    certificate: PathBuf,
}

fn write_pem(path: &Path, body: &[u8]) -> Result<()> {
    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(body)?;
    Ok(())
}

/// The engine uses its own storage by pathname after the preflight process exits.
pub(super) fn check_storage(root: &Path) -> Result<()> {
    let invalid = || {
        Error::new(
            "ownership",
            "Caddy TLS storage contains a linked or special entry",
        )
    };
    if root.canonicalize()? != root || !fs::symlink_metadata(root)?.is_dir() {
        return Err(invalid());
    }
    let mut directories = vec![root.to_owned()];
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() {
                directories.push(entry.path());
            } else if !metadata.is_file() || metadata.nlink() != 1 {
                return Err(invalid());
            }
        }
    }
    for name in [
        "root.crt",
        "root.key",
        "intermediate.crt",
        "intermediate.key",
    ] {
        let path = root.join("pki/authorities/local").join(name);
        if path.try_exists()? && !fs::symlink_metadata(path)?.is_file() {
            return Err(invalid());
        }
    }
    Ok(())
}

fn certificate_names(cert: &Path, names: &[String]) -> Result<()> {
    // The macOS system LibreSSL tool lacks x509 -checkhost. Extract the DNS
    // Subject Alternative Names from the decoded leaf in the private snapshot.
    let reply = command_output(
        Command::new("/usr/bin/openssl")
            .env_clear()
            .env("LC_ALL", "C")
            .args(["x509", "-text", "-noout", "-in"])
            .arg(cert),
        Duration::from_secs(4),
    )?;
    if !reply.status.success() {
        return Err(Error::new(
            "certificate",
            "Cannot read the site's certificate names",
        ));
    }
    let output = String::from_utf8_lossy(&reply.stdout);
    let mut lines = output.lines();
    let candidates = if let Some(header) = lines.find(|line| {
        line.trim_start()
            .starts_with("X509v3 Subject Alternative Name:")
    }) {
        let indent = header.len() - header.trim_start().len();
        lines
            .take_while(|line| line.len() - line.trim_start().len() > indent)
            .flat_map(|line| line.split(','))
            .filter_map(|name| name.trim().strip_prefix("DNS:"))
            .map(str::to_ascii_lowercase)
            .collect::<BTreeSet<_>>()
    } else {
        BTreeSet::new()
    };
    for name in names {
        let name = name.trim_end_matches('.');
        let wildcard = name
            .split_once('.')
            .filter(|(label, _)| *label != "*")
            .map(|(_, suffix)| format!("*.{suffix}"));
        if !candidates.contains(name)
            && !wildcard.is_some_and(|wildcard| candidates.contains(&wildcard))
        {
            return Err(Error::new(
                "certificate",
                format!("The site certificate does not cover {name}"),
            ));
        }
    }
    Ok(())
}

impl Tls {
    pub fn prepare(
        storage: &Path,
        directory: &Path,
        sites: &SiteConfiguration,
        snapshots: Snapshots,
    ) -> Result<(Self, String)> {
        let mut out = Self {
            probes: Vec::new(),
            names: BTreeMap::new(),
            explicit: BTreeSet::new(),
            supplied: BTreeSet::new(),
            internal: BTreeSet::new(),
        };
        let mut content = sites.content.clone();
        for site in &sites.tls {
            let address = (Ipv4Addr::LOCALHOST, site.port).into();
            out.names
                .entry(address)
                .or_default()
                .extend(site.names.iter().cloned());
            let certificate = if let Some(pair) = snapshots.files.get(&site.id) {
                let cert = directory.join(format!("site-{}.crt", site.id));
                let key = directory.join(format!("site-{}.key", site.id));
                write_pem(&cert, &pair.chain)?;
                certificate_names(&cert, &site.names)?;
                write_pem(&key, &pair.key)?;
                content = content
                    .replace(&format!(r#""__flyenv_cert_{}__""#, site.id), &quote(&cert)?)
                    .replace(&format!(r#""__flyenv_key_{}__""#, site.id), &quote(&key)?);
                out.explicit.insert((cert.clone(), key));
                out.supplied.extend(site.names.iter().cloned());
                cert
            } else {
                out.internal.extend(site.names.iter().cloned());
                storage.join("pki/authorities/local/root.crt")
            };
            out.probes.extend(site.names.iter().map(|name| Probe {
                address,
                host: name.strip_prefix("*.").map_or_else(
                    || name.to_owned(),
                    |suffix| format!("flyenv-tls-probe.{suffix}"),
                ),
                certificate: certificate.clone(),
            }));
        }
        if !out.internal.is_disjoint(&out.supplied) {
            return Err(Error::new(
                "certificate",
                "Use the same certificate mode for a hostname across listeners",
            ));
        }
        Ok((out, content))
    }

    pub fn configure_server(
        &self,
        server: &mut Value,
        addresses: &BTreeSet<SocketAddr>,
    ) -> Result<()> {
        let allowed = addresses
            .iter()
            .flat_map(|address| &self.names[address])
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let routes = server["routes"].as_array().ok_or_else(invalid)?;
        let mut active = BTreeSet::new();
        for route in routes {
            let sets = route["match"]
                .as_array()
                .filter(|sets| !sets.is_empty())
                .ok_or_else(invalid)?;
            for rule in sets {
                let names = rule["host"]
                    .as_array()
                    .filter(|names| !names.is_empty())
                    .ok_or_else(invalid)?;
                for name in names {
                    let name = name
                        .as_str()
                        .filter(|name| allowed.contains(name))
                        .ok_or_else(invalid)?;
                    active.insert(name);
                }
            }
        }
        if active != allowed {
            return Err(invalid());
        }
        let skip = allowed
            .iter()
            .copied()
            .filter(|name| self.supplied.contains(*name))
            .collect::<Vec<_>>();
        // Caddy's "auto_https off" also disables private issuance. Allow only the
        // approved internal names here and keep redirects and QUIC disabled.
        server["automatic_https"] = json!({
            "disable": skip.len() == allowed.len(),
            "disable_redirects": true,
            "skip_certificates": skip,
        });
        server["protocols"] = json!(["h1", "h2"]);
        Ok(())
    }

    pub fn approve(&self, config: &mut Value) -> Result<()> {
        if self.probes.is_empty() {
            if config.pointer("/apps/tls").is_some() {
                return Err(invalid());
            }
            return Ok(());
        }
        let tls = config
            .pointer("/apps/tls")
            .and_then(Value::as_object)
            .ok_or_else(invalid)?;
        if tls
            .keys()
            .any(|field| !matches!(field.as_str(), "certificates" | "automation"))
        {
            return Err(invalid());
        }
        let mut loaders = BTreeSet::new();
        if let Some(certificates) = tls.get("certificates") {
            let files = certificates
                .as_object()
                .filter(|item| item.len() == 1)
                .and_then(|rows| rows.get("load_files"))
                .and_then(Value::as_array)
                .ok_or_else(invalid)?;
            for loader in files {
                let cert = loader["certificate"]
                    .as_str()
                    .map(PathBuf::from)
                    .ok_or_else(invalid)?;
                let key = loader["key"]
                    .as_str()
                    .map(PathBuf::from)
                    .ok_or_else(invalid)?;
                loaders.insert((cert, key));
            }
        }
        if loaders != self.explicit {
            return Err(invalid());
        }
        let policies = match tls.get("automation") {
            None => &[][..],
            Some(automation) => automation
                .as_object()
                .filter(|item| item.len() == 1)
                .and_then(|item| item.get("policies"))
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .ok_or_else(invalid)?,
        };
        let mut issued_internally = BTreeSet::new();
        for policy in policies {
            if policy.as_object().is_none_or(|obj| {
                obj.keys()
                    .any(|name| !matches!(name.as_str(), "subjects" | "issuers"))
            }) {
                return Err(invalid());
            }
            let names = policy["subjects"]
                .as_array()
                .filter(|names| !names.is_empty())
                .ok_or_else(invalid)?;
            for name in names {
                let name = name.as_str().ok_or_else(invalid)?;
                match policy.get("issuers") {
                    Some(issuers)
                        if issuers == &json!([{"module": "internal"}])
                            && self.internal.contains(name) =>
                    {
                        issued_internally.insert(name);
                    }
                    None if self.supplied.contains(name) => {}
                    _ => return Err(invalid()),
                }
            }
        }
        if !issued_internally
            .iter()
            .copied()
            .eq(self.internal.iter().map(String::as_str))
        {
            return Err(invalid());
        }
        if !self.internal.is_empty() {
            // Caddy 2.8 need not emit pki for a scoped internal issuer even with skip_install_trust.
            config["apps"]["pki"]["certificate_authorities"]["local"]["install_trust"] =
                false.into();
        }
        Ok(())
    }
}

impl Probe {
    pub fn ready(&self, marker: &str) -> bool {
        if self.certificate.canonicalize().ok().as_ref() != Some(&self.certificate)
            || !self.certificate.is_file()
        {
            return false;
        }
        let mut curl = Command::new("/usr/bin/curl");
        curl.env_clear()
            .args([
                "-q",
                "--noproxy",
                "*",
                "--max-time",
                "0.6",
                "--fail",
                "--silent",
                "--cacert",
            ])
            .arg(&self.certificate)
            .arg("--resolve")
            .arg(format!("{}:{}:127.0.0.1", self.host, self.address.port()))
            .arg(format!(
                "https://{}:{}{marker}",
                self.host,
                self.address.port()
            ));
        command_output(&mut curl, Duration::from_millis(900))
            .is_ok_and(|reply| reply.status.success() && reply.stdout == marker.as_bytes())
    }
}

fn invalid() -> Error {
    Error::new(
        "certificate",
        "TLS configuration does not match the registered local sites",
    )
}
