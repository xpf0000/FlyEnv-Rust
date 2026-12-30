//! Linux Nginx expands includes with -T. Preserve ListenPorts.ts's directive
//! boundaries, quoted text and default port without evaluating configuration.
use std::{ffi::OsString, path::Path, process::Command, time::Duration};

pub(super) fn expanded(bin: &Path, arguments: &[OsString]) -> Vec<u16> {
    let mut command = Command::new(bin);
    command
        .arg("-T")
        .args(arguments.iter().take_while(|a| *a != "-g"));
    flyenv_platform::command::command_output(&mut command, Duration::from_secs(5))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| ports(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

pub(super) fn test_needs_binding(output: &str) -> bool {
    let mut valid = false;
    let mut denied = false;
    for line in output.lines() {
        if line.contains("configuration file ") && line.ends_with(" syntax is ok") {
            valid = true;
            continue;
        }
        if let Some((_, after)) = line.split_once("[emerg] bind() to ") {
            let Some((address, reason)) = after.split_once(" failed ") else {
                return false;
            };
            if !matches!(
                reason,
                "(13: Permission denied)" | "(1: Operation not permitted)"
            ) {
                return false;
            }
            let Ok(socket) = address.parse::<std::net::SocketAddr>() else {
                return false;
            };
            if !valid || !flyenv_platform::helper::low_port::required([socket.port()]) {
                return false;
            }
            denied = true;
        } else if ["[emerg]", "[alert]", "[crit]", "[error]"]
            .iter()
            .any(|level| line.contains(level))
        {
            return false;
        }
    }
    denied
}

fn ports(mut source: &str) -> Vec<u16> {
    let (mut start, mut listener) = (true, false);
    let mut result = Vec::new();
    while let Some(first) = source.chars().next() {
        let original = source;
        source = &source[first.len_utf8()..];
        match first {
            '#' => {
                source = source.find('\n').map_or("", |i| &source[i..]);
            }
            '\n' if listener => continue,
            '{' | '}' | ';' | '\n' => {
                start = true;
                listener = false;
            }
            c if c.is_whitespace() => continue,
            _ => {
                let quoted = matches!(first, '"' | '\'');
                let length = if quoted {
                    let mut escaped = false;
                    source
                        .find(|ch| {
                            if escaped {
                                escaped = false;
                                return false;
                            }
                            escaped = ch == '\\';
                            ch == first
                        })
                        .map_or(original.len(), |end| end + 2)
                } else {
                    original
                        .find(|c: char| c.is_whitespace() || "{};#\"'".contains(c))
                        .unwrap_or(original.len())
                };
                let (token, tail) = original.split_at(length);
                source = tail;
                if listener {
                    if let Some(p) = flyenv_platform::helper::low_port::port_from_address(token, 80)
                    {
                        result.push(p)
                    }
                    listener = false;
                } else {
                    listener = start && !quoted && token.eq_ignore_ascii_case("listen");
                }
                start = false;
            }
        }
    }
    result
}

#[test]
fn only_expanded_listen_directives_count() {
    let config = r#"# listen 25
http { server { listen 127.0.0.1:8080; listen "443" ssl;
    listen [::1]:81-83; listen 127.0.0.1; } }
set $text "in quotes; listen 1;"; log_format x 'listen 9';
listen unix:/tmp/server; listen fd/3; listen 0; listen 65536;
LISTEN # inline
  '82'; "listen" 23; listen 65535;"#;
    assert_eq!(ports(config), [8080, 443, 81, 80, 82, 65535]);
}

#[test]
fn syntax_validation_never_skips_a_config_or_filesystem_failure() {
    let syntax = "nginx: the configuration file /nginx.conf syntax is ok";
    let message = "nginx: [emerg] bind() to 127.0.0.1:81 failed (13: Permission denied)";
    assert_eq!(
        test_needs_binding(&format!("{syntax}\n{message}")),
        flyenv_platform::helper::low_port::required([81])
    );
    for err in [
        message.to_string(),
        format!("{syntax}\nnginx: [emerg] open() failed (13: Permission denied)"),
        format!("{syntax}\n{message}\nnginx: [emerg] invalid directive"),
        format!(
            "{syntax}\n{}",
            message.replace("13: Permission denied", "98: Address already in use")
        ),
    ] {
        assert!(!test_needs_binding(&err), "{err}");
    }
}
