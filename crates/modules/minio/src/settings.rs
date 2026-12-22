use super::*;
pub const STORED: &str = "<stored-credential>";
pub const USER: &str = "MINIO_ROOT_USER";
pub const PASSWORD: &str = "MINIO_ROOT_PASSWORD";

pub struct Settings {
    pub certs: Option<PathBuf>,
    pub tls: Option<Arc<rustls::ClientConfig>>,
    pub api: u16,
    pub console: Option<u16>,
    pub user: String,
    pub password: String,
    pub env: BTreeMap<String, String>,
}

fn assignment(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.trim().split_once('=')?;
    Some((key.trim(), value.trim()))
}
fn unquote(value: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|s| s.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

pub fn project(text: &str, mut replace: impl FnMut(bool, &str, &str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let active = body.trim_start().strip_prefix('#').unwrap_or(body);
        if let Some((name, original)) = assignment(active)
            && matches!(name, USER | PASSWORD)
            && let Some(equal) = body.find('=')
        {
            let split = equal + 1;
            let value = &body[split..];
            let leading = value.len() - value.trim_start().len();
            let suffix = &value[leading..];
            let trailing = suffix.trim_end().len();
            out.push_str(&body[..split + leading]);
            out.push_str(&replace(body.trim_start().starts_with('#'), name, original));
            out.push_str(&suffix[trailing..]);
            out.push_str(&line[body.len()..]);
        } else {
            out.push_str(line);
        }
    }
    out
}
pub fn masked(text: &str) -> String {
    project(text, |_, _, _| STORED.into())
}
pub fn restored(raw: &str, draft: &str) -> Result<String> {
    let mut prior = BTreeMap::<(bool, String), std::collections::VecDeque<String>>::new();
    project(raw, |commented, k, v| {
        prior
            .entry((commented, k.into()))
            .or_default()
            .push_back(v.into());
        v.into()
    });
    // Identical markers cannot identify a removed duplicate. Never restore a
    // different private value silently when the number of duplicates changed.
    let mut counts = BTreeMap::<(bool, String), usize>::new();
    project(draft, |commented, k, v| {
        *counts.entry((commented, k.into())).or_default() += 1;
        v.into()
    });
    let ambiguous: Vec<_> = prior
        .iter()
        .filter(|(k, seq)| {
            seq.len() > 1
                && counts.get(k).copied().unwrap_or(0) != seq.len()
                && seq.iter().any(|v| Some(v) != seq.front())
        })
        .map(|(k, _)| k.clone())
        .collect();
    let mut missing = false;
    let result = project(draft, |commented, k, v| {
        let key = (commented, k.into());
        if v == STORED && ambiguous.contains(&key) {
            missing = true;
        }
        let previous = prior.get_mut(&key).and_then(|p| p.pop_front());
        if v == STORED {
            previous.unwrap_or_else(|| {
                missing = true;
                String::new()
            })
        } else {
            v.into()
        }
    });
    if missing {
        return Err(Error::new(
            "credential",
            "Enter the MinIO credential explicitly after changing its assignments",
        ));
    }
    Ok(result)
}
// Trust only the chosen local certificate chain. rustls also verifies the
// loopback IP SAN before sending any authenticated S3 request.
fn tls_config(dir: &Path) -> Result<Option<Arc<rustls::ClientConfig>>> {
    use rustls::{
        ClientConfig, RootCertStore,
        pki_types::{CertificateDer, pem::PemObject},
    };
    let invalid = || {
        Error::new(
            "config",
            "Choose a MinIO certificate directory with a valid public.crt and private.key pair",
        )
    };
    if !dir.is_absolute() || !dir.is_dir() || dir.canonicalize()? != dir {
        return Err(invalid());
    }
    let cert = dir.join("public.crt");
    let key = dir.join("private.key");
    if cert.is_symlink() || key.is_symlink() {
        return Err(invalid());
    }
    if !cert.try_exists()? && !key.try_exists()? {
        return Ok(None);
    }
    if !cert.is_file() || !key.is_file() || cert.metadata()?.len() > 1048576 {
        return Err(invalid());
    }
    let mut roots = RootCertStore::empty();
    for item in CertificateDer::pem_file_iter(cert).map_err(|_| invalid())? {
        roots
            .add(item.map_err(|_| invalid())?)
            .map_err(|_| invalid())?;
    }
    if roots.is_empty() {
        return Err(invalid());
    }
    // Keep the workspace's ring provider for this loopback-only client.
    #[expect(
        deprecated,
        reason = "rustls 0.23.49 marks ring as non-PQ; this client uses the existing local TLS stack"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let tls = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(|_| invalid())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Some(Arc::new(tls)))
}
impl Settings {
    pub fn root_enabled(&self) -> bool {
        self.env
            .get("MINIO_API_ROOT_ACCESS")
            .is_none_or(|s| s != "off")
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut env = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, raw) = assignment(line)
                .ok_or_else(|| Error::new("config", "Expected a MinIO configuration assignment"))?;
            let value = unquote(raw);
            if value.chars().any(char::is_control) {
                return Err(Error::new(
                    "config",
                    "Invalid control character in MinIO setting",
                ));
            }
            match name {
                "MINIO_ADDRESS"
                | "MINIO_CONSOLE_ADDRESS"
                | "MINIO_CERTS_DIR"
                | "MINIO_ROOT_USER"
                | "MINIO_ROOT_PASSWORD"
                | "MINIO_SITE_NAME"
                | "MINIO_SITE_REGION"
                | "MINIO_SITE_COMMENT"
                | "MINIO_STORAGE_CLASS_STANDARD"
                | "MINIO_STORAGE_CLASS_RRS"
                | "MINIO_BROWSER"
                | "MINIO_DOMAIN"
                | "MINIO_ETCD_ENDPOINTS"
                | "MINIO_ETCD_PATH_PREFIX"
                | "MINIO_API_REQUESTS_MAX"
                | "MINIO_API_CLUSTER_DEADLINE"
                | "MINIO_API_CORS_ALLOW_ORIGIN"
                | "MINIO_API_REMOTE_TRANSPORT_DEADLINE"
                | "MINIO_API_LIST_QUORUM"
                | "MINIO_API_REPLICATION_PRIORITY"
                | "MINIO_API_REPLICATION_MAX_WORKERS"
                | "MINIO_API_TRANSITION_WORKERS"
                | "MINIO_API_STALE_UPLOADS_EXPIRY"
                | "MINIO_API_STALE_UPLOADS_CLEANUP_INTERVAL"
                | "MINIO_API_DELETE_CLEANUP_INTERVAL"
                | "MINIO_API_ODIRECT"
                | "MINIO_API_ROOT_ACCESS"
                | "MINIO_API_SYNC_EVENTS"
                | "MINIO_API_OBJECT_MAX_VERSIONS" => {}
                _ => {
                    return Err(Error::new(
                        "config",
                        "Unsupported MinIO setting in the local object store",
                    ));
                }
            }
            env.insert(name.to_owned(), value.to_owned());
        }
        if let Some(region) = env.get("MINIO_SITE_REGION")
            && (region.len() > 63
                || region.is_empty()
                || !region
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        {
            return Err(Error::new("config", "Invalid MinIO region"));
        }
        if env
            .get("MINIO_ETCD_ENDPOINTS")
            .is_some_and(|v| v.contains('@'))
        {
            return Err(Error::new(
                "config",
                "Use etcd endpoints without embedded credentials",
            ));
        }
        let certs = env
            .remove("MINIO_CERTS_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let tls = certs.as_deref().map(tls_config).transpose()?.flatten();
        let user = env.remove(USER).filter(|s| s.len() >= 3).ok_or_else(|| {
            Error::new(
                "credential",
                "MinIO needs a root access key of at least three characters",
            )
        })?;
        let password = env
            .remove(PASSWORD)
            .filter(|s| s.len() >= 8)
            .ok_or_else(|| {
                Error::new(
                    "credential",
                    "MinIO needs a root secret of at least eight characters",
                )
            })?;
        if [user.as_str(), password.as_str()]
            .iter()
            .any(|v| v.len() > 4096 || *v == STORED || !v.bytes().all(|c| (32..=126).contains(&c)))
            || user.contains(['/', ',', ' '])
        {
            return Err(Error::new("credential", "Invalid MinIO root credential"));
        }
        let port = |value: Option<String>, fallback: u16| -> Result<u16> {
            let Some(v) = value.filter(|v| !v.is_empty()) else {
                return Ok(fallback);
            };
            let number = v
                .strip_prefix("127.0.0.1:")
                .or_else(|| v.strip_prefix("localhost:"))
                .or_else(|| v.strip_prefix(':'))
                .unwrap_or(&v);
            number
                .parse::<u16>()
                .ok()
                .filter(|p| *p >= 1024)
                .ok_or_else(|| Error::new("listen", "Use a nonprivileged loopback port"))
        };
        let api = port(env.remove("MINIO_ADDRESS"), 9000)?;
        let console = port(
            env.remove("MINIO_CONSOLE_ADDRESS")
                .filter(|v| v.contains(':') || v.bytes().all(|c| c.is_ascii_digit())),
            9001,
        )?;
        let browser = match env.remove("MINIO_BROWSER").as_deref() {
            None | Some("on") => true,
            Some("off") => false,
            _ => return Err(Error::new("config", "MINIO_BROWSER must be on or off")),
        };
        if browser && api == console {
            return Err(Error::new("listen", "Use different S3 and Console ports"));
        }
        Ok(Self {
            api,
            certs,
            tls,
            console: browser.then_some(console),
            user,
            password,
            env,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn form_fields_and_listener_regressions() {
        let raw = "MINIO_ROOT_USER=account\nMINIO_ROOT_PASSWORD=local=only\nMINIO_ADDRESS=:9900\nMINIO_SITE_REGION=us-west-1\nMINIO_API_REQUESTS_MAX=12\n";
        for (address, expected) in [("'9015'", 9015), (":9015", 9015), ("bad", 9001), ("", 9001)] {
            let cfg = Settings::parse(&format!(
                "{raw}MINIO_CONSOLE_ADDRESS=9012\nMINIO_CONSOLE_ADDRESS={address}"
            ))
            .unwrap();
            assert_eq!((cfg.api, cfg.console), (9900, Some(expected)));
            assert_eq!(cfg.env["MINIO_API_REQUESTS_MAX"], "12");
            assert_eq!(cfg.env["MINIO_SITE_REGION"], "us-west-1");
        }
        for invalid in [
            "MINIO_ADDRESS=0.0.0.0:9999",
            "MINIO_ETCD_ENDPOINTS=http://name:pwd@localhost",
            "MINIO_CONFIG_ENV_FILE=/tmp/other",
            "MINIO_SITE_REGION=a/b",
        ] {
            assert!(Settings::parse(&format!("{raw}{invalid}")).is_err());
        }
    }
    #[test]
    fn mask_roundtrip_preserves_quotes_equals_comments_whitespace_and_crlf() {
        let original = "# MINIO_ROOT_USER = note\r\nMINIO_ROOT_USER = account\r\nMINIO_ROOT_PASSWORD=  \"private=credential \"  \r\n";
        let public = masked(original);
        assert!(
            !public.contains("private") && !public.contains("account") && !public.contains("note")
        );
        assert_eq!(restored(original, &public).unwrap(), original);
        let parsed = Settings::parse(original).unwrap();
        assert_eq!(parsed.password, "private=credential ");
        let duplicate = "MINIO_ROOT_USER=first\nMINIO_ROOT_USER=second\n";
        assert!(restored(duplicate, "MINIO_ROOT_USER=<stored-credential>\n").is_err());
    }
}
