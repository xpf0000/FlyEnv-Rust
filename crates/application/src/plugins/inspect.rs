use super::{Diagnostic, Item, Report, disk::Scope, manifest::Manifest};
use crate::registry::ModuleRegistry;
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Deserialize)]
pub(super) struct State {
    version: u8,
    plugins: BTreeMap<String, Record>,
    #[serde(default, rename = "sources")]
    _sources: Vec<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    active_version: Option<String>,
    enabled: Option<bool>,
    install_token: Option<String>,
}
impl State {
    pub(super) fn requires_identity(&self) -> bool {
        self.plugins
            .values()
            .any(|record| record.install_token.as_ref().is_some_and(|s| !s.is_empty()))
    }
}
struct Candidate {
    item: Item,
    tools: Vec<String>,
    claims_names: bool,
}
fn diagnostic(report: &mut Report, path: &Path, message: impl ToString) {
    report.diagnostics.push(Diagnostic {
        path: path.to_string_lossy().into(),
        message: message.to_string(),
    })
}

fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(windows) {
        "Windows"
    } else {
        "Linux"
    }
}
fn architecture() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "arm" => "arm",
        "x86" => "ia32",
        "x86_64" => "x64",
        _ => "unknown",
    }
}

pub(super) fn scan(scope: &Scope, registry: &ModuleRegistry) -> Result<Report> {
    scan_with_state(scope, registry, None)
}

