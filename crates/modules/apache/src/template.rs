//! Seed a binary-specific pair from httpd's installed configuration. Only
//! validated global values cross into the private, unprivileged server.
use super::{ApacheModule, document::parse};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    io::Read,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

fn source_path(bin: &Path) -> Result<PathBuf> {
    let output = isolated_output(
        Command::new(bin)
            .arg("-V")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C"),
        Duration::from_secs(5),
        || Ok(()),
    )?;
    let text = String::from_utf8_lossy(&output.stdout);
    let define = |prefix: &str| {
        text.lines().find_map(|line| {
            line.trim()
                .strip_prefix(prefix)?
                .strip_suffix('"')
                .filter(|s| !s.is_empty())
        })
    };
    let missing = || {
        Error::new(
            "installation",
            "httpd -V did not report a configuration file",
        )
    };
    if !output.status.success() {
        return Err(Error::new(
            "installation",
            String::from_utf8_lossy(&output.stderr).trim(),
        ));
    }
    let file = PathBuf::from(define("-D SERVER_CONFIG_FILE=\"").ok_or_else(missing)?);
    if file.is_absolute() {
        return Ok(file);
    }
    let prefix = define("-D HTTPD_ROOT=\"")
        .map(Path::new)
        .filter(|p| p.is_absolute())
        .or_else(|| bin.parent()?.parent())
        .ok_or_else(missing)?;
    Ok(prefix.join(file))
}

fn editable(source: &str) -> String {
    let mut level = "warn";
    let mut common = std::collections::BTreeMap::new();
    let mut depth = 0usize;
    let logical = source.replace("\\\r\n", "").replace("\\\n", "");
    for line in logical.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("</") {
            let Some(next) = depth.checked_sub(1) else {
                break;
            };
            depth = next;
        } else if line.starts_with('<') {
            depth += 1;
        } else if depth == 0 {
            let mut words = line.split_ascii_whitespace();
            let (Some(name), Some(value), None) = (words.next(), words.next(), words.next()) else {
                continue;
            };
            let Some(key) = [
                "LogLevel",
                "KeepAlive",
                "KeepAliveTimeout",
                "MaxKeepAliveRequests",
                "LimitRequestBody",
            ]
            .into_iter()
            .find(|key| key.eq_ignore_ascii_case(name)) else {
                continue;
            };
            if parse(&format!("Listen 127.0.0.1:18089\n{key} {value}\n")).is_err() {
                continue;
            }
            if key == "LogLevel" {
                level = value;
            } else {
                common.insert(key, value);
            }
        }
    }
    let mut text = format!("Timeout 120\nListen 127.0.0.1:18089\nLogLevel {level}\n");
    for (key, value) in common {
        text.push_str(&format!("{key} {value}\n"));
    }
    text
}

impl ApacheModule {
    pub(super) fn seed_template(&self, bin: &Path) -> Result<String> {
        let path = source_path(bin)?;
        let file = File::options()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(&path)?;
        let mut source = String::new();
        if !file.metadata()?.is_file()
            || file.take(1024 * 1024 + 1).read_to_string(&mut source)? > 1024 * 1024
        {
            return Err(Error::new(
                "config",
                "Expected an Apache configuration up to 1 MiB",
            ));
        }
        self.verified_bin(bin)?;
        Ok(format!(
            "# FlyEnv Apache — {}\n{}{}",
            path.display().to_string().escape_debug(),
            editable(&source),
            self.managed_template(bin)?
        ))
    }
}

#[test]
fn installed_values_are_scoped_and_private() {
    assert!(editable("LogFormat foo\\\n bar\nKeepAlive Off").contains("KeepAlive Off"));
    let text = editable(
        "Listen 80\nTimeout 60\nKeepAlive On\nLogLevel info\nInclude /etc/x\n<Directory />\nKeepAlive Off\n</Directory>\nLimitRequestBody -1",
    );
    assert_eq!(
        text,
        "Timeout 120\nListen 127.0.0.1:18089\nLogLevel info\nKeepAlive On\n"
    );
}
