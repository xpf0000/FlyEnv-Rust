//! Desktop composition adapters. Source keys are data, never arbitrary file
//! names, paths to execute, licenses, shell approvals or installation receipts.
mod llama;
mod projects;
mod services;
mod tools;
use super::{Outcome, Progress, keys, reader::invalid, writer};
use flyenv_module_api::module::ModuleManifest;
use flyenv_shared::{Result, managed::ManagedDirectory};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub(super) struct Targets<'a> {
    pub root: &'a Path,
    pub dir: &'a Path,
    pub modules: &'a [ModuleManifest],
}

impl Targets<'_> {
    fn registered(&self, flag: &str, capability: &str) -> bool {
        #[cfg(target_os = "macos")]
        if crate::plugins::desktop_preference(flag, capability) {
            return true;
        }
        self.modules.iter().any(|m| {
            m.type_flag == flag && (capability.is_empty() || m.capabilities.contains(&capability))
        })
    }
    fn preserve(&self, key: &str, data: &Value) -> Result<Outcome> {
        // The allowlist has only safe static names or a checked project flag.
        // Store deferred settings as private final records. The public report
        // contains only fixed statuses and the storage keys.
        if keys::indexed(key).is_none() && keys::local(key).is_none() || key.contains('/') {
            return Err(invalid());
        }
        writer::preserve(self.dir, &format!("{key}.json"), data)?;
        Ok(Outcome::Preserved)
    }
    pub fn apply(&self, key: &str, data: &Value, progress: &mut Progress<'_>) -> Result<Outcome> {
        if let Some(module) = keys::project(key) {
            if !matches!(module, "php" | "php-fpm") && self.registered(module, "projectServices") {
                return self.projects(module, data);
            }
            return self.preserve(key, data);
        }
        match key {
            #[cfg(windows)]
            "flyenv-app-env-dir" => windows_environment(self.root, data),
            #[cfg(unix)]
            "flyenv-mysql-manage-key" if data.is_object() => {
                writer::create(self.dir, "flyenv-mysql-manage-key.json", data)
            }
            "flyenv-startup-groups" => self.groups(data),
            "flyenv-installed-version-notes" => self.notes(key, data, progress),
            "PWS-CONF-STORE" => self.config_mode(key, data, progress),
            "PWS-HOST-TAB" if matches!(data.as_str(), Some("php" | "tomcat")) => {
                writer::module(self.root, "hosts", "site-project.json", data)
            }
            "FlyEnv-Host-Log-Type"
                if matches!(
                    data.as_str(),
                    Some(
                        "caddy"
                            | "frankenphp"
                            | "nginx-access"
                            | "nginx-error"
                            | "apache-access"
                            | "apache-error"
                    )
                ) =>
            {
                writer::module(self.root, "hosts", "site-log-kind.json", data)
            }
            "PWS-JSON-LeftStle"
            | "flyenv-capturer-setup"
            | "flyenv-search-history-key"
            | "flyenv-tools-imagecompress" => self.tools(key, data),
            "flyenv-podman-mirrors" | "flyenv-podman-compose-list" if cfg!(target_os = "macos") => {
                self.podman(key, data)
            }
            "flyenv-neo4j-java-bindings" | "flyenv-kafka-java-bindings"
                if cfg!(target_os = "macos") =>
            {
                self.java(key, data)
            }
            #[cfg(target_os = "macos")]
            "flyenv-cloudflare-tunnel-store" => self.tunnels(data),
            #[cfg(target_os = "macos")]
            "flyenv-opensearch-dev-mode" => {
                let mut modes = json!({});
                for (path, enabled) in data.as_object().ok_or_else(invalid)? {
                    let normalized = flyenv_opensearch::desktop_path_key(path);
                    if !normalized.is_empty() {
                        modes[&normalized] = json!(enabled.as_bool().ok_or_else(invalid)?);
                    }
                }
                writer::module(self.root, "opensearch", "dev-mode.json", &modes)
            }
            "flyenv-rustfs-storage-dir"
            | "flyenv-minio-storage-dir"
            | "flyenv-postgresql-storage-dir"
            | "flyenv-meilisearch-storage-dir"
            | "flyenv-consul-storage-dir"
            | "flyenv-tomcat-server-root" => {
                // Keep only directory hints here. Each module's receipt is
                // distinct from an original browser preference.
                if !data.is_object() {
                    return Err(invalid());
                }
                let flag = key
                    .strip_prefix("flyenv-")
                    .and_then(|s| s.split('-').next())
                    .ok_or_else(invalid)?;
                if !self.registered(flag, "installations") {
                    return self.preserve(key, data);
                }
                writer::create(self.dir, &format!("{key}.json"), data)
            }
            #[cfg(target_os = "macos")]
            "flyenv-plugin-ai-memory-v1" => {
                let pref = crate::plugins::memory::original_preference(data)?;
                writer::create(self.root, "flyenv-plugin-ai-memory-v1.json", &pref)
            }
            #[cfg(target_os = "macos")]
            "flyenv-plugin-command-shortcuts-v1" => {
                crate::plugins::shortcuts::validate_catalog(data)?;
                writer::create(self.root, "flyenv-plugin-command-shortcuts-v1.json", data)
            }
            // Includes unimplemented tools and plugins. A raw record can be
            // retained without making a module active or a user licensed.
            _ => self.preserve(key, data),
        }
    }
}

fn fields(value: &Value, names: &[&str]) -> Result<Value> {
    let map = value.as_object().ok_or_else(invalid)?;
    let mut out = json!({});
    for name in names {
        if let Some(v) = map.get(*name) {
            out[*name] = v.clone();
        }
    }
    Ok(out)
}

/// ServiceManager/EXT/store.ts keeps the directory of each user's last
/// successful PATH choice even on non-NTFS volumes. This only provides
/// metadata to the existing Windows display reader.
#[cfg(any(test, windows))]
fn windows_environment(root: &Path, data: &Value) -> Result<Outcome> {
    let entries = data.as_object().ok_or_else(invalid)?;
    if !entries.values().all(|v| {
        v.as_str()
            .is_some_and(crate::command_env::desktop_directory)
    }) {
        return Err(invalid());
    }
    writer::module(root, "command-env", "flyenv-app-env-dir.json", data)
}

#[test]
fn existing_and_offline_windows_path_choices_are_display_only() {
    let owner = tempfile::tempdir().unwrap();
    let root = owner.path().canonicalize().unwrap();
    let stored = root.join("command-env/flyenv-app-env-dir.json");
    assert!(windows_environment(&root, &json!({"bun":"relative"})).is_err());
    assert!(!stored.exists());
    let original = json!({"bun":r"D:\offline\Bun v1","java":"//server/share/sdk"});
    assert!(windows_environment(&root, &original).unwrap() == Outcome::Imported);
    assert_eq!(
        serde_json::from_slice::<Value>(&std::fs::read(&stored).unwrap()).unwrap(),
        original
    );
    assert!(!root.join("env").exists());
    std::fs::write(&stored, "{}").unwrap();
    assert!(windows_environment(&root, &original).unwrap() == Outcome::Existing);
    assert_eq!(std::fs::read(&stored).unwrap(), b"{}");
}
