use regex::Regex;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    sync::LazyLock,
};

struct Syntax {
    separators: Regex,
    export: Regex,
    assignment: Regex,
    escape: Regex,
}

fn syntax() -> flyenv_shared::Result<&'static Syntax> {
    static SYNTAX: LazyLock<Result<Syntax, regex::Error>> = LazyLock::new(|| {
        // JavaScript \s includes the BOM copied from a text file, and
        // excludes U+0085. JS word boundaries treat only ASCII as word text.
        const SPACE: &str = r"\x09-\x0D\p{Z}\u{FEFF}";
        Ok(Syntax {
            separators: Regex::new(&format!(r"\r?\n|;[{SPACE}]*"))?,
            export: Regex::new(&format!(r"(?-u:\b)export[{SPACE}]+"))?,
            assignment: Regex::new(&format!(
                r#"([A-Za-z_][A-Za-z0-9_]*)[{SPACE}]*=[{SPACE}]*("(?:\\.|[^"])*"|'(?:''|[^'])*'|[^{SPACE}]+)"#,
            ))?,
            escape: Regex::new(r#"\\(["\\$\x60])"#)?,
        })
    });
    SYNTAX
        .as_ref()
        .map_err(|e| flyenv_shared::Error::new("settings", e.to_string()))
}

