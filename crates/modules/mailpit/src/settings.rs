use flyenv_core::files;
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, SocketAddrV4},
    path::{Component, Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Settings {
    pub env: BTreeMap<String, String>,
    pub ui: u16,
    pub smtp: u16,
    pub pop3: Option<u16>,
    pub webroot: String,
    pub log: PathBuf,
    pub db: Option<PathBuf>,
}

fn checked_leaf(root: &Path, value: &str, extension: &[&str], subdir: &str) -> Result<PathBuf> {
    let raw = Path::new(value);
    let path = if raw.is_absolute() {
        raw.into()
    } else {
        root.join(raw)
    };
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Expected a private filename"))?;
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or_default();
    if value.chars().any(char::is_control)
        || name.contains(['?', '#', '%'])
        || (parent != root && parent != root.join(subdir))
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        || name.starts_with('.')
        || !extension.contains(&path.extension().and_then(|x| x.to_str()).unwrap_or(""))
        || parent.canonicalize()? != parent
    {
        return Err(Error::new(
            "path",
            format!(
                "Choose a private {} file inside {}",
                extension.join("/"),
                root.display()
            ),
        ));
    }
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(&path, root)?;
    }
    Ok(path)
}

fn port(value: &str) -> Result<u16> {
    value
        .parse::<SocketAddrV4>()
        .ok()
        .filter(|addr| addr.ip() == &Ipv4Addr::LOCALHOST && addr.port() >= 1024)
        .map(|addr| addr.port())
        .ok_or_else(|| Error::new("listen", "Use 127.0.0.1 and an unprivileged port"))
}

const INPUTS: &[&str] = &[
    "MP_UI_AUTH_FILE",
    "MP_UI_TLS_CERT",
    "MP_UI_TLS_KEY",
    "MP_SMTP_AUTH_FILE",
    "MP_SMTP_TLS_CERT",
    "MP_SMTP_TLS_KEY",
    "MP_POP3_AUTH_FILE",
    "MP_POP3_TLS_CERT",
    "MP_POP3_TLS_KEY",
    "MP_TAGS_CONFIG",
];

fn input_file(root: &Path, value: &str) -> Result<PathBuf> {
    let dir = root.join("inputs");
    let path = root.join(value);
    if path.parent() != Some(dir.as_path())
        || dir.canonicalize()? != dir
        || value.chars().any(char::is_control)
    {
        return Err(Error::new(
            "path",
            "Choose an existing private file under mailpit/inputs",
        ));
    }
    files::checked_private_file(&path, root)
}

impl Settings {
    pub fn ports(&self) -> impl Iterator<Item = u16> {
        [self.ui, self.smtp].into_iter().chain(self.pop3)
    }

    pub fn tls(&self, protocol: &str) -> bool {
        self.env.contains_key(&format!("MP_{protocol}_TLS_CERT"))
    }

