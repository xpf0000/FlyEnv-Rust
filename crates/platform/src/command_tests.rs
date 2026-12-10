#[cfg(unix)]
#[test]
fn hanging_probe_terminates_its_group_without_signalling_an_unrelated_process() {
    use std::{
        fs,
        io::ErrorKind,
        process::Command,
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir().unwrap();
    let mut unrelated = Command::new("/bin/sleep").arg("15").spawn().unwrap();
    let mut probe = Command::new("/bin/sh");
    probe
        .current_dir(dir.path())
        .args(["-c", "sleep 15 & echo $! > descendant; wait"]);
    let result = super::command_output(&mut probe, Duration::from_millis(400));
    let pid = fs::read_to_string(dir.path().join("descendant")).unwrap();
    let limit = Instant::now() + Duration::from_secs(2);
    let gone = loop {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", pid.trim()])
            .output()
            .unwrap();
        if output.stdout.is_empty() {
            break true;
        }
        if Instant::now() >= limit {
            break false;
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    let other_alive = unrelated.try_wait().unwrap().is_none();
    unrelated.kill().unwrap();
    unrelated.wait().unwrap();
    assert_eq!(result.unwrap_err().kind(), ErrorKind::TimedOut);
    assert!(gone && other_alive);
}

#[cfg(unix)]
#[test]
fn abrupt_probe_host_exit_releases_the_private_group() {
    use std::{
        fs,
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };
    const MARKER: &str = "FLYENV_A7_PROBE_HELPER_DIR";
    if let Some(dir) = std::env::var_os(MARKER) {
        let mut command = Command::new("/bin/sh");
        command
            .current_dir(dir)
            .args(["-c", "sleep 20 & echo $! > child; wait"]);
        super::command_output(&mut command, Duration::from_secs(15)).unwrap();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut host = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "process::command_tests::abrupt_probe_host_exit_releases_the_private_group",
        ])
        .env(MARKER, dir.path())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(4);
    let pid = loop {
        if let Ok(raw) = fs::read_to_string(dir.path().join("child"))
            && let Ok(pid) = raw.trim().parse::<u32>()
        {
            break pid;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(15));
    };
    host.kill().unwrap();
    host.wait().unwrap();
    let until = Instant::now() + Duration::from_secs(3);
    while !Command::new("ps")
        .args(["-o", "pid=", "-p", &pid.to_string()])
        .output()
        .unwrap()
        .stdout
        .is_empty()
    {
        assert!(
            Instant::now() < until,
            "descendant survived abrupt host exit"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(unix)]
#[test]
fn completed_probes_preserve_output_and_exit_status() {
    use std::{process::Command, time::Duration};
    for code in [0, 7] {
        let mut command = Command::new("/bin/sh");
        command.args([
            "-c",
            "printf version; printf detail >&2; exit \"$1\"",
            "example",
            &code.to_string(),
        ]);
        let result = super::command_output(&mut command, Duration::from_secs(3)).unwrap();
        assert_eq!(result.status.code(), Some(code), "{result:?}");
        assert_eq!(result.stdout, b"version");
        assert_eq!(result.stderr, b"detail");
    }
}
