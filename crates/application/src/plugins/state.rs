//! PluginManager.readStateFile/writeState. Keep all fields outside the mutation,
//! including legacy records and pending deletions. No optimistic in-memory edits.
use super::{Catalog, disk::Scope};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    pub url: String,
}
fn invalid() -> Error {
    Error::new("plugin_state", "Invalid plugin installation records")
}
pub(super) fn missing_records() -> Error {
    Error::new(
        "plugin_state",
        "Installation records missing while plugin files still exist",
    )
}
pub(super) fn load(dir: &Scope) -> Result<Value> {
    let path = Path::new("plugins.json");
    if !dir.exists(path)? {
        let packages = Path::new("plugins");
        if dir.exists(packages)? && !dir.folders(packages)?.is_empty() {
            return Err(missing_records());
        }
        return Ok(json!({"version":2,"plugins":{},"sources":[]}));
    }
    let state: Value =
        serde_json::from_str(&dir.text(path, 4 * 1024 * 1024)?).map_err(|_| invalid())?;
    if !matches!(state["version"].as_u64(), Some(1 | 2)) || !state["plugins"].is_object() {
        return Err(invalid());
    }
    let parsed: super::inspect::State =
        serde_json::from_value(state.clone()).map_err(|_| invalid())?;
    // Source edits also republish install records. As in refreshLoaded, a
    // failed shared identity check must not produce a writable empty catalog.
    if dir.desktop_installation() && parsed.requires_identity() {
        dir.verification_secret()?;
    }
    Ok(state)
}
fn sources(state: &Value) -> Result<Vec<String>> {
    state
        .get("sources")
        .map(|v| serde_json::from_value(v.clone()).map_err(|_| invalid()))
        .unwrap_or_else(|| Ok(vec![]))
}
impl Catalog {
    pub(crate) fn sources(&self) -> Result<Vec<String>> {
        self.root.inspect(|dir| sources(&load(dir)?))
    }
    pub(crate) fn change_source(&self, source: Source, add: bool) -> Result<Vec<String>> {
        let url = source.url;
        if add
            && (!["http://", "https://"]
                .iter()
                .any(|p| url.to_ascii_lowercase().starts_with(p))
                || url::Url::parse(&url).ok().is_none_or(|v| !v.has_host()))
        {
            return Err(Error::new(
                "plugin_source",
                "Plugin sources must use http or https",
            ));
        }
        if add {
            self.root.prepare_write()?;
        }
        self.root.transaction(|dir| {
            let mut state = load(dir)?;
            let mut urls = sources(&state)?;
            if add {
                if !urls.contains(&url) {
                    urls.push(url);
                }
            } else {
                urls.retain(|u| u != &url);
            }
            state["sources"] = json!(&urls);
            dir.publish_state(&serde_json::to_vec_pretty(&state).map_err(|_| invalid())?)?;
            Ok(urls)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn src(url: &str) -> Source {
        Source { url: url.into() }
    }
    #[test]
    fn sources_survive_concurrent_writes_and_preserve_legacy_metadata() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("plugins.json");
        let before =
            json!({"version":1,"plugins":{"demo":{"enabled":false,"future":42}},"extra":true});
        fs::write(&path, before.to_string())?;
        let owner = Catalog::new(temp.path());
        std::thread::scope(|s| {
            for n in 0..8 {
                let owner = &owner;
                s.spawn(move || {
                    owner
                        .change_source(src(&format!("https://example.invalid/{}", n % 4)), true)
                        .unwrap()
                });
            }
        });
        let reopened = Catalog::new(temp.path());
        assert_eq!(reopened.sources()?.len(), 4);
        assert_eq!(
            reopened
                .change_source(src("https://example.invalid/2"), false)?
                .len(),
            3
        );
        let mut after: Value = serde_json::from_slice(&fs::read(path)?).unwrap();
        after.as_object_mut().unwrap().remove("sources");
        assert_eq!(after, before);
        Ok(())
    }
    #[test]
    fn private_source_updates_do_not_acquire_desktop_identity_checks() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let owner = Catalog::new(temp.path());
        let file = temp.path().join(".plugin-install-secret");
        fs::write(&file, [0xff])?;
        let state = json!({"version":2, "plugins":{"sample":{"installToken":"fixture"}}});
        fs::write(temp.path().join("plugins.json"), state.to_string())?;
        let url = "https://example.invalid/registry";
        assert!(owner.sources()?.is_empty());
        assert_eq!(owner.change_source(src(url), true)?, [url]);
        assert_eq!(fs::read(&file)?, [0xff]);
        Ok(())
    }

    #[test]
    fn invalid_sources_and_corrupt_or_replaced_state_do_not_overwrite_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("plugins.json");
        let owner = Catalog::new(temp.path());
        assert!(owner.change_source(src("file:///tmp/local"), true).is_err());
        assert!(!path.exists());
        let update = || owner.change_source(src("http://127.0.0.1:7777/catalog"), true);
        for raw in [
            "{",
            r#"{"version":2,"plugins":{"demo":{"enabled":"false"}}}"#,
            r#"{"version":2,"plugins":{},"sources":[false]}"#,
        ] {
            fs::write(&path, raw)?;
            assert!(update().is_err());
            assert_eq!(fs::read_to_string(&path)?, raw);
        }
        fs::remove_file(&path)?;
        let other = temp.path().join("other");
        fs::write(&other, r#"{"version":2,"plugins":{}}"#)?;
        std::os::unix::fs::symlink(&other, &path)?;
        assert!(update().is_err());
        assert!(path.is_symlink());
        fs::remove_file(&path)?;
        fs::create_dir_all(temp.path().join("plugins/demo"))?;
        assert!(update().is_err());
        assert!(!path.exists());
        Ok(())
    }
}
