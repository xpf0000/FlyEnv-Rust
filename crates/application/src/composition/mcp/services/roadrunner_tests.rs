// The desktop uses projectServices. Independent RoadRunner lifecycle calls
// enter through the approved MCP adapter and use separate process identities.
use super::*;
use crate::AppContext;
use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    os::unix::fs::PermissionsExt,
    time::Duration,
};

fn pid_missing(pid: u32) -> Result<bool> {
    assert!(pid > 1);
    let result = std::process::Command::new("/bin/ps")
        .args(["-p", &pid.to_string(), "-o", "pid="])
        .output()?;
    Ok(result.status.code() == Some(1) && result.stdout.is_empty())
}

fn fixture(root: &Path, bins: &[PathBuf]) -> Result<(AppContext, Services)> {
    let owner = root.join("roadrunner");
    fs::create_dir_all(&owner)?;
    fs::write(owner.join("initialized"), "")?;
    let dirs: Vec<_> = bins
        .iter()
        .map(|bin| {
            bin.parent()
                .ok_or_else(|| Error::new("path", bin.display()))
        })
        .collect::<Result<_>>()?;
    fs::write(
        owner.join("preferences.json"),
        json!({"dirs":dirs, "selected": "", "notes":{}}).to_string(),
    )?;
    let app = AppContext::open(root.to_owned())?;
    let allowed = bins.to_vec();
    let services = Services::new(
        root.to_owned(),
        Arc::new(move |bin, start| {
            assert!(allowed.iter().any(|permitted| permitted == bin));
            start()
        }),
    );
    assert!(app.modules.get("roadrunner")?.service().is_none());
    assert!(app.modules.get("swoole-cli")?.service().is_none());
    Ok((app, services))
}

#[test]
fn version_scoped_start_stop_logs_and_exit() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let owner = root.join("roadrunner");
    let bins: [PathBuf; 3] = std::array::from_fn(|i| root.join(format!("rr tools/{i}/rr")));
    for (index, bin) in bins.iter().enumerate() {
        fs::create_dir_all(bin.parent().unwrap())?;
        fs::write(
            bin,
            format!(
                r#"#!/bin/sh
if [ "$1" != serve ];then echo 'rr version 2025.9.{index}';exit 0;fi
[ "$PWD" = "$(dirname "$0")" ] && [ "$2" = -c ] && [ -f "$3" ] && [ "$4" = -w ] && [ -f "$5/index.html" ] || exit 51
echo "serve $3 $5" >> calls
if [ {index} = 2 ]; then
    /usr/bin/perl -e 'print "測" x 3000' >&2
    echo failed-this-launch >&2
    exit 57
fi
echo started-{index}
exec /bin/sleep 90
"#
            ),
        )?;
        fs::set_permissions(bin, fs::Permissions::from_mode(0o700))?;
    }
    let (app, s) = fixture(&root, &bins)?;
    let args = |v: usize| json!({"flag":"roadrunner","version":format!("2025.9.{v}")});
    let flags = json!({"flag":"roadrunner"});
    let pid = || {
        fs::read_to_string(owner.join("roadrunner.pid"))
            .unwrap()
            .trim()
            .parse::<u32>()
            .unwrap()
    };
    let marker = root.join("pid/roadrunner.pid");
    let launch = |name: &str, i| s.invoke(&app.modules, name, &args(i), true);
    assert_eq!(launch("start_service", 0)?, "roadrunner started");
    let first = pid();
    assert_eq!(fs::read_to_string(&marker)?.trim(), first.to_string());
    assert!(owner.join(".rr.yaml.default").is_file());
    fs::write(owner.join(".rr.yaml"), "# saved config")?;
    assert_eq!(launch("start_service", 0)?, "roadrunner started");
    assert_ne!(pid(), first);
    assert!(pid_missing(first)?);
    assert_eq!(
        fs::read_to_string(owner.join(".rr.yaml"))?,
        "# saved config"
    );
    let second = pid();
    launch("start_service", 1)?;
    let another = pid();
    assert_ne!(second, another);
    assert_eq!(
        app.modules
            .owned_services()?
            .iter()
            .filter(|o| o.module == "roadrunner" && o.status.state == Phase::Running)
            .count(),
        2
    );
    launch("stop_service", 0)?;
    assert!(pid_missing(second)?);
    assert_eq!(pid(), another);
    assert_eq!(fs::read_to_string(&marker)?.trim(), another.to_string());
    assert!(
        s.invoke(&app.modules, "service_status", &flags, true)?["running"]
            .as_bool()
            .unwrap()
    );
    let stderr = owner.join("roadrunner-2025.9.2-start-error.log");
    fs::write(&stderr, "old-message\n")?;
    let err = launch("start_service", 2).unwrap_err().message;
    assert!(
        err.contains("57") && err.contains("failed-this-launch") && !err.contains("old-message"),
        "{err}"
    );
    assert!(fs::read_to_string(&stderr)?.starts_with("old-message\n"));
    assert_eq!(pid(), another);
    launch("restart_service", 1)?;
    assert!(pid_missing(another)?);
    s.invoke(&app.modules, "stop_service", &flags, true)?;
    assert!(!marker.exists() && !owner.join("roadrunner.pid").exists());
    assert_eq!(
        fs::read_to_string(owner.join("roadrunner-2025.9.0-start-out.log"))?
            .matches("started-0")
            .count(),
        2
    );
    let external = root.join("user-file");
    fs::write(&external, "foreign")?;
    std::os::unix::fs::symlink(&external, &marker)?;
    launch("start_service", 0)?;
    let last = pid();
    app.shutdown()?;
    assert!(pid_missing(last)?);
    assert_eq!(fs::read_to_string(external)?, "foreign");
    assert!(marker.is_symlink());
    Ok(())
}

