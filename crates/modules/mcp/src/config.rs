use super::*;
use flyenv_shared::preferences;
use std::collections::BTreeMap;
use url::Url;

const FILE: &str = "mcp.json";
#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Config {
    pub auto_start: bool,
    independent_service: bool,
    transport: Value,
    pub host: String,
    pub port: u16,
    pub token: String,
    pub enabled_tools: Vec<String>,
    pub approval: BTreeMap<String, String>,
    pub allow_remote: bool,
    pub allowed_origins: Vec<String>,
    pub mask_secrets: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_start: false,
            independent_service: false,
            transport: json!({"http":true,"stdio":false}),
            host: "127.0.0.1".into(),
            port: 7682,
            token: String::new(),
            enabled_tools: CATALOG.defaults.clone(),
            approval: CATALOG.approval.clone(),
            allow_remote: false,
            allowed_origins: Vec::new(),
            mask_secrets: false,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Approval {
    name: String,
    policy: String,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Patch {
    auto_start: Option<bool>,
    independent_service: Option<bool>,
    host: Option<String>,
    port: Option<u16>,
    regenerate: Option<bool>,
    approval: Option<Approval>,
    allow_remote: Option<bool>,
    allowed_origins: Option<Vec<String>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Enable {
    names: Vec<String>,
    enabled: bool,
}

fn invalid() -> Error {
    Error::new("argument", "Invalid MCP settings")
}
fn origins(values: Vec<String>) -> Result<Vec<String>> {
    let error = || Error::new("origin", "mcp.invalidBrowserOrigin");
    let mut out = Vec::new();
    for raw in values {
        let url = Url::parse(&raw).map_err(|_| error())?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none_or(|h| h.contains('*'))
            || !url.username().is_empty()
            || url.password().is_some()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(error());
        }
        let origin = url.origin().ascii_serialization();
        if !out.contains(&origin) {
            out.push(origin)
        }
    }
    Ok(out)
}

impl Config {
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join(FILE);
        if path.is_symlink() {
            return Err(invalid());
        }
        if path.try_exists()? {
            flyenv_core::files::checked_private_file(&path, root)?;
        }
        let mut config: Self = preferences::read(root, FILE).map_err(|_| invalid())?;
        config.allowed_origins = origins(config.allowed_origins)?;
        if config.token.trim().is_empty() {
            config.token = uuid::Uuid::new_v4().simple().to_string();
            config.persist(root)?;
        }
        Ok(config)
    }
    fn persist(&self, root: &Path) -> Result<()> {
        preferences::write(root, FILE, self)
            .map(|_| ())
            .map_err(|e| Error::new("storage", e))
    }
    pub fn wire(&self) -> Value {
        let mut output = json!(self);
        if let Some(map) = output.as_object_mut() {
            map.remove("transport");
        }
        output["approval"] = Value::Array(
            self.approval
                .iter()
                .map(|(name, policy)| json!({"name":name,"policy":policy}))
                .collect(),
        );
        output
    }
    fn patch(&mut self, patch: Patch) -> Result<()> {
        if let Some(auto) = patch.auto_start {
            self.auto_start = auto
        }
        if let Some(independent) = patch.independent_service {
            self.independent_service = independent
        }
        if let Some(host) = patch.host {
            if host.trim().is_empty()
                || host.chars().any(|c| c.is_whitespace() || c.is_control())
                || (host.parse::<std::net::IpAddr>().is_err()
                    && !host
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c)))
            {
                return Err(invalid());
            }
            self.host = host;
        }
        if let Some(port) = patch.port {
            if port < 1024 {
                return Err(invalid());
            }
            self.port = port
        }
        if patch.regenerate == Some(true) {
            self.token = uuid::Uuid::new_v4().simple().to_string()
        }
        if let Some(change) = patch.approval {
            if !matches!(change.policy.as_str(), "auto" | "confirm") {
                return Err(invalid());
            }
            self.approval.insert(change.name, change.policy);
        }
        if let Some(remote) = patch.allow_remote {
            self.allow_remote = remote
        }
        if let Some(values) = patch.allowed_origins {
            self.allowed_origins = origins(values)?
        }
        Ok(())
    }
}

impl Runtime {
    pub(super) fn config(&self) -> Result<Config> {
        Ok(lock(&self.settings)?.clone())
    }
    fn change(&self, change: impl FnOnce(&mut Config) -> Result<()>) -> Result<Value> {
        let mut state = lock(&self.settings)?;
        let mut next = state.clone();
        change(&mut next)?;
        check_active()?;
        next.persist(&self.root)?;
        if state.token != next.token
            || state.allow_remote != next.allow_remote
            || state.allowed_origins != next.allowed_origins
        {
            self.cancel();
        } else {
            for name in &state.enabled_tools {
                if !next.enabled_tools.contains(name) {
                    self.queue.disable(name);
                }
            }
        }
        *state = next;
        Ok(state.wire())
    }
    pub(super) fn patch(&self, r: Patch) -> Result<Value> {
        if let Some(a) = &r.approval
            && !self.known(&a.name)
        {
            return Err(invalid());
        }
        self.change(|cfg| cfg.patch(r))
    }
    pub(super) fn always(&self, name: &str) -> Result<()> {
        self.patch(Patch {
            approval: Some(Approval {
                name: name.into(),
                policy: "auto".into(),
            }),
            ..Default::default()
        })
        .map(|_| ())
    }
    pub(super) fn enable(&self, r: Enable) -> Result<Value> {
        let mut external = None;
        if r.names.is_empty()
            || r.names.iter().any(|n| {
                CATALOG.tool(n).is_none()
                    && !external
                        .get_or_insert_with(|| self.backend.plugin_tools().unwrap_or_default())
                        .iter()
                        .any(|tool| tool["name"] == *n)
            })
        {
            return Err(invalid());
        }
        self.change(|cfg| {
            for name in r.names {
                if !r.enabled {
                    cfg.enabled_tools.retain(|n| *n != name)
                } else if !cfg.enabled_tools.contains(&name) {
                    cfg.enabled_tools.push(name)
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_origins_only() -> Result<()> {
        assert_eq!(
            origins(vec![
                "HTTP://LOCALHOST:80/".into(),
                "http://localhost".into(),
                "https://localhost:9931".into()
            ])?,
            ["http://localhost", "https://localhost:9931"]
        );
        for invalid in [
            "*",
            "http://*.local",
            "https://u:p@host",
            "http://example.test/x",
            "https://example.test/#hash",
            "file:///tmp",
            "https://site?q=1",
        ] {
            assert!(origins(vec![invalid.into()]).is_err());
        }
        Ok(())
    }
    #[test]
    fn defaults_and_token_survive_reopen() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path().canonicalize()?;
        let first = Config::load(&root)?;
        assert_eq!(first.enabled_tools.len(), 16);
        assert_eq!(first.token.len(), 32);
        assert!(!first.allow_remote && !first.auto_start);
        assert_eq!(first.token, Config::load(&root)?.token);
        Ok(())
    }
}
