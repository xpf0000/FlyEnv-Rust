#![cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{InstallationProvider, ServiceProvider},
    service::ServiceAction,
};
use flyenv_nginx::NginxModule;
use std::{fs, os::unix::fs::PermissionsExt};

fn exercise(script: &str, reason: &str) {
    let root = tempfile::tempdir().unwrap();
    let custom = root.path().join("custom");
    fs::create_dir(&custom).unwrap();
    let bin = custom.join("nginx");
    fs::write(
        &bin,
        format!(
            r#"#!/bin/sh
if [ "$1" = -v ]; then echo 'nginx version: nginx/1.25.3' >&2; exit 0; fi
case "$*" in *-t*) exit 0;; esac
echo $$ > "$2/logs/nginx.pid"
{script}
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let data = root.path().join("data");
    let module = NginxModule::open(data.clone()).unwrap();
    let bin = bin.canonicalize().unwrap();
    assert!(
        module
            .scan(&[custom])
            .unwrap()
            .iter()
            .any(|row| row.bin == bin)
    );
    let log = data.join("nginx/common/logs/error.log");
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    fs::write(&log, "old diagnostic\n").unwrap();
    let error = module
        .control(ServiceAction::Start, Some(&bin))
        .unwrap_err();
    assert!(error.message.contains(reason), "{error:?}");
    assert!(!error.message.contains("old diagnostic"));
    assert!(module.status().unwrap().error.is_some());
}

#[test]
fn pid_published_before_bind_failure_is_not_ready() {
    exercise(
        "/bin/sleep 1; echo 'bind: Address already in use' >&2; exit 1",
        "Address already in use",
    );
}
#[test]
fn replaced_pid_file_is_not_ready() {
    exercise(
        "trap 'exit 0' QUIT TERM; /bin/sleep 1; echo 1 > \"$2/logs/nginx.pid\"; /bin/sleep 3",
        "PID changed",
    );
}
