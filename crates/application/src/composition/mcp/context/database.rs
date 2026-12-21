// These defaults follow MCPContextResolver at c39c72d, including the socket
// fallback restored by 8b24415a. Only connection fields are parsed or returned.
use super::*;

pub(super) const FLAGS: &[&str] = &[
    "mysql",
    "mariadb",
    "postgresql",
    "clickhouse",
    "redis",
    "mongodb",
    "memcached",
];

#[derive(Default)]
pub(super) struct Settings {
    pub(super) tcp: Option<std::net::SocketAddr>,
    runtime_user: Option<&'static str>,
    port: String,
    socket: String,
    pub data: String,
}
fn unquote(value: &str) -> &str {
    let v = value.trim();
    let v = v.strip_prefix(['\'', '"']).unwrap_or(v);
    v.strip_suffix(['\'', '"']).unwrap_or(v)
}

fn ini_value(text: &str) -> String {
    let mut quote = None;
    let mut escaped = false;
    let mut value = String::new();
    for c in text.trim().chars() {
        if escaped {
            if !matches!(c, '#' | ';' | '\\' | '"' | '\'') {
                value.push('\\')
            }
            value.push(c);
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if quote == Some(c) {
            quote = None
        } else if quote.is_none() {
            if matches!(c, ';' | '#') {
                break;
            }
            if matches!(c, '\'' | '"') {
                quote = Some(c)
            }
        }
        value.push(c);
    }
    unquote(&value).to_owned()
}

fn mysql(text: &str) -> Settings {
    let mut settings = Settings::default();
    let mut maria = None;
    let mut section = "";
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|s| s.split_once(']')) {
            section = name.0;
            if section == "mariadbd" {
                maria.get_or_insert_with(Settings::default);
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let target = match section {
            "mariadbd" => maria.get_or_insert_with(Settings::default),
            "mysqld" => &mut settings,
            _ => continue,
        };
        match key.trim() {
            "port" => target.port = ini_value(value),
            "socket" => target.socket = ini_value(value).trim().to_string(),
            "datadir" => target.data = ini_value(value),
            _ => (),
        }
    }
    maria.unwrap_or(settings)
}

pub(super) fn parse(flag: &str, text: &str) -> Settings {
    if matches!(flag, "mysql" | "mariadb") {
        return mysql(text);
    }
    let mut out = Settings::default();
    for line in text.lines().map(str::trim).filter(|s| !s.starts_with('#')) {
        if flag == "postgresql" {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let end = value
                .match_indices('#')
                .find_map(|(i, _)| value[..i].ends_with(char::is_whitespace).then_some(i))
                .unwrap_or(value.len());
            let value = unquote(&value[..end]);
            match key.trim() {
                "port" => out.port = value.into(),
                "unix_socket_directories" | "unix_socket_directory" => {
                    out.socket = unquote(value.split(',').next().unwrap_or_default()).into();
                }
                _ => (),
            }
        } else if flag == "redis" {
            let mut words = line.split_whitespace();
            let Some(key) = words.next() else { continue };
            let value = words.collect::<Vec<_>>().join(" ");
            match key {
                "port" => out.port = unquote(&value).into(),
                "unixsocket" => out.socket = unquote(&value).into(),
                "dir" => out.data = unquote(&value).into(),
                _ => (),
            }
        }
    }
    out
}

pub(super) fn password(flag: &str, supplied: Option<&str>, mask: bool) -> Value {
    if !matches!(flag, "mysql" | "mariadb") {
        return Value::Null;
    }
    json!(if mask {
        "******"
    } else {
        supplied.unwrap_or("root")
    })
}

impl Settings {
    pub(super) fn apply_runtime(
        &mut self,
        endpoint: flyenv_module_api::module::LocalDatabaseEndpoint,
    ) {
        self.runtime_user = Some(endpoint.user);
        self.port = endpoint.port.to_string();
        self.socket = endpoint.socket_directory.to_string_lossy().into_owned();
    }

    fn port(&self, flag: &str) -> u64 {
        if let Some(endpoint) = self.tcp {
            return u64::from(endpoint.port());
        }
        let default = match flag {
            "mysql" | "mariadb" => 3306,
            "postgresql" => 5432,
            "redis" => 6379,
            "mongodb" => return 27017,
            "memcached" => return 11211,
            // ClickHouse is allowed by the upstream enum but has no port branch.
            _ => return 0,
        };
        self.port
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|p| *p > 0)
            .unwrap_or(default)
    }
    pub(super) fn socket(&self, flag: &str) -> Option<PathBuf> {
        match flag {
            "mysql" | "mariadb" if self.socket.is_empty() => Some("/tmp/mysql.sock".into()),
            "postgresql" if !self.socket.is_empty() => {
                Some(Path::new(&self.socket).join(format!(".s.PGSQL.{}", self.port(flag))))
            }
            "mysql" | "mariadb" | "redis" if !self.socket.is_empty() => {
                Some(self.socket.clone().into())
            }
            _ => None,
        }
    }

    pub(super) fn connection(
        &self,
        out: &mut Value,
        flag: &str,
        supplied: Option<&str>,
        mask: bool,
    ) {
        let mut hints = json!({"host":"default"});
        let mut warnings = vec![];
        let mut notes = vec![];
        let port = self.port(flag);
        if port != 0 {
            hints["port"] = json!(if self.port.is_empty() {
                "default"
            } else {
                "config"
            })
        }
        if matches!(flag, "mysql" | "mariadb" | "postgresql" | "redis") {
            if self.port.is_empty() {
                warnings.push(format!(
                    "Configured port not found, fallback to default {port}."
                ));
            }
            hints["socket"] = json!(if self.socket.is_empty() {
                "default"
            } else {
                "config"
            });
        }
        let user = match flag {
            "mysql" | "mariadb" => {
                hints["password"] = json!(if supplied.is_some_and(|s| !s.is_empty()) {
                    "runtime"
                } else {
                    "default"
                });
                notes.push("Use socket on macOS/Linux when available.");
                Some("root")
            }
            "postgresql" => Some("postgres"),
            _ => None,
        };
        if user.is_some() {
            hints["user"] = json!("default")
        }
        if self.runtime_user.is_some() {
            for key in ["host", "user", "port", "socket"] {
                hints[key] = json!("runtime");
            }
        }
        out["user"] = json!(self.runtime_user.or(user));
        // libpq accepts a socket directory as host. A matching TCP port
        // might belong to another server when only the Unix socket is active.
        out["host"] = if let Some(endpoint) = self.tcp {
            hints["host"] = json!("runtime");
            hints["port"] = json!("runtime");
            json!(endpoint.ip())
        } else if self.runtime_user.is_some() {
            json!(self.socket)
        } else {
            json!("127.0.0.1")
        };
        out["password"] = password(flag, supplied, mask);
        out["port"] = json!(port);
        if let Some(socket) = self.socket(flag) {
            out["socket"] = json!(socket)
        }
        out["warnings"] = json!(warnings);
        out["notes"] = json!(notes);
        out["sourceHints"] = hints;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn result(flag: &str, text: &str) -> Value {
        let mut output = json!({});
        parse(flag, text).connection(&mut output, flag, None, false);
        output
    }
    #[test]
    fn mysql_maria_precedence_defaults_and_masking() {
        for db in ["mysql", "mariadb"] {
            let first = result(db, "[client]\nport=22\n[mysqld]\nport='3307' ; comment");
            assert_eq!(first["port"], 3307);
            assert_eq!(first["socket"], "/tmp/mysql.sock");
            assert_eq!(first["sourceHints"]["socket"], "default");
            let parsed = parse(
                db,
                "[mariadbd]\nsocket='/tmp/local db.sock'\ndatadir=\"/demo/sql 84\"\n[mysqld]\nport=4000",
            );
            assert_eq!(parsed.data, "/demo/sql 84");
            let mut v = json!({});
            parsed.connection(&mut v, db, Some("synthetic"), true);
            assert_eq!(v["password"], "******");
            assert_eq!(v["sourceHints"]["password"], "runtime");
            assert_eq!(v["port"], 3306);
            assert_eq!(v["socket"], "/tmp/local db.sock");
            assert_eq!(password(db, None, false), "root");
            assert_eq!(password(db, Some("synthetic"), false), "synthetic");
        }
    }
    #[test]
    fn sockets_and_configured_port_sources() {
        for key in ["unix_socket_directories", "unix_socket_directory"] {
            let row = result(
                "postgresql",
                &format!("#port = 20\nport = '5434' # comment\n{key} = '/first, /other'"),
            );
            assert_eq!(row["socket"], "/first/.s.PGSQL.5434");
            assert_eq!(row["user"], "postgres");
            assert!(row["password"].is_null());
        }
        let redis = "port 6390\nunixsocket '/demo/db.sock'\ndir \"/demo/data dir\"";
        assert_eq!(result("redis", redis)["socket"], "/demo/db.sock");
        assert_eq!(parse("redis", redis).data, "/demo/data dir");
        for (db, port) in [
            ("redis", 6379),
            ("postgresql", 5432),
            ("mongodb", 27017),
            ("memcached", 11211),
            ("clickhouse", 0),
        ] {
            let row = result(db, "");
            assert_eq!(row["port"], port);
            assert!(row.get("socket").is_none());
            assert!(row["password"].is_null());
        }
    }
}