    pub fn parse(root: &Path, text: &str) -> Result<Self> {
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", "Mailpit directory changed"));
        }
        let mut env = BTreeMap::new();
        for (line_no, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| {
                Error::new(
                    "config",
                    format!("Expected MP_NAME=value at line {}", line_no + 1),
                )
            })?;
            if !key.starts_with("MP_") || value.contains('\0') {
                return Err(Error::new(
                    "config",
                    "Expected an MP_ environment assignment",
                ));
            }
            env.insert(key.to_owned(), value.to_owned());
        }
        for (key, value) in &env {
            let valid = match key.as_str() {
                "MP_UI_BIND_ADDR" | "MP_SMTP_BIND_ADDR" | "MP_POP3_BIND_ADDR" => {
                    port(value).is_ok()
                }
                "MP_DATABASE" | "MP_LOG_FILE" | "MP_WEBROOT" | "MP_LABEL" | "MP_TENANT_ID" => true,
                k if INPUTS.contains(&k) => !value.is_empty(),
                "MP_TAG" => value
                    .split_once('=')
                    .is_some_and(|(tag, filter)| !tag.is_empty() && !filter.is_empty()),
                "MP_MAX_AGE" | "MP_TAGS_DISABLE" | "MP_SMTP_ALLOWED_RECIPIENTS" | "MP_API_CORS" => {
                    true
                }
                "MP_MAX_MESSAGES" | "MP_SMTP_MAX_RECIPIENTS" | "MP_WEBHOOK_LIMIT" => {
                    value.parse::<u32>().is_ok()
                }
                "MP_USE_MESSAGE_DATES"
                | "MP_IGNORE_DUPLICATE_IDS"
                | "MP_QUIET"
                | "MP_VERBOSE"
                | "MP_SMTP_STRICT_RFC_HEADERS"
                | "MP_TAGS_TITLE_CASE" => matches!(value.as_str(), "true" | "false"),
                "MP_SMTP_AUTH_ACCEPT_ANY"
                | "MP_SMTP_REQUIRE_STARTTLS"
                | "MP_SMTP_REQUIRE_TLS"
                | "MP_SMTP_AUTH_ALLOW_INSECURE" => matches!(value.as_str(), "true" | "false"),
                "MP_ALLOW_UNTRUSTED_TLS" | "MP_SMTP_RELAY_ALL" => value == "false",
                "MP_BLOCK_REMOTE_CSS_AND_FONTS"
                | "MP_SMTP_DISABLE_RDNS"
                | "MP_DISABLE_VERSION_CHECK" => value == "true",
                _ => false,
            };
            if !valid {
                return Err(Error::new(
                    "config",
                    format!("Unsupported local capture setting: {key}"),
                ));
            }
        }
        for protocol in ["UI", "SMTP", "POP3"] {
            if env.contains_key(&format!("MP_{protocol}_TLS_CERT"))
                != env.contains_key(&format!("MP_{protocol}_TLS_KEY"))
            {
                return Err(Error::new(
                    "config",
                    format!("Provide both {protocol} certificate and key"),
                ));
            }
        }
        let enabled = |key: &str| env.get(key).is_some_and(|v| v == "true");
        let implicit = enabled("MP_SMTP_REQUIRE_TLS");
        let starttls = enabled("MP_SMTP_REQUIRE_STARTTLS");
        if (implicit && starttls)
            || ((implicit || starttls) && !env.contains_key("MP_SMTP_TLS_CERT"))
        {
            return Err(Error::new(
                "config",
                "Choose one SMTP TLS mode with a certificate and key",
            ));
        }
        if enabled("MP_SMTP_AUTH_ACCEPT_ANY") && env.contains_key("MP_SMTP_AUTH_FILE") {
            return Err(Error::new(
                "config",
                "Choose one SMTP authentication method",
            ));
        }
        let ui = port(
            env.entry("MP_UI_BIND_ADDR".into())
                .or_insert_with(|| "127.0.0.1:8025".into()),
        )?;
        let smtp = port(
            env.entry("MP_SMTP_BIND_ADDR".into())
                .or_insert_with(|| "127.0.0.1:1025".into()),
        )?;
        if ui == smtp {
            return Err(Error::new("listen", "Web and SMTP require different ports"));
        }
        let pop3 = if env.contains_key("MP_POP3_AUTH_FILE") {
            let p = port(
                env.entry("MP_POP3_BIND_ADDR".into())
                    .or_insert_with(|| "127.0.0.1:1110".into()),
            )?;
            if p == ui || p == smtp {
                return Err(Error::new("listen", "POP3 needs a separate port"));
            }
            Some(p)
        } else {
            None
        };
        let raw = env.get("MP_WEBROOT").map(String::as_str).unwrap_or("/");
        let route = raw.trim_matches('/');
        if !raw.starts_with('/')
            || raw.starts_with("//")
            || (!route.is_empty()
                && !route.split('/').all(|part| {
                    !part.is_empty()
                        && part
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                }))
        {
            return Err(Error::new(
                "config",
                "Use a local Web root such as / or /inbox/",
            ));
        }
        let webroot = if route.is_empty() {
            "/".into()
        } else {
            format!("/{route}/")
        };
        env.insert("MP_WEBROOT".into(), webroot.clone());
        for key in [
            "MP_DISABLE_VERSION_CHECK",
            "MP_SMTP_DISABLE_RDNS",
            "MP_BLOCK_REMOTE_CSS_AND_FONTS",
        ] {
            env.insert(key.into(), "true".into());
        }
        let log = checked_leaf(
            root,
            env.get("MP_LOG_FILE")
                .map(String::as_str)
                .unwrap_or("mailpit.log"),
            &["log"],
            "logs",
        )?;
        let db = env
            .get("MP_DATABASE")
            .filter(|s| !s.is_empty())
            .map(|s| checked_leaf(root, s, &["sqlite", "sqlite3", "db"], "data"))
            .transpose()?;
        let settings = Self {
            env,
            ui,
            smtp,
            pop3,
            webroot,
            log,
            db,
        };
        settings.recheck(root)?;
        Ok(settings)
    }
    pub fn recheck(&self, root: &Path) -> Result<()> {
        for key in INPUTS {
            if let Some(value) = self.env.get(*key) {
                input_file(root, value)?;
            }
        }
        checked_leaf(
            root,
            self.log
                .to_str()
                .ok_or_else(|| Error::new("path", "Expected UTF-8 log path"))?,
            &["log"],
            "logs",
        )?;
        if let Some(path) = &self.db {
            checked_leaf(
                root,
                path.to_str()
                    .ok_or_else(|| Error::new("path", "Expected UTF-8 database path"))?,
                &["sqlite", "sqlite3", "db"],
                "data",
            )?;
            for suffix in ["-wal", "-shm", "-journal"] {
                let mut sidecar = path.as_os_str().to_owned();
                sidecar.push(suffix);
                let sidecar = PathBuf::from(sidecar);
                if sidecar.try_exists()? || sidecar.is_symlink() {
                    files::checked_private_file(&sidecar, root)?;
                }
            }
        }
        Ok(())
    }
    pub fn url(&self) -> String {
        format!(
            "{}://127.0.0.1:{}{}",
            if self.tls("UI") { "https" } else { "http" },
            self.ui,
            self.webroot
        )
    }
}
