//! Validate adapted writer options on disposable files. Give the main journal
//! one writer for append, rollover and live clear.
use super::*;
use crate::archive::Policy;
use flyenv_core::files;
use flyenv_shared::Error;
use serde_json::{Value, json};
use std::time::Duration;

fn default_writer(path: &Path) -> Value {
    // Both supported adapters map the original decimal 1gb / 720h to these units.
    json!({"output":"file","filename":path,"roll_size_mb":954,"roll_keep":5,"roll_keep_days":30})
}

impl CaddyModule {
    fn journal_destination(&self, filename: &str) -> Result<PathBuf> {
        let path = self.owner.path.join(filename);
        if path == self.owner.path.join("caddy.log") {
            return self.log_path("error");
        }
        let logs = self.owner.path.join("logs");
        if path.parent() != Some(logs.as_path()) || path.extension().is_none_or(|ext| ext != "log")
        {
            return Err(Error::new(
                "logPath",
                "Use caddy.log or a .log file in the Caddy logs directory",
            ));
        }
        self.owner.create_subdirectory(Path::new("logs"))?;
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }

    pub(super) fn runtime_logs(&self, config: &mut Value) -> Result<Vec<PathBuf>> {
        let journal = self.log_path("error")?;
        let logs = &mut config["logging"]["logs"];
        if logs.is_null() {
            *logs = json!({});
        }
        let loggers = logs
            .as_object_mut()
            .ok_or_else(|| Error::new("config", "Invalid Caddy logging configuration"))?;
        if !loggers.contains_key("default") {
            let global = loggers.remove("global_log").unwrap_or_else(|| json!({}));
            loggers.insert("default".into(), global);
        }
        let mut paths = Vec::new();
        for (name, logger) in loggers {
            let writer = &mut logger["writer"];
            match writer["output"].as_str() {
                None | Some("stderr" | "stdout") => *writer = default_writer(&journal),
                Some("discard") if name != "default" => continue,
                Some("file") => (),
                _ => {
                    return Err(Error::new(
                        "logPath",
                        "Use an assigned file for Caddy service logs",
                    ));
                }
            }
            let filename = writer["filename"]
                .as_str()
                .ok_or_else(|| Error::new("logPath", "Missing Caddy log filename"))?;
            let path = self.journal_destination(filename)?;
            if name == "default" && path != journal {
                return Err(Error::new(
                    "logPath",
                    "The default Caddy logger must use caddy.log",
                ));
            }
            writer["filename"] = json!(path);
            paths.push(path);
        }
        Ok(paths)
    }

    pub(super) fn check_log_destinations(&self, paths: &[PathBuf]) -> Result<()> {
        for path in paths {
            self.journal_destination(
                path.to_str()
                    .ok_or_else(|| Error::new("logPath", "Invalid Caddy log path"))?,
            )?;
        }
        Ok(())
    }
}
pub(super) fn stream_primary(config: &mut Value, primary: &Path) -> Result<Policy> {
    let loggers = config["logging"]["logs"]
        .as_object_mut()
        .ok_or_else(|| Error::new("config", "Missing Caddy logging configuration"))?;
    let writer = &loggers["default"]["writer"];
    let size = writer["roll_size_mb"].as_u64().unwrap_or(954);
    let policy = Policy {
        limit: if writer["roll"] == false {
            0
        } else {
            size.checked_mul(1024 * 1024)
                .ok_or_else(|| Error::new("config", "Invalid roll size"))?
        },
        keep: usize::try_from(writer["roll_keep"].as_u64().unwrap_or(5))
            .map_err(|_| Error::new("config", "Invalid archive count"))?,
        age: Duration::from_secs(
            writer["roll_keep_days"]
                .as_u64()
                .unwrap_or(30)
                .saturating_mul(86400),
        ),
        gzip: writer["roll_gzip"] != false,
    };
    for logger in loggers.values_mut() {
        if logger["writer"]["filename"].as_str().map(Path::new) == Some(primary) {
            logger["writer"] = json!({"output":"stderr"});
        }
    }
    Ok(policy)
}

pub(super) fn validation_config(config: &Value, directory: &Path) -> Value {
    let mut validation = config.clone();
    if let Some(loggers) = validation["logging"]["logs"].as_object_mut() {
        for (n, logger) in loggers.values_mut().enumerate() {
            if logger["writer"]["output"] == "file" {
                logger["writer"]["filename"] = json!(directory.join(format!("validate-{n}.log")));
            }
        }
    }
    validation
}