#[test]
fn interrupt_timeout_keeps_the_same_process_until_explicit_retry() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let bin = root.join("server/rr");
    let owner = root.join("roadrunner");
    let signals = root.join("server/signals");
    fs::create_dir_all(bin.parent().unwrap())?;
    fs::write(
        &bin,
        r#"#!/usr/bin/perl
use strict;
if ($ARGV[0] ne "serve") { print "rr version 2025.1.2\n"; exit 0 }
my $count = 0;
$SIG{TERM} = sub { open my $f, ">>", "signals" or die; print $f "TERM\n"; exit 12 };
$SIG{INT} = sub {
    open my $f, ">>", "signals" or die;
    print $f "INT\n";
    close $f;
    if (++$count == 2) { sleep 3; exit 0 }
};
while (1) { sleep 1 }
"#,
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    let (app, services) = fixture(&root, std::slice::from_ref(&bin))?;
    let args = json!({"flag":"roadrunner","version":"2025.1.2"});
    let call = |action: &str| services.invoke(&app.modules, action, &args, true);
    call("start_service")?;
    let marker = owner.join("roadrunner.pid");
    let pid = fs::read_to_string(&marker)?.trim().parse::<u32>().unwrap();
    let before = std::time::Instant::now();
    let failure = call("stop_service").expect_err("the first interrupt is deliberately ignored");
    assert_eq!(failure.code, "stopping");
    assert!(before.elapsed() >= Duration::from_secs(10));
    assert_eq!(fs::read_to_string(&signals)?, "INT\n");
    assert!(!pid_missing(pid)?);
    assert_eq!(fs::read_to_string(&marker)?.trim(), pid.to_string());
    assert!(
        app.modules
            .owned_services()?
            .iter()
            .any(|item| item.module == "roadrunner" && item.status.pid == Some(pid))
    );
    call("stop_service")?;
    assert_eq!(fs::read_to_string(&signals)?, "INT\nINT\n");
    assert!(pid_missing(pid)?);
    assert!(!marker.exists());
    app.shutdown()
}

#[test]
#[ignore = "requires FLYENV_RR_BIN and a free private loopback port"]
fn real_loopback_does_not_publish_private_data() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let bin = root.join("runtime/rr");
    fs::create_dir_all(bin.parent().unwrap())?;
    fs::copy(std::env::var_os("FLYENV_RR_BIN").unwrap(), &bin)?;
    let (app, s) = fixture(&root, &[bin])?;
    let owner = root.join("roadrunner");
    let args = json!({"flag":"roadrunner"});
    let port = std::net::TcpListener::bind(("127.0.0.1", 0))?
        .local_addr()?
        .port();
    fs::write(owner.join("projects.json"), "[{\"id\":\"private-marker\"}]")?;
    let template = include_str!("../../../../../modules/interpreters/src/roadrunner.yaml");
    fs::write(
        owner.join(".rr.yaml"),
        template.replace(":8080", &format!(":{port}")),
    )?;
    s.invoke(&app.modules, "start_service", &args, true)?;
    let fetch = |path: &str| -> Result<String> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        write!(
            stream,
            "GET /{path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )?;
        let mut body = String::new();
        stream.read_to_string(&mut body)?;
        Ok(body)
    };
    let home = fetch("index.html")?;
    assert!(
        home.contains("200 OK") && home.contains("RoadRunner is running"),
        "{home}"
    );
    for path in ["projects.json", ".rr.yaml", "roadrunner.pid"] {
        let result = fetch(path)?;
        assert!(
            !result.contains("200 OK") && !result.contains("private-marker"),
            "{result}"
        );
    }
    s.invoke(&app.modules, "stop_service", &args, true)?;
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    app.shutdown()
}

#[test]
fn early_failures_distinguish_a_signal_from_an_explicit_high_exit_status() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let bins: [PathBuf; 2] = std::array::from_fn(|i| root.join(format!("tools/{i}/rr")));
    for (i, bin) in bins.iter().enumerate() {
        fs::create_dir_all(bin.parent().unwrap())?;
        let stop = if i == 0 { "exit 143" } else { "kill -TERM $$" };
        fs::write(
            bin,
            format!(
                r#"#!/bin/sh
if [ "$1" != serve ];then echo 'rr version 2025.9.{i}';exit 0;fi
echo "this-failure-{i}" >&2
{stop}
"#
            ),
        )?;
        fs::set_permissions(bin, fs::Permissions::from_mode(0o700))?;
    }
    let (app, s) = fixture(&root, &bins)?;
    let mut messages = Vec::new();
    for i in 0..2 {
        let args = json!({"flag":"roadrunner","version":format!("2025.9.{i}")});
        let error = s
            .invoke(&app.modules, "start_service", &args, true)
            .unwrap_err();
        assert!(
            error.message.contains(&format!("this-failure-{i}")),
            "{error:?}"
        );
        messages.push(error.message);
        assert!(!root.join("roadrunner/roadrunner.pid").exists());
        assert!(!root.join("pid/roadrunner.pid").exists());
    }
    assert!(
        messages[0].contains("exit code: 143, signal: none")
            && messages[1].contains("exit code: null, signal: SIGTERM"),
        "{messages:?}"
    );
    app.shutdown()
}
