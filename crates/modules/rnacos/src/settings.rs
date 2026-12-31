use super::*;

pub(super) struct Settings {
    pub env: BTreeMap<String, String>,
    pub http: u16,
    pub console: u16,
    pub tcp: Vec<u16>,
    pub text: String,
}
const CONSOLE: &str = "RNACOS_HTTP_CONSOLE_PORT";

pub(super) fn legacy_console(text: &str) -> u16 {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(k, _)| k.trim() == CONSOLE)
        .and_then(|(_, v)| {
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(v);
            v.trim().parse::<u16>().ok().filter(|v| *v > 0)
        })
        .unwrap_or(10848)
}

pub(super) fn parse(text: String) -> Result<Settings> {
    if text.contains('\0') {
        return Err(Error::new("config", "Invalid NUL in rnacos.env"));
    }
    let mut env = BTreeMap::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.is_empty() {
            continue;
        }
        // The supervisor also sees these variables. Do not load code into it from the env file.
        if k.starts_with("DYLD_")
            || (cfg!(target_os = "linux") && k.starts_with("LD_"))
            || matches!(k, "ENV" | "BASH_ENV" | "SHELLOPTS" | "BASHOPTS" | "PS4")
        {
            return Err(Error::new(
                "config",
                "Unsafe supervisor environment variable",
            ));
        }
        env.insert(k.to_owned(), v.to_owned());
    }
    for host in ["RNACOS_SDK_HOST", "RNACOS_CONSOLE_HOST"] {
        env.entry(host.into()).or_insert_with(|| "127.0.0.1".into());
    }
    let port = |key: &str, default: Option<u16>| -> Result<u16> {
        let value = match env.get(key) {
            Some(raw) => raw.parse::<u16>().ok(),
            None => default,
        };
        value
            .filter(|p| *p > 0)
            .ok_or_else(|| Error::new("config", format!("Invalid R-Nacos port for {key}")))
    };
    let http = port("RNACOS_HTTP_PORT", Some(8848))?;
    let grpc = port("RNACOS_GRPC_PORT", http.checked_add(1000))?;
    let console = port(CONSOLE, http.checked_add(2000))?;
    if grpc == http || grpc == console {
        return Err(Error::new("config", "R-Nacos needs a separate gRPC port"));
    }
    let mut tcp = vec![http, grpc];
    if console != http {
        tcp.push(console);
    }
    Ok(Settings {
        env,
        http,
        console,
        tcp,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ports_follow_the_http_override_and_console_can_share_http() {
        let s = parse(" # x=unused\nK=1\nK=2=3\nRNACOS_HTTP_PORT=12000\n".into()).unwrap();
        assert_eq!(s.env["K"], "2=3");
        assert_eq!(s.tcp, [12000, 13000, 14000]);
        assert_eq!(
            parse("RNACOS_HTTP_CONSOLE_PORT=8848".into()).unwrap().tcp,
            [8848, 9848]
        );
        for invalid in [
            "RNACOS_HTTP_PORT=65536",
            "RNACOS_HTTP_PORT=65000",
            "RNACOS_HTTP_PORT=0",
            "RNACOS_GRPC_PORT=8848",
            "DYLD_INSERT_LIBRARIES=x",
        ] {
            assert!(parse(invalid.into()).is_err());
        }
    }
    #[test]
    fn first_legacy_console_port_is_unquoted_and_range_checked() {
        assert_eq!(
            legacy_console("  RNACOS_HTTP_CONSOLE_PORT = ' 1122 ' \nRNACOS_HTTP_CONSOLE_PORT=3344"),
            1122
        );
        assert_eq!(
            legacy_console("RNACOS_HTTP_CONSOLE_PORT = \"65535\""),
            65535
        );
        for value in ["0", "65536", "abc", "1.5", ""] {
            assert_eq!(legacy_console(&format!("{CONSOLE}={value}")), 10848);
        }
    }
}
