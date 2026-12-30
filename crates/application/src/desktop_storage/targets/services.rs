use super::*;

impl Targets<'_> {
    pub(super) fn podman(&self, key: &str, data: &Value) -> Result<Outcome> {
        let field = if key == "flyenv-podman-compose-list" {
            let rows = data;
            let mut projects = Vec::new();
            for row in rows.as_array().ok_or_else(invalid)? {
                let mut project = fields(row, &["id", "name", "flag", "comment", "paths"])?;
                if project["comment"].is_null() {
                    project["comment"] = json!("");
                }
                if ["id", "name", "flag", "comment"]
                    .iter()
                    .any(|key| !project[*key].is_string())
                    || !project["paths"]
                        .as_array()
                        .is_some_and(|paths| paths.iter().all(Value::is_string))
                {
                    return Err(invalid());
                }
                projects.push(project);
            }
            json!({"projects": projects})
        } else {
            let mirrors = data;
            if !mirrors
                .as_array()
                .is_some_and(|list| list.iter().all(Value::is_string))
            {
                return Err(invalid());
            }
            json!({"mirrors": mirrors})
        };
        writer::missing_fields(self.root, "podman-projects.json", field)
    }

    pub(super) fn java(&self, key: &str, data: &Value) -> Result<Outcome> {
        let (module, name) = if key == "flyenv-neo4j-java-bindings" {
            ("neo4j", "java-bindings.json")
        } else {
            ("kafka", "flyenv-kafka-java-bindings.json")
        };
        let mut bindings = json!({});
        for (bin, choice) in data.as_object().ok_or_else(invalid)? {
            let home = choice["javaHome"]
                .as_str()
                .filter(|p| Path::new(p).is_absolute())
                .ok_or_else(invalid)?;
            let n = &choice["javaMajor"];
            let major = n
                .as_u64()
                .or_else(|| n.as_str()?.parse().ok())
                .filter(|m| *m > 0 && *m <= u32::MAX as u64)
                .ok_or_else(invalid)?;
            if !Path::new(bin).is_absolute() {
                return Err(invalid());
            }
            let bin = Path::new(bin).components().collect::<std::path::PathBuf>();
            bindings[bin.to_str().ok_or_else(invalid)?] =
                json!({"javaHome":home,"javaMajor":major});
        }
        let owner = ManagedDirectory::open(self.root, module)?;
        writer::missing_fields(&owner.path, name, bindings)
    }

    #[cfg(target_os = "macos")]
    pub(super) fn tunnels(&self, data: &Value) -> Result<Outcome> {
        let mut tunnels = Vec::new();
        for row in data.as_array().ok_or_else(invalid)? {
            let mut tunnel = fields(
                row,
                &[
                    "id",
                    "apiToken",
                    "tunnelName",
                    "tunnelId",
                    "cloudflaredBin",
                    "accountId",
                ],
            )?;
            if ["id", "apiToken", "tunnelId", "cloudflaredBin", "accountId"]
                .iter()
                .any(|k| !tunnel[*k].is_string())
            {
                return Err(invalid());
            }
            let mut records = Vec::new();
            for rule in row["dns"].as_array().ok_or_else(invalid)? {
                records.push(fields(
                    rule,
                    &[
                        "id",
                        "subdomain",
                        "zoneId",
                        "zoneName",
                        "localService",
                        "protocol",
                    ],
                )?);
            }
            tunnel["dns"] = Value::Array(records);
            tunnels.push(tunnel);
        }
        // A refreshed token, runtime PID and busy state are never restored.
        let data = Value::Array(tunnels);
        flyenv_cloudflare_tunnel::validate_desktop_entries(&data)?;
        writer::module(self.root, "cloudflare-tunnel", "tunnels.json", &data)
    }
}