// shared/installProxyEnv.ts accepts both shell and PowerShell assignments.
// Parse values as text. The package layer admits only proxy environment keys.
pub(super) fn assignments(command: &str) -> flyenv_shared::Result<Vec<(String, String)>> {
    let parser = syntax()?;
    let lines = parser.separators.replace_all(command, " ");
    // The original parser strips shell syntax before PowerShell prefixes.
    let normalized = parser.export.replace_all(&lines, "").replace("$env:", "");
    // JavaScript's record retains a key's first position on reassignment.
    // Resolve duplicates before choosing the first URL for the HTTP client.
    let mut positions = BTreeMap::<&str, usize>::new();
    let mut values = Vec::new();
    for pair in parser.assignment.captures_iter(&normalized) {
        let (_, [key, input]) = pair.extract();
        let value = if input.len() >= 2 && input.starts_with('"') && input.ends_with('"') {
            parser
                .escape
                .replace_all(&input[1..input.len() - 1], "$1")
                .into_owned()
        } else if input.len() >= 2 && input.starts_with('\'') && input.ends_with('\'') {
            input[1..input.len() - 1].replace("''", "'")
        } else {
            input.to_owned()
        };
        match positions.entry(key) {
            Entry::Vacant(slot) => {
                slot.insert(values.len());
                values.push((key.to_owned(), value));
            }
            Entry::Occupied(slot) => values[*slot.get()].1 = value,
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AppContext;
    use flyenv_core::download::{client, package_environment, request_io};
    use flyenv_module_api::package_catalog::PackageSource;
    use serde_json::json;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn reads_assignments_without_shell_expansion() {
        let parsed = assignments(
            r#"export https_proxy="http://x?a=\"\$\x" http_proxy='it''s x=y'
$env:ALL_PROXY='socks5://x'; $env:NO_PROXY='example.test'"#,
        )
        .unwrap();
        assert_eq!(
            parsed,
            [
                ("https_proxy".into(), "http://x?a=\"$\\x".into()),
                ("http_proxy".into(), "it's x=y".into()),
                ("ALL_PROXY".into(), "socks5://x".into()),
                ("NO_PROXY".into(), "example.test".into()),
            ]
        );
    }

    #[test]
    fn pasted_assignments_follow_javascript_whitespace_and_word_boundaries() {
        let input = concat!(
            "https_proxy=\u{feff}\"http://first.invalid:8\"\u{3000}",
            "http_proxy='http://second.invalid/中文export value'\n",
            "all_proxy=socks5://one\u{85}two; NO_PROXY='$export env:local.invalid'",
        );
        assert_eq!(
            assignments(input).unwrap(),
            [
                ("https_proxy".into(), "http://first.invalid:8".into()),
                (
                    "http_proxy".into(),
                    "http://second.invalid/中文value".into()
                ),
                ("all_proxy".into(), "socks5://one\u{85}two".into()),
                ("NO_PROXY".into(), "local.invalid".into()),
            ]
        );
    }

    #[test]
    fn repeated_assignments_keep_the_first_position_and_last_value() {
        let parsed = assignments(
            r#"https_proxy=http://unused.invalid:7 http_proxy=http://loopback.invalid:8 https_proxy="""#,
        )
        .unwrap();
        assert_eq!(
            parsed,
            [
                ("https_proxy".into(), String::new()),
                ("http_proxy".into(), "http://loopback.invalid:8".into()),
            ]
        );
        let replaced = assignments(
            r#"$env:https_proxy=''; $env:http_proxy='http://secondary.invalid:8'; $env:https_proxy='http://primary.invalid:7'"#,
        )
        .unwrap();
        assert_eq!(
            replaced,
            [
                ("https_proxy".into(), "http://primary.invalid:7".into()),
                ("http_proxy".into(), "http://secondary.invalid:8".into()),
            ]
        );
    }

    fn configured(app: &AppContext) -> std::collections::BTreeMap<String, String> {
        app.admission
            .request(false, || Ok(package_environment(PackageSource::Port)))
            .unwrap()
    }

    #[test]
    fn app_proxy_reaches_connect_and_child_only_when_enabled() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let root = first.path().to_path_buf();
        let app = AppContext::open(root.clone()).unwrap();
        let other = AppContext::open(second.path().to_owned()).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(10);
            loop {
                if let Ok((mut conn, _)) = listener.accept() {
                    conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                    let mut lines = BufReader::new(&conn).lines();
                    let first = lines.next().unwrap().unwrap();
                    assert!(first.starts_with("CONNECT packages.invalid:443 "));
                    assert!(
                        !lines
                            .map(|l| l.unwrap())
                            .take_while(|line| !line.is_empty())
                            .any(|line| line.to_lowercase().contains("proxy-authorization"))
                    );
                    conn.write_all(b"HTTP/1.1 502 Test\r\nContent-Length: 0\r\n\r\n")
                        .unwrap();
                    return;
                }
                assert!(Instant::now() < until, "missing local proxy connection");
                thread::sleep(Duration::from_millis(10));
            }
        });
        let proxy = format!("http://demo:fixture@{addr}");
        let command = format!(
            "export https_proxy=\"\" all_proxy='socks5://127.0.0.1:1' https_proxy=\"{proxy}\" PATH=/bad LD_PRELOAD=no"
        );
        let patch = |value: serde_json::Value| {
            app.request("settings.patch", &json!({"proxy":value}).to_string())
                .unwrap();
        };
        patch(json!({"proxy":command,"fastProxy":"original"}));
        assert!(configured(&app).is_empty());
        patch(json!({"on":true}));
        let env = configured(&app);
        assert_eq!(env.len(), 2);
        assert_eq!(env["https_proxy"], proxy);
        assert!(configured(&other).is_empty());
        assert!(package_environment(PackageSource::Port).is_empty());
        #[cfg(unix)]
        {
            let child = std::process::Command::new("/bin/sh")
                .args(["-c", "printf '%s' \"$https_proxy\""])
                .env_clear()
                .envs(env)
                .output()
                .unwrap();
            assert!(child.status.success());
            assert_eq!(child.stdout, proxy.as_bytes());
        }
        app.admission
            .request(false, || {
                let result = request_io(async {
                    client()?
                        .get("https://packages.invalid/archive")
                        .timeout(Duration::from_secs(4))
                        .send()
                        .await
                        .map_err(flyenv_core::download::network)?;
                    Ok(())
                });
                assert!(result.is_err());
                Ok(())
            })
            .unwrap();
        server.join().unwrap();
        patch(json!({"on":false}));
        assert!(configured(&app).is_empty());
        patch(json!({"on":true}));
        drop(app);
        let app = AppContext::open(root).unwrap();
        app.request("settings.get", "{}").unwrap();
        assert_eq!(configured(&app)["https_proxy"], proxy);
        let cleared = app
            .request("settings.patch", r#"{"proxy":{"proxy":""}}"#)
            .unwrap();
        assert!(cleared.contains(r#""fastProxy":"original""#));
        assert!(configured(&app).is_empty());
    }
}
