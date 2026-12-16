use super::*;
use flyenv_core::files;
use flyenv_module_api::{
    files::{LogChunk, LogCursor},
    module::LogProvider,
};
use std::os::unix::fs::DirBuilderExt;
fn sanitize(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                let key = key.to_ascii_lowercase();
                if key == "key"
                    || ["token", "password", "secret", "authorization"]
                        .iter()
                        .any(|word| key.contains(word))
                {
                    *v = json!("***");
                } else {
                    sanitize(v);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(sanitize),
        Value::String(s) if s.chars().count() > 500 => {
            *s = format!(
                "{}...({} chars)",
                s.chars().take(500).collect::<String>(),
                s.chars().count()
            );
        }
        _ => (),
    }
}

impl Runtime {
    fn log(&self, kind: &str) -> Result<PathBuf> {
        if kind != "audit" {
            return Err(Error::new("selection", "Unknown MCP log"));
        }
        let parent = self.root.join("mcp");
        if parent.is_symlink() {
            return Err(Error::new("ownership", "Unexpected MCP directory"));
        }
        Ok(parent.join("audit.log"))
    }
    pub(super) fn audit(&self, name: &str, mut args: Value, success: bool, error: Option<String>) {
        // MCPAudit.log never writes arbitrary or unregistered tool payloads
        // to the public file. Plugin diagnostics have a separate owner.
        if name != "read_resource" && CATALOG.tool(name).is_none() {
            return;
        }
        sanitize(&mut args);
        let mut record = json!({"time":chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true),"tool":name,"args":args,"success":success});
        if let Some(error) = error {
            record["error"] = Value::String(error)
        }
        self.append_audit(record);
    }
    pub(super) fn append_audit(&self, record: Value) {
        let Ok(path) = self.log("audit") else { return };
        if let Some(dir) = path.parent()
            && !dir.exists()
        {
            let _ = std::fs::DirBuilder::new().mode(0o700).create(dir);
        }
        let _ = files::append_log_line(&path, &self.root, &record.to_string());
    }
}
impl LogProvider for Mcp {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(&self.runtime.log(kind)?, &self.runtime.root, kind, cursor)
    }
    fn clear(&self, _kind: &str) -> Result<LogChunk> {
        Err(Error::new(
            "confirmation",
            "Confirm the MCP audit log before clearing",
        ))
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        files::clear_module_log(&self.runtime.log(kind)?, &self.runtime.root, kind, Some(id))
    }
}

#[test]
fn nested_secrets_do_not_reach_the_log() {
    let mut data = json!({"ssl":{"key":"private"},"list":[{"authToken":"private"}],"version":"9"});
    sanitize(&mut data);
    assert_eq!(
        data,
        json!({"ssl":{"key":"***"},"list":[{"authToken":"***"}],"version":"9"})
    );
}
