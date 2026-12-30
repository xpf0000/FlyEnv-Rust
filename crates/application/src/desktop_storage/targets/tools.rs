use super::*;

impl Targets<'_> {
    pub(super) fn config_mode(
        &self,
        source: &str,
        data: &Value,
        progress: &mut Progress<'_>,
    ) -> Result<Outcome> {
        let mut remaining = data.clone();
        let types = remaining
            .get_mut("types")
            .and_then(Value::as_object_mut)
            .ok_or_else(invalid)?;
        let mut imported = false;
        let mut failed = false;
        for (flag, mode) in data["types"].as_object().ok_or_else(invalid)? {
            // Only Config.vue consumers which actually offer common mode.
            if !matches!(
                flag.as_str(),
                "node"
                    | "apache"
                    | "nginx"
                    | "dns"
                    | "redis"
                    | "mailpit"
                    | "mariadb"
                    | "mysql"
                    | "rustfs"
                    | "n8n"
                    | "minio"
                    | "ollama"
                    | "kimi"
                    | "claudeCode"
                    | "codex"
                    | "antigravity"
                    | "ntp-server"
                    | "opensearch"
            ) || !self.registered(flag, "config")
            {
                continue;
            }
            let value = match mode.as_str() {
                Some("common") => true,
                Some("default") => false,
                _ => continue,
            };
            let name = format!("{flag}-common-config.json");
            let step = progress.step(&format!("{source}/{flag}"), || {
                writer::create(self.root, &name, &Value::Bool(value))
            })?;
            imported |= step == Outcome::Imported;
            failed |= step == Outcome::Failed;
            types.remove(flag);
        }
        if failed {
            return Ok(Outcome::Failed);
        }
        if !types.is_empty()
            || remaining["phpIniFiles"]
                .as_object()
                .is_some_and(|map| !map.is_empty())
        {
            return self.preserve(source, &remaining);
        }
        Ok(if imported {
            Outcome::Imported
        } else {
            Outcome::Existing
        })
    }

    pub(super) fn tools(&self, key: &str, data: &Value) -> Result<Outcome> {
        let owner = ManagedDirectory::open(self.root, "tools")?;
        let root = &owner.path;
        if matches!(key, "flyenv-capturer-setup" | "flyenv-tools-imagecompress")
            && data.get("trialStartTime").is_some_and(|n| !n.is_u64())
        {
            return Err(invalid());
        }
        match key {
            "PWS-JSON-LeftStle" => {
                let width = data["width"]
                    .as_str()
                    .and_then(|w| w.strip_suffix("px"))
                    .and_then(|n| n.parse::<f64>().ok())
                    .filter(|w| (280.0..=900.0).contains(w))
                    .map(|w| w.round() as u32);
                let Some(width) = width else {
                    return self.preserve(key, data);
                };
                writer::missing_fields(root, "app.tools.json", json!({"jsonSplitWidth":width}))
            }
            "flyenv-search-history-key" => {
                let mut saved = data.clone();
                if !data.is_object() {
                    return Err(invalid());
                }
                let Some(port) = saved
                    .get_mut("search")
                    .and_then(Value::as_object_mut)
                    .and_then(|s| s.remove("port"))
                else {
                    return self.preserve(key, data);
                };
                if !port
                    .as_array()
                    .is_some_and(|a| a.iter().all(Value::is_string))
                {
                    return Err(invalid());
                }
                let status = writer::create(root, "flyenv-search-history-key.json", &port)?;
                if saved["search"].as_object().is_some_and(|m| !m.is_empty()) {
                    return self.preserve(key, &saved);
                }
                Ok(status)
            }
            "flyenv-capturer-setup" => {
                if !data["key"]
                    .as_array()
                    .is_some_and(|v| v.iter().all(Value::is_string))
                    || !data["dir"].is_string()
                    || !data["name"].is_string()
                {
                    return Err(invalid());
                }
                let saved = fields(data, &["key", "dir", "name", "trialStartTime"])?;
                writer::create(root, "capturer.json", &saved)
            }
            "flyenv-tools-imagecompress" => {
                if !data["config"].is_object() {
                    return Err(invalid());
                }
                let config = json!({"config":data["config"],"trialStart":data["trialStartTime"].as_u64().unwrap_or(0)});
                if serde_json::to_vec(&config).map_err(|_| invalid())?.len() > 65_536 {
                    return self.preserve(key, data);
                }
                writer::create(root, "image-compress.json", &config)
            }
            _ => Err(invalid()),
        }
    }
}
