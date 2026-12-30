//! Match the actual renderer/plugin call sites at FlyEnv c39c72df. In
//! particular a raw business object can itself have a property called data.
use super::reader::invalid;
use flyenv_shared::Result;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Encoding {
    Direct,
    Async,
    Text,
    Json,
    Timed,
}

pub(super) fn project(key: &str) -> Option<&str> {
    key.strip_prefix("flyenv-")?
        .strip_suffix("-projects")
        .filter(|flag| {
            !flag.is_empty()
                && flag.len() <= 160
                && flag
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        })
}
pub(super) fn indexed(key: &str) -> Option<Encoding> {
    use Encoding::*;
    Some(match key {
        "flyenv-projects-dirs"
        | "flyenv-customer-module"
        | "flyenv-customer-module-cate"
        | "flyenv-mysql-manage-key"
        | "flyenv-postgresql-storage-dir"
        | "flyenv-minio-storage-dir"
        | "flyenv-rustfs-storage-dir"
        | "flyenv-consul-storage-dir"
        | "flyenv-meilisearch-storage-dir"
        | "flyenv-tomcat-server-root"
        | "flyenv-app-env-dir"
        | "flyenv-mkcert-store"
        | "flyenv-podman-bin-dir"
        | "app-php-disablefunctions"
        | "flyenv-code-library"
        | "flyenv-code-playground"
        | "flyenv-markdown-preview"
        | "flyenv-ai-chat-list"
        | "flyenv-capturer-setup"
        | "flyenv-tools-imagecompress"
        | "flyenv-search-history-key"
        | "flyenv-app-theme"
        | "flyenv-user-github"
        | "flyenv-ai-start-try-time" => Direct,
        "flyenv-startup-groups"
        | "flyenv-installed-version-notes"
        | "flyenv-cloudflare-tunnel-store"
        | "flyenv-podman-compose-list"
        | "flyenv-podman-mirrors"
        | "flyenv-neo4j-java-bindings"
        | "flyenv-kafka-java-bindings"
        | "flyenv-opensearch-dev-mode"
        | "flyenv-dameng-settings"
        | "flyenv-mssql-settings"
        | "flyenv-llama-cpp-settings"
        | "flyenv-llama-cpp-settings-v2"
        | "flyenv-llama-cpp-models"
        | "flyenv-plugin-ai-memory-v1"
        | "flyenv-plugin-mysql-cluster-v1"
        | "flyenv-plugin-mariadb-cluster-v1"
        | "flyenv-plugin-command-shortcuts-v1" => Async,
        _ if project(key).is_some() => Direct,
        _ => return None,
    })
}

// The localStorage driver of localForage 1.10.0 omits the default store name.
pub(super) const FALLBACK: &str = "localforage/";
pub(super) fn local(key: &str) -> Option<Encoding> {
    use Encoding::*;
    Some(match key {
        "flyenv-ai-custom-prompt" => Timed,
        "PWS-CONF-STORE"
        | "App-Feedback"
        | "PWS-JSON-LeftStle"
        | "FlyEnv-CodePlay-LeftStyle"
        | "FlyEnv-MarkdownPreview-LeftStyle" => Json,
        "flyenv-init-time"
        | "flyenv-licenses-post-message"
        | "flyenv-license-alert-date"
        | "FlyEnv-Checked-Proxy"
        | "PWS-HOST-TAB"
        | "FlyEnv-Host-Log-Type" => Text,
        _ => return key.strip_prefix(FALLBACK).and_then(indexed),
    })
}

pub(super) fn unpack(
    raw: Value,
    encoding: Encoding,
    from_local: bool,
    now: f64,
) -> Result<Option<Value>> {
    use Encoding::*;
    let mut saved: Value = if from_local && encoding != Text {
        serde_json::from_str(raw.as_str().ok_or_else(invalid)?).map_err(|_| invalid())?
    } else {
        raw
    };
    if !matches!(encoding, Async | Timed) {
        return Ok(Some(saved));
    }
    // Storage.ts uses rounded Unix seconds. Only asynchronous entries may
    // have no expiry. A timestamp equal to now has already expired.
    let expiry = match saved.get("expire") {
        None | Some(Value::Null | Value::Bool(false)) => 0.0,
        Some(n) => n.as_f64().ok_or_else(invalid)?,
    };
    if (encoding == Timed || expiry != 0.0) && now >= expiry {
        return Ok(None);
    }
    let value = saved.get_mut("data").ok_or_else(invalid)?.take();
    if encoding == Async
        && expiry == 0.0
        && (value.is_null() || value == false || value == "" || value.as_f64() == Some(0.0))
    {
        return Ok(None);
    }
    Ok(Some(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn raw_envelopes_and_fallback_keep_distinct_semantics() -> Result<()> {
        let raw = json!({"data":"own","expire":4});
        assert_eq!(
            unpack(raw.clone(), Encoding::Direct, false, 4.)?,
            Some(raw.clone())
        );
        assert_eq!(unpack(raw.clone(), Encoding::Async, false, 4.)?, None);
        assert_eq!(unpack(raw, Encoding::Async, false, 3.)?, Some(json!("own")));
        assert_eq!(
            unpack(json!({"data":[]}), Encoding::Async, false, 5.)?,
            Some(json!([]))
        );
        assert_eq!(
            unpack(json!(r#"{"data":[]}"#), Encoding::Timed, true, 5.)?,
            None
        );
        assert_eq!(
            unpack(
                json!(r#"{"data":[],"expire":5012345678}"#),
                Encoding::Timed,
                true,
                5.
            )?,
            Some(json!([]))
        );
        assert_eq!(
            unpack(
                json!(r#"[{"id":"from-driver"}]"#),
                Encoding::Direct,
                true,
                5.
            )?,
            Some(json!([{"id":"from-driver"}]))
        );
        assert!(indexed("flyenv-../bad-projects").is_none());
        assert!(local("fetchVerion-nodejs-all").is_none());
        Ok(())
    }
}
