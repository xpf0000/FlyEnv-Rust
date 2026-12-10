use flyenv_shared::{Error, Result};
use std::net::{Ipv4Addr, TcpListener};

pub(crate) struct Options {
    pub auth: Option<super::auth::Password>,
    pub port: u16,
    pub timeout: u32,
    pub arguments: Vec<std::ffi::OsString>,
}

pub(crate) fn template() -> Result<String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    Ok(format!(
        "# FlyEnv Redis validation\nbind 127.0.0.1\nport {}\ntimeout 0\nprotected-mode yes\nsave \"\"\nappendonly no\n",
        listener.local_addr()?.port()
    ))
}

pub(crate) fn parse(text: &str) -> Result<Options> {
    let mut port = None;
    let mut timeout = 0;
    for line in text.lines() {
        let words: Vec<_> = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        match words.as_slice() {
            []
            | ["bind", "127.0.0.1"]
            | ["protected-mode", "yes"]
            | ["save", "\"\""]
            | ["appendonly", "no"] => {}
            ["port", value] if port.is_none() => {
                let value = value
                    .parse::<u16>()
                    .ok()
                    .filter(|n| *n >= 1024)
                    .ok_or_else(|| Error::new("argument", "Expected an unprivileged port"))?;
                port = Some(value);
            }
            ["timeout", value] => {
                timeout = value
                    .parse()
                    .map_err(|_| Error::new("argument", "Invalid timeout"))?;
            }
            _ => {
                return Err(Error::new(
                    "argument",
                    "Unsupported directive in validation instance",
                ));
            }
        }
    }
    Ok(Options {
        port: port.ok_or_else(|| Error::new("argument", "Missing port"))?,
        timeout,
        auth: None,
        arguments: ["--save", "", "--appendonly", "no"].map(Into::into).into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restricts_validation_instance_to_loopback_and_owned_files() {
        let template = template().unwrap();
        assert!(parse(&template).is_ok());
        for line in [
            "bind 0.0.0.0",
            "include /tmp/other",
            "logfile /tmp/foreign",
            "appendonly yes",
            "port 80",
            "loadmodule other",
        ] {
            assert!(parse(&format!("{template}\n{line}")).is_err());
        }
        assert!(parse("timeout 0").is_err());
    }
}
