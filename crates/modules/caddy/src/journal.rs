//! Validate adapted writer options on disposable files. Give the main journal
//! one writer for append, rollover and live clear.
use super::*;
use crate::archive::Policy;
use flyenv_core::files;
use flyenv_shared::Error;
use serde_json::{Value, json};
use std::time::Duration;

fn default_writer(path: &Path, size: u64) -> Value {
    // Both supported adapters map the original decimal 1gb / 720h to these units.
    json!({"output":"file","filename":path,"roll_size_mb":size,"roll_keep":5,"roll_keep_days":30})
}

impl CaddyModule {
    fn journal_destination(&self, filename: &str) -> Result<PathBuf> {
        let path = self.owner.path.join(filename);
        if path == self.owner.path.join(self.engine.journal()) {
            return self.private_log(self.engine.journal());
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
        let journal = self.private_log(self.engine.journal())?;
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
        // Site access logs can cause adapt to emit a filter-only default
        // logger. Keep its exclusions but use the template's rotation policy.
        if self.engine == Engine::Caddy
            && loggers["default"].get("writer").is_none()
            && let Some(global) = loggers.get("global_log")
            && global["writer"]["filename"].as_str().map(Path::new) == Some(&journal)
        {
            let writer = global["writer"].clone();
            loggers["default"]["writer"] = writer;
        }
        let mut paths = Vec::new();
        for (name, logger) in loggers {
            let writer = &mut logger["writer"];
            match writer["output"].as_str() {
                None | Some("stderr" | "stdout") if name == "default" => {
                    let size = match self.engine {
                        Engine::Caddy => 954,
                        Engine::FrankenPhp => 96,
                    };
                    *writer = default_writer(&journal, size);
                }
                None | Some("stderr" | "stdout") => {
                    *writer = json!({"output":"file","filename":journal});
                }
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
                    format!("The default logger must use {}", self.engine.journal()),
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
fn writer_policy(writer: &Value) -> Result<Policy> {
    let options = writer
        .as_object()
        .ok_or_else(|| Error::new("config", "Missing primary Caddy file writer"))?;
    for key in options.keys() {
        if !matches!(
            key.as_str(),
            "output"
                | "filename"
                | "roll"
                | "roll_size_mb"
                | "roll_keep"
                | "roll_keep_days"
                | "roll_gzip"
                | "roll_compression"
        ) {
            return Err(Error::new(
                "config",
                format!("Unsupported primary Caddy log option: {key}"),
            ));
        }
    }
    // OpenWriter in both supported engines applies these values when an
    // explicit file writer omits a field or the Caddyfile adapter emits zero.
    let number = |key: &str, default| -> Result<u64> {
        match writer.get(key) {
            None => Ok(default),
            Some(value) => value
                .as_u64()
                .map(|v| if v == 0 { default } else { v })
                .ok_or_else(|| {
                    Error::new("config", format!("Invalid primary Caddy log option: {key}"))
                }),
        }
    };
    let gzip = match writer.get("roll_compression") {
        None => writer["roll_gzip"] != false,
        Some(value) if value == "gzip" => true,
        Some(value) if value == "none" => false,
        Some(_) => {
            return Err(Error::new(
                "config",
                "Unsupported primary Caddy roll_compression. Use gzip or none.",
            ));
        }
    };
    Ok(Policy {
        limit: if writer["roll"] == false {
            0
        } else {
            number("roll_size_mb", 100)?
                .checked_mul(1024 * 1024)
                .ok_or_else(|| Error::new("config", "Invalid roll size"))?
        },
        keep: usize::try_from(number("roll_keep", 10)?)
            .map_err(|_| Error::new("config", "Invalid archive count"))?,
        age: Duration::from_secs(
            number("roll_keep_days", 90)?
                .checked_mul(86400)
                .ok_or_else(|| Error::new("config", "Invalid archive age"))?,
        ),
        gzip,
    })
}

pub(super) fn stream_primary(config: &mut Value, primary: &Path) -> Result<Policy> {
    let loggers = config["logging"]["logs"]
        .as_object_mut()
        .ok_or_else(|| Error::new("config", "Missing Caddy logging configuration"))?;
    let primary_writer = &loggers["default"]["writer"];
    let policy = writer_policy(primary_writer)?;
    let is_primary =
        |logger: &Value| logger["writer"]["filename"].as_str().map(Path::new) == Some(primary);
    for (name, logger) in loggers
        .iter()
        .filter(|(name, log)| *name != "default" && is_primary(log))
    {
        // A shared file has one rollover policy. Inherit omitted options;
        // explicitly conflicting settings must not disappear on conversion.
        let overrides = logger["writer"]
            .as_object()
            .ok_or_else(|| Error::new("config", "Expected file writer"))?;
        let mut merged = primary_writer.clone();
        if overrides.contains_key("roll_gzip") {
            merged
                .as_object_mut()
                .ok_or_else(|| Error::new("config", "Expected primary file writer"))?
                .remove("roll_compression");
        }
        for (option, value) in overrides {
            merged[option] = value.clone();
        }
        if writer_policy(&merged)? != policy {
            return Err(Error::new(
                "config",
                format!("Logger {name} specifies a different rotation policy for caddy.log"),
            ));
        }
    }
    for logger in loggers.values_mut().filter(|log| is_primary(log)) {
        logger["writer"] = json!({"output":"stderr"});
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

#[cfg(test)]
mod tests {
    use super::*;

    fn adapted(path: &Path, options: Value) -> Value {
        let mut writer = json!({"output":"file","filename":path});
        writer
            .as_object_mut()
            .unwrap()
            .extend(options.as_object().unwrap().clone());
        json!({"logging":{"logs":{"default":{"writer":writer}}}})
    }

    #[test]
    fn distinguish_explicit_file_defaults_from_the_flyenv_template() {
        let path = Path::new("/private-test/caddy.log");
        for opts in [
            json!({}),
            json!({"roll_size_mb":0,"roll_keep":0,"roll_keep_days":0}),
        ] {
            let policy = stream_primary(&mut adapted(path, opts), path).unwrap();
            assert_eq!(
                (policy.limit, policy.keep, policy.age.as_secs()),
                (100 << 20, 10, 90 * 86400)
            );
        }
        let explicit = stream_primary(&mut adapted(path, json!({"roll_size_mb":1})), path).unwrap();
        assert_eq!((explicit.limit, explicit.keep), (1 << 20, 10));
        let template = stream_primary(&mut adapted(path, default_writer(path, 954)), path).unwrap();
        assert_eq!(
            (template.limit, template.keep, template.age.as_secs()),
            (954 << 20, 5, 30 * 86400)
        );
    }

    #[test]
    fn validate_only_options_for_the_shared_primary_log() {
        let path = Path::new("/private-test/caddy.log");
        for opts in [
            json!({"roll_compression":"zstd"}),
            json!({"roll_interval":3600000000000u64}),
        ] {
            let key = opts.as_object().unwrap().keys().next().unwrap().clone();
            let err = stream_primary(&mut adapted(path, opts), path)
                .err()
                .unwrap();
            assert!(err.message.contains(&key));
        }
        let plain =
            stream_primary(&mut adapted(path, json!({"roll_compression":"none"})), path).unwrap();
        assert!(!plain.gzip);
        let mut document = adapted(path, json!({"roll_size_mb":1}));
        document["logging"]["logs"]["requests"] =
            json!({"writer":{"output":"file","filename":path,"roll_keep":2}});
        assert!(stream_primary(&mut document, path).is_err());
        let mut compression = adapted(path, json!({"roll_compression":"none"}));
        compression["logging"]["logs"]["requests"] =
            json!({"writer":{"output":"file","filename":path,"roll_gzip":true}});
        assert!(stream_primary(&mut compression, path).is_err());
        let side = json!({"output":"file","filename":"/private-test/logs/extra.log","roll_compression":"zstd"});
        document["logging"]["logs"]["requests"]["writer"] = side.clone();
        stream_primary(&mut document, path).unwrap();
        assert_eq!(document["logging"]["logs"]["requests"]["writer"], side);
    }
}
