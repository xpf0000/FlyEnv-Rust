//! frps configuration. Only a transient local port probe runs here.
#[cfg(test)]
mod tests;

use crate::profiles::{directory, exists, read, write};
use flyenv_shared::{Error, Result};
use std::{
    io::ErrorKind,
    net::{IpAddr, TcpListener},
    path::{Path, PathBuf},
};
use toml::{Table, Value};
use url::Url;

fn secret<const N: usize>() -> Result<String> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|err| Error::new("random", err))?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    Ok(bytes
        .into_iter()
        .flat_map(|b| {
            [
                HEX[usize::from(b >> 4)] as char,
                HEX[usize::from(b & 15)] as char,
            ]
        })
        .collect())
}

fn defaults() -> Result<String> {
    let token = secret::<24>()?;
    let password = secret::<18>()?;
    Ok(format!(
        r#"# frps 配置（TOML）。修改后保存，服务运行中保存会自动重启。
bindAddr = "127.0.0.1"
bindPort = 7000

# 鉴权：frpc 必须配置相同的 token
auth.method = "token"
auth.token = "{token}"

# 管理面板 http://127.0.0.1:7500
webServer.addr = "127.0.0.1"
webServer.port = 7500
webServer.user = "admin"
webServer.password = "{password}"

# 日志输出到 stdout，由 FlyEnv 收集
log.to = "console"
log.level = "info"
# 关闭 ANSI 颜色码，否则日志查看器会残留 1;34m / 0m 之类的转义片段
log.disablePrintColor = true
log.maxDays = 3
"#
    ))
}

pub fn prepare(root: &Path) -> Result<PathBuf> {
    directory(root)?;
    let path = root.join("frps.toml");
    if !exists(&path)? {
        write(&path, &defaults()?, true)?;
    }
    Ok(path)
}

fn port(value: &Value) -> Option<u16> {
    u16::try_from(value.as_integer()?).ok().filter(|p| *p != 0)
}

pub fn preflight(root: &Path) -> Result<PathBuf> {
    let path = prepare(root)?;
    // Go templates and nonliteral endpoints need frps's native parser.
    if let Ok(config) = read(&path)?.parse::<Table>() {
        let host = config
            .get("bindAddr")
            .map_or(Some("0.0.0.0"), Value::as_str);
        let port = config.get("bindPort").map_or(Some(7000), port);
        if let (Some(ip), Some(port)) = (host.and_then(|h| h.parse::<IpAddr>().ok()), port) {
            let probe = TcpListener::bind((ip, port)).map_err(|err| match err.kind() {
                ErrorKind::AddrInUse => Error::new(
                    "portInUse",
                    format!("{ip}:{port} is in use. Change bindPort in frps.toml."),
                ),
                _ => err.into(),
            })?;
            drop(probe);
        }
    }
    Ok(path)
}

pub fn dashboard(root: &Path) -> Result<String> {
    dashboard_url(&read(&prepare(root)?)?)
}

fn dashboard_url(content: &str) -> Result<String> {
    let config = content.parse::<Table>().map_err(|_| {
        Error::new(
            "dashboardConfig",
            "Cannot read the dashboard address in frps.toml.",
        )
    })?;
    let Some(web) = config.get("webServer").and_then(Value::as_table) else {
        return Ok(String::new());
    };
    let Some(port) = web.get("port").and_then(port) else {
        return Ok(String::new());
    };
    let invalid = || Error::new("dashboardAddress", "Invalid dashboard address.");
    let addr = web
        .get("addr")
        .map_or(Some(""), Value::as_str)
        .ok_or_else(invalid)?;
    let host = match addr {
        "" | "0.0.0.0" | "::" => "127.0.0.1".to_owned(),
        s if s.parse::<std::net::Ipv6Addr>().is_ok() => format!("[{s}]"),
        s if s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) =>
        {
            s.to_owned()
        }
        _ => return Err(invalid()),
    };
    let secure = web.get("tls").and_then(Value::as_table).is_some_and(|tls| {
        ["certFile", "keyFile"].iter().all(|key| {
            tls.get(*key)
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        })
    });
    let scheme = if secure { "https" } else { "http" };
    let url = Url::parse(&format!("{scheme}://{host}:{port}")).map_err(|_| invalid())?;
    Ok(url.to_string())
}