pub(super) fn scan_with_state(
    scope: &Scope,
    registry: &ModuleRegistry,
    next: Option<&serde_json::Value>,
) -> Result<Report> {
    let plugins = Path::new("plugins");
    let state_path = Path::new("plugins.json");
    let mut report = Report::default();
    let dirs = if scope.exists(plugins)? {
        scope.folders(plugins)?
    } else {
        Vec::new()
    };
    let state = if let Some(next) = next {
        serde_json::from_value(next.clone())
            .map_err(|_| Error::new("plugin_state", "Invalid plugin records"))?
    } else if scope.exists(state_path)? {
        let raw = scope.text(state_path, 4 * 1024 * 1024)?;
        let state: State = serde_json::from_str(&raw).map_err(|_| {
            Error::new(
                "plugin_state",
                "Invalid plugin installation records; existing records were preserved",
            )
        })?;
        if !matches!(state.version, 1 | 2) {
            return Err(Error::new(
                "plugin_state",
                "Unsupported plugin installation record version",
            ));
        }
        state
    } else {
        if !dirs.is_empty() {
            #[cfg(target_os = "macos")]
            if scope.desktop_installation() {
                return Err(super::state::missing_records());
            }
            diagnostic(
                &mut report,
                state_path,
                "Installation records are missing while plugin files still exist",
            )
        }
        State {
            version: 2,
            plugins: Default::default(),
            _sources: vec![],
        }
    };
    // refreshLoaded validates the shared identity when *any* token exists,
    // including a disabled installation or a temporarily missing package.
    let token_expected = state.requires_identity();
    let secret = if token_expected {
        scope.verification_secret()?
    } else {
        None
    };
    if token_expected && secret.is_none() {
        diagnostic(
            &mut report,
            Path::new(".plugin-install-secret"),
            "The installation identity is unavailable to this host",
        );
    }
    let mut paths = Vec::new();
    for d in dirs {
        let nested = (|| -> Result<Vec<_>> {
            if scope.exists(&d.join("plugin.json"))? {
                return Ok(vec![d.clone()]);
            }
            Ok(scope
                .folders(&d)?
                .into_iter()
                .filter(|p| {
                    let name = p.file_name().unwrap_or_default().to_string_lossy();
                    !name.contains(".pending-delete-") && !name.contains(".backup-")
                })
                .collect())
        })();
        match nested {
            Ok(children) => paths.extend(children),
            Err(e) if e.code == "catalog_size" => return Err(e),
            Err(e) => diagnostic(&mut report, &d, e.message),
        }
    }
    let reserved: BTreeSet<_> = registry
        .manifests()
        .into_iter()
        .map(|m| m.type_flag)
        .chain(BUILTIN_IDS.iter().copied())
        .chain(["application", "settings", "terminal", "plugins"])
        .collect();
    let mut candidates = Vec::new();
    let mut total_bytes = 0;
    for path in paths {
        match read_candidate(
            scope,
            &path,
            &state,
            secret.as_deref().map(String::as_str),
            &reserved,
            &mut total_bytes,
        ) {
            Ok(row) => candidates.push(row),
            Err(e) if e.code == "catalog_size" => return Err(e),
            Err(e) => diagnostic(&mut report, &path, e.message),
        }
    }
    let mut identity = BTreeMap::new();
    let mut modules = BTreeMap::new();
    let mut tools = BTreeMap::new();
    for c in candidates.iter().filter(|c| c.claims_names) {
        *identity.entry(c.item.id.clone()).or_insert(0) += 1;
        *modules.entry(c.item.module.clone()).or_insert(0) += 1;
        for t in &c.tools {
            *tools.entry(t.clone()).or_insert(0) += 1;
        }
    }
    for mut c in candidates {
        if c.claims_names
            && (identity.get(&c.item.id) > Some(&1)
                || modules.get(&c.item.module) > Some(&1)
                || c.tools.iter().any(|t| tools.get(t) > Some(&1)))
        {
            c.item.eligibility = "identityConflict";
            diagnostic(
                &mut report,
                Path::new(&c.item.relative_path),
                "Duplicate active plugin identity, module, or tool",
            );
        }
        report.items.push(c.item)
    }
    for (id, record) in &state.plugins {
        if let Some(version) = &record.active_version
            && !report
                .items
                .iter()
                .any(|item| item.id == *id && item.version == *version)
        {
            diagnostic(
                &mut report,
                state_path,
                format!("Active plugin version unavailable for {id}"),
            )
        }
    }
    Ok(report)
}
pub(super) fn install_token(secret: &str, id: &str, version: &str, raw: &str) -> String {
    let mut hash = Sha256::new();
    for part in [secret, ":", id, ":", version, ":", raw] {
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn read_candidate(
    scope: &Scope,
    path: &Path,
    state: &State,
    secret: Option<&str>,
    reserved: &BTreeSet<&str>,
    total_bytes: &mut usize,
) -> Result<Candidate> {
    let raw = scope.text(&path.join("plugin.json"), 1024 * 1024)?;
    *total_bytes += raw.len();
    if *total_bytes > 32 * 1024 * 1024 {
        return Err(Error::new(
            "catalog_size",
            "Local plugin manifests exceed the catalog limit",
        ));
    }
    let m = Manifest::parse(&raw, scope, path)?;
    let record = state.plugins.get(&m.id);
    let active_version = record
        .and_then(|r| r.active_version.as_deref())
        .filter(|v| !v.is_empty());
    let active = active_version == Some(m.version.as_str());
    let token = record
        .and_then(|r| r.install_token.as_deref())
        .filter(|s| !s.is_empty());
    let mut status = if m
        .module
        .platform
        .as_ref()
        .is_some_and(|p| !p.is_empty() && !p.iter().any(|s| s == platform()))
    {
        "unsupportedPlatform"
    } else if m
        .architecture
        .as_ref()
        .is_some_and(|a| !a.is_empty() && !a.iter().any(|s| s == architecture()))
    {
        "unsupportedArchitecture"
    } else if reserved.contains(m.module.type_flag.as_str()) {
        "reservedModule"
    } else if active_version.is_none() {
        "notInstalled"
    } else if !active {
        "inactiveVersion"
    } else if token.is_none() && state.version == 1 {
        "legacyLicenseMigrationRequired"
    } else if token.is_none() {
        "installRecordMismatch"
    } else if let Some(secret) = secret {
        if Some(install_token(secret, &m.id, &m.version, &raw).as_str()) == token {
            "metadataVerified"
        } else {
            "installRecordMismatch"
        }
    } else {
        "installIdentityUnavailable"
    };
    if status == "metadataVerified" && (m.mcp.is_some() || m.runtime.is_some()) {
        status = "capabilitiesUnverified"
    }
    let tools = m
        .mcp
        .map_or_else(Vec::new, |m| m.tools.into_iter().map(|t| t.name).collect());
    let item = Item {
        id: m.id,
        name: m.name,
        version: m.version,
        module: m.module.type_flag,
        api_version: m.api_version,
        relative_path: path.to_string_lossy().into(),
        enabled_preference: record.map(|r| r.enabled.unwrap_or(true)),
        eligibility: status,
        executable: false,
    };
    Ok(Candidate {
        item,
        tools,
        claims_names: matches!(status, "metadataVerified" | "capabilitiesUnverified"),
    })
}

// Includes original built-ins whose native backend is still pending.
const BUILTIN_IDS: &[&str] = &[
    "antigravity",
    "apache",
    "bun",
    "caddy",
    "claudeCode",
    "cliproxyapi",
    "clickhouse",
    "cloudflare-tunnel",
    "cloudflared",
    "codex",
    "consul",
    "copilotCli",
    "cron",
    "dns",
    "deno",
    "dotnet",
    "elasticsearch",
    "erlang",
    "etcd",
    "pure-ftpd",
    "ftp-srv",
    "flutter",
    "frankenphp",
    "git",
    "golang",
    "gradle",
    "hermes",
    "hosts",
    "httpserver",
    "java",
    "kimi",
    "mcp",
    "mailpit",
    "mariadb",
    "meilisearch",
    "memcached",
    "minio",
    "mkcert",
    "mongodb",
    "mysql",
    "n8n",
    "neo4j",
    "nginx",
    "node",
    "numa",
    "ollama",
    "openclaw",
    "openCode",
    "php",
    "php-fpm",
    "perl",
    "podman",
    "postgresql",
    "python",
    "qdrant",
    "rabbitmq",
    "redis",
    "rnacos",
    "roadrunner",
    "ruby",
    "rust",
    "rustfs",
    "startup-group",
    "swoole-cli",
    "temporal",
    "temporal-cli",
    "tomcat",
    "tools",
    "typesense",
    "zig",
    "zincsearch",
];
