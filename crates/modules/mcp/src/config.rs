use super::*;
use flyenv_core::files;
use std::collections::BTreeMap;
use std::io::Write;
use url::Url;

const FILE: &str = "mcp.json";

// mcp.json is shared with the Electron desktop. The original document stays
// private, including any fields the Native wire model does not understand.
struct Document {
    identity: String,
    revision: String,
    value: Value,
    loaded: Value,
}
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
    #[serde(skip)]
    document: Option<Arc<Document>>,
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
            document: None,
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
        let mut config = if path.try_exists()? {
            files::checked_private_file(&path, root)?;
            let identity = files::file_id(&path.symlink_metadata()?)?;
            let source = files::read_config(&path, root)?;
            if files::file_id(&path.symlink_metadata()?)? != identity {
                return Err(invalid());
            }
            let value: Value = serde_json::from_str(&source.text).map_err(|_| invalid())?;
            if !value.is_object() {
                return Err(invalid());
            }
            let mut loaded: Self = Self::deserialize(&value).map_err(|_| invalid())?;
            loaded.allowed_origins = origins(loaded.allowed_origins)?;
            loaded.document = Some(Arc::new(Document {
                identity,
                revision: source.revision,
                value,
                loaded: json!(loaded),
            }));
            loaded
        } else {
            Self::default()
        };
        if config.token.trim().is_empty() {
            config.token = uuid::Uuid::new_v4().simple().to_string();
            config.persist(root)?;
        }
        Ok(config)
    }
    fn persist(&mut self, root: &Path) -> Result<()> {
        let loaded = json!(&*self);
        let (value, revision) = if let Some(previous) = &self.document {
            let mut value = previous.value.clone();
            for (key, next) in loaded.as_object().ok_or_else(invalid)? {
                if previous.loaded.get(key) != Some(next) {
                    value[key] = next.clone();
                }
            }
            let saved = files::save_confidential_config_bound(
                &root.join(FILE),
                root,
                &value.to_string(),
                &previous.revision,
                &previous.identity,
            )?;
            (value, saved.revision)
        } else {
            let text = loaded.to_string();
            files::create_private_file(
                root,
                FILE,
                || Ok(()),
                |f| {
                    f.write_all(text.as_bytes())?;
                    f.sync_all()?;
                    Ok(())
                },
            )?;
            (loaded.clone(), files::config_revision(text.as_bytes()))
        };
        self.document = Some(Arc::new(Document {
            identity: files::file_id(&root.join(FILE).symlink_metadata()?)?,
            value,
            revision,
            loaded,
        }));
        Ok(())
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
    #[cfg(unix)]
    #[test]
    fn token_updates_protect_the_shared_config_and_check_identity() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let home = tempfile::tempdir()?;
        let root = home.path().canonicalize()?;
        let file = root.join(FILE);
        std::fs::write(&file, r#"{"token":"","other":true}"#)?;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644))?;
        let mut cfg = Config::load(&root)?;
        assert!(!cfg.token.is_empty());
        assert_eq!(file.metadata()?.permissions().mode() & 0o077, 0);
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644))?;
        cfg.token = "test-update".into();
        cfg.persist(&root)?;
        assert_eq!(file.metadata()?.permissions().mode() & 0o077, 0);
        let replacement = root.join("other");
        std::fs::copy(&file, &replacement)?;
        std::fs::rename(replacement, &file)?;
        cfg.token = "test-newer".into();
        assert!(cfg.persist(&root).is_err());
        assert_eq!(Config::load(&root)?.token, "test-update");
        Ok(())
    }

    #[test]
    fn original_document_edits_are_local_private_and_conflict_checked() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path().canonicalize()?;
        let file = root.join(FILE);
        let mut old = json!({"token":"fixture","future":{"id":"local-only"},"port":8751,
            "allowedOrigins":["HTTP://LOCALHOST:80/"],"transport":{"http":false,"x":2}});
        std::fs::write(&file, old.to_string())?;
        let mut cfg = Config::load(&root)?;
        assert!(!cfg.wire().to_string().contains("local-only"));
        assert_eq!(std::fs::read_to_string(&file)?, old.to_string());
        cfg.patch(Patch {
            port: Some(8950),
            ..Default::default()
        })?;
        cfg.persist(&root)?;
        old["port"] = json!(8950);
        assert_eq!(std::fs::read_to_string(&file)?, old.to_string());
        cfg.patch(Patch {
            auto_start: Some(true),
            ..Default::default()
        })?;
        cfg.persist(&root)?;
        old["autoStart"] = json!(true);
        assert_eq!(std::fs::read_to_string(&file)?, old.to_string());
        old["future"]["id"] = json!("newer");
        std::fs::write(&file, old.to_string())?;
        assert!(cfg.persist(&root).is_err());
        assert_eq!(std::fs::read_to_string(&file)?, old.to_string());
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
