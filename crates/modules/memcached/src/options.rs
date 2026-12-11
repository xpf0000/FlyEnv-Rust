//! Memcached consumes argv, so each permitted switch is parsed without a shell.
use flyenv_shared::{Error, Result};
use std::{collections::BTreeSet, ffi::OsString};
pub(super) const DEFAULT: &str =
    "# One Memcached option per line\n-l 127.0.0.1\n-p 11211\n-U 0\n-m 64\n-c 1024\n-t 4\n-vv\n";

pub(super) struct Options {
    pub port: u16,
    pub args: Vec<OsString>,
}
pub(super) fn parse(text: &str) -> Result<Options> {
    if text.len() > 64 * 1024 {
        return Err(Error::new("size", "Memcached options exceed 64 KiB"));
    }
    let mut args = vec!["-l".into(), "127.0.0.1".into(), "-U".into(), "0".into()];
    let mut port = 11211;
    let mut seen = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || {
            Error::new(
                "config",
                format!("Invalid or duplicate Memcached option on line {}", i + 1),
            )
        };
        let mut words = line.split_ascii_whitespace();
        let key = words.next().ok_or_else(invalid)?;
        let value = words.next();
        let unique = if matches!(key, "-v" | "-vv" | "-vvv") {
            "verbosity"
        } else {
            key
        };
        if words.next().is_some() || !seen.insert(unique) {
            return Err(invalid());
        }
        match (key, value) {
            ("-l", Some("127.0.0.1")) | ("-U", Some("0")) => (),
            ("-v" | "-vv" | "-vvv", None) => args.push(key.into()),
            ("-p", Some(v)) => {
                port = v.parse().ok().filter(|n| *n > 0).ok_or_else(invalid)?;
            }
            ("-m" | "-c" | "-t", Some(v)) => {
                let n = v
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n > 0 && *n <= i32::MAX as u32)
                    .ok_or_else(invalid)?;
                if key == "-t" && n > 64 {
                    return Err(invalid());
                }
                args.extend([key.into(), n.to_string().into()]);
            }
            _ => return Err(invalid()),
        }
    }
    args.extend(["-p".into(), port.to_string().into()]);
    Ok(Options { port, args })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_private_foreground_options_can_be_saved() {
        assert_eq!(parse(DEFAULT).unwrap().port, 11211);
        assert_eq!(parse("# tuned\n-p 20000\n-m 4\n-v").unwrap().port, 20000);
        for input in [
            "-l 0.0.0.0",
            "-U 11211",
            "-d",
            "-P /another/pid",
            "-p 0",
            "-p 33\n-p 34",
            "-vv\n-v",
            "-p 123 other",
            "-t 0",
            "-m -1",
        ] {
            assert!(parse(input).is_err(), "{input}");
        }
    }
}
