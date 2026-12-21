//! Product routes and real authenticated SQL. Uses only installed, explicitly named binaries.
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

pub(super) fn api(app: &AppContext, route: &str, arg: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &arg.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
pub(super) fn sql(bin: &Path, family: &str, port: u16, query: &str, password: &str) -> Output {
    let mut auth = tempfile::NamedTempFile::new().unwrap();
    writeln!(auth, "[client]\nuser=root\npassword={password}").unwrap();
    let mut child = Command::new(bin.with_file_name(family))
        .env_clear()
        .env("HOME", auth.path().parent().unwrap())
        .arg(format!("--defaults-file={}", auth.path().display()))
        .args([
            "--default-character-set=utf8mb4",
            "--protocol=TCP",
            "-h",
            "127.0.0.1",
            "-P",
            &port.to_string(),
            "--connect-timeout=2",
            "-BN",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(query.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
pub(super) fn success(bin: &Path, family: &str, port: u16, query: &str, password: &str) -> String {
    let out = sql(bin, family, port, query, password);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}
pub(super) fn scan(app: &AppContext, family: &str, dirs: &[PathBuf]) -> Vec<Value> {
    api(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":family,"dirs":dirs}]}),
    )[0]["items"]
        .as_array()
        .unwrap()
        .clone()
}
