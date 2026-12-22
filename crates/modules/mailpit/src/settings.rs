use flyenv_core::files;
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::{Component, Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Settings {
    pub env: BTreeMap<String, String>,
    pub ui: SocketAddr,
    pub smtp: SocketAddr,
    pub pop3: Option<SocketAddr>,
    pub webroot: String,
    pub log: PathBuf,
    pub db: Option<PathBuf>,
}

fn checked_leaf(root: &Path, value: &str, subdir: &str) -> Result<PathBuf> {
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
        || (parent.starts_with(root) && parent != root && !parent.starts_with(root.join(subdir)))
        || (parent == root
            && matches!(
                name,
                "mailpit.conf"
                    | "mailpit.conf.default"
                    | "initialized"
                    | "preferences.json"
                    | "instance.lock"
            ))
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        || name.starts_with('.')
        || parent.canonicalize()? != parent
    {
        return Err(Error::new(
            "path",
            format!(
                "Choose a regular file or use a managed path inside {}",
                root.display()
            ),
        ));
    }
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(&path, parent)?;
    }
    Ok(path)
}

fn endpoint(value: &str) -> Result<SocketAddr> {
    let normalized = if let Some(port) = value.strip_prefix("localhost:") {
        format!("127.0.0.1:{port}")
    } else if value.starts_with(':') {
        format!("0.0.0.0{value}")
    } else {
        value.to_owned()
    };
    normalized
        .parse::<SocketAddr>()
        .ok()
        .filter(|a| a.port() > 0)
        .ok_or_else(|| Error::new("listen", "Expected a bind address and nonzero port"))
}

pub(super) fn probe_address(mut addr: SocketAddr) -> SocketAddr {
    if addr.ip().is_unspecified() {
        addr.set_ip(if addr.is_ipv4() {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        } else {
            IpAddr::V6(Ipv6Addr::LOCALHOST)
        });
    }
    addr
}

impl Settings {
    pub fn endpoints(&self) -> impl Iterator<Item = SocketAddr> {
        [self.ui, self.smtp].into_iter().chain(self.pop3)
    }

    pub fn tls(&self, protocol: &str) -> bool {
        self.env
            .get(&format!("MP_{protocol}_TLS_CERT"))
            .is_some_and(|s| !s.is_empty())
    }

    pub fn parse(root: &Path, text: &str) -> Result<Self> {
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", "Mailpit directory changed"));
        }
        let mut env = BTreeMap::new();
        // The common form is not a whitelist. Keep unknown Mailpit options,
        // duplicate precedence, empty values and embedded equals as in FlyEnv.
        for line in text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("MP_"))
        {
            if line.contains('\0') {
                return Err(Error::new("config", "Invalid environment assignment"));
            }
            let (key, value) = line.split_once('=').unwrap_or((line, ""));
            env.insert(key.to_owned(), value.to_owned());
        }
        env.entry("MP_DISABLE_VERSION_CHECK".into())
            .or_insert_with(|| "true".into());
        let ui = endpoint(
            env.entry("MP_UI_BIND_ADDR".into())
                .or_insert_with(|| "0.0.0.0:8025".into()),
        )?;
        let smtp = endpoint(
            env.entry("MP_SMTP_BIND_ADDR".into())
                .or_insert_with(|| "0.0.0.0:1025".into()),
        )?;
        if ui.port() == smtp.port() {
            return Err(Error::new("listen", "Web and SMTP require different ports"));
        }
        let pop3 = if env.get("MP_POP3_AUTH_FILE").is_some_and(|v| !v.is_empty()) {
            let p = endpoint(
                env.entry("MP_POP3_BIND_ADDR".into())
                    .or_insert_with(|| "0.0.0.0:1110".into()),
            )?;
            if p.port() == ui.port() || p.port() == smtp.port() {
                return Err(Error::new("listen", "POP3 needs a separate port"));
            }
            Some(p)
        } else {
            None
        };
        let raw = env.get("MP_WEBROOT").map(String::as_str).unwrap_or("/");
        let route = raw.trim_matches('/');
        if raw.starts_with("//")
            || (!route.is_empty()
                && !route.split('/').all(|part| {
                    !matches!(part, "" | "." | "..")
                        && part.bytes().all(|b| {
                            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')
                        })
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
        let log = checked_leaf(
            root,
            env.get("MP_LOG_FILE")
                .filter(|s| !s.is_empty())
                .map(String::as_str)
                .unwrap_or("mailpit.log"),
            "logs",
        )?;
        let db = env
            .get("MP_DATABASE")
            .filter(|s| !s.is_empty() && !s.starts_with("http://") && !s.starts_with("https://"))
            .map(|s| checked_leaf(root, s, "data"))
            .transpose()?;
        if db.as_ref() == Some(&log) {
            return Err(Error::new(
                "path",
                "Database and log must use separate files",
            ));
        }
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
        checked_leaf(
            root,
            self.log
                .to_str()
                .ok_or_else(|| Error::new("path", "Expected UTF-8 log path"))?,
            "logs",
        )?;
        if let Some(path) = &self.db {
            checked_leaf(
                root,
                path.to_str()
                    .ok_or_else(|| Error::new("path", "Expected UTF-8 database path"))?,
                "data",
            )?;
            for suffix in ["-wal", "-shm", "-journal"] {
                let mut sidecar = path.as_os_str().to_owned();
                sidecar.push(suffix);
                let sidecar = PathBuf::from(sidecar);
                if sidecar.try_exists()? || sidecar.is_symlink() {
                    files::checked_private_file(&sidecar, path.parent().unwrap_or(root))?;
                }
            }
        }
        Ok(())
    }
    pub fn url(&self) -> String {
        format!(
            "{}://{}{}",
            if self.tls("UI") { "https" } else { "http" },
            probe_address(self.ui),
            self.webroot
        )
    }
}
