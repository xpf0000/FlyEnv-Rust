// Only these typed fields can reach mongod. The supervisor owns process,
// socket, log and PID paths. Never forward raw YAML or configuration expansions.
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Options {
    pub(super) storage: Storage,
    #[serde(default)]
    pub net: Network,
    #[serde(default)]
    pub(super) system_log: Logging,
    #[serde(skip_serializing_if = "Option::is_none")]
    security: Option<Security>,
    #[serde(skip_serializing_if = "Option::is_none")]
    replication: Option<Replication>,
    #[serde(skip_serializing_if = "Option::is_none")]
    operation_profiling: Option<Profiling>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Storage {
    pub db_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    wired_tiger: Option<WiredTiger>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WiredTiger {
    engine_config: EngineConfig,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EngineConfig {
    #[serde(rename = "cacheSizeGB")]
    cache_size_gb: f64,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Network {
    pub port: Option<u16>,
    pub bind_ip: Option<String>,
    pub ipv6: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_incoming_connections: Option<i32>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Logging {
    pub destination: Option<String>,
    pub log_append: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verbosity: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    log_rotate: Option<Rotation>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Rotation {
    Rename,
    Reopen,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Security {
    #[serde(skip_serializing_if = "Option::is_none")]
    authorization: Option<Authorization>,
    #[serde(skip_serializing_if = "Option::is_none")]
    javascript_enabled: Option<bool>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Authorization {
    Enabled,
    Disabled,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Replication {
    repl_set_name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Profiling {
    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<Mode>,
    #[serde(rename = "slowOpThresholdMs", skip_serializing_if = "Option::is_none")]
    threshold: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slow_op_sample_rate: Option<f64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Mode {
    Off,
    SlowOp,
    All,
}

impl Options {
    pub(super) fn validate(&self) -> Result<()> {
        let invalid = |message| Error::new("config", message);
        if let Some(replica) = &self.replication {
            if replica.repl_set_name.trim().is_empty()
                || replica.repl_set_name.contains(['/', '\0'])
            {
                return Err(invalid("Invalid MongoDB replSetName"));
            }
            if matches!(
                self.security
                    .as_ref()
                    .and_then(|s| s.authorization.as_ref()),
                Some(Authorization::Enabled)
            ) {
                return Err(invalid(
                    "An authenticated replica set requires a keyFile outside the managed MongoDB configuration",
                ));
            }
        }
        if let Some(wt) = &self.storage.wired_tiger
            && !(0.25..=10000.0).contains(&wt.engine_config.cache_size_gb)
        {
            return Err(invalid("Invalid MongoDB cacheSizeGB"));
        }
        if self.net.max_incoming_connections.is_some_and(|n| n < 5) {
            return Err(invalid("Invalid MongoDB maxIncomingConnections"));
        }
        if self.system_log.verbosity.is_some_and(|n| n > 5) {
            return Err(invalid("Invalid MongoDB log verbosity"));
        }
        if matches!(self.system_log.log_rotate, Some(Rotation::Reopen))
            && self.system_log.log_append != Some(true)
        {
            return Err(invalid("MongoDB logRotate reopen requires logAppend"));
        }
        if let Some(p) = &self.operation_profiling
            && p.slow_op_sample_rate
                .is_some_and(|r| !(0.0..=1.0).contains(&r))
        {
            return Err(invalid("Invalid MongoDB slowOpSampleRate"));
        }
        Ok(())
    }

    pub(crate) fn runtime(mut self, bind_ip: String, port: u16) -> Result<String> {
        self.net.bind_ip = Some(bind_ip);
        self.net.port = Some(port);
        self.net.ipv6.get_or_insert(false);
        self.system_log.destination = Some("file".into());
        self.system_log.log_append.get_or_insert(false);
        serde_yaml_ng::to_string(&self).map_err(|_| {
            Error::new(
                "config",
                "Could not render the private MongoDB configuration",
            )
        })
    }
}
