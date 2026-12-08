#[cfg(unix)]
use std::{
    thread,
    time::{Duration, Instant},
};

use flyenv_terminal::dispatch;
#[cfg(unix)]
use serde_json::Value;
use serde_json::json;

#[cfg(unix)]
struct OpenSession(u64);

#[cfg(unix)]
impl OpenSession {
    fn open(request: Value) -> Self {
        Self(
            dispatch("terminal.open", request).unwrap()["id"]
                .as_u64()
                .unwrap(),
        )
    }

    fn write(&self, text: &str) {
        dispatch("terminal.write", json!({"id":self.0, "data":text})).unwrap();
    }

    fn read_until(&self, predicate: impl Fn(&str, &Value) -> bool) -> (String, Value) {
        let mut next = 0;
        let mut text = String::new();
        let start = Instant::now();
        loop {
            let batch = dispatch("terminal.read", json!({"id":self.0,"after":next})).unwrap();
            next = batch["next"].as_u64().unwrap();
            text.push_str(batch["data"].as_str().unwrap());
            if predicate(&text, &batch) {
                return (text, batch);
            }
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "Timed out: {text:?}; {batch}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

#[cfg(unix)]
impl Drop for OpenSession {
    fn drop(&mut self) {
        dispatch("terminal.close", json!({"id":self.0})).unwrap();
    }
}

#[test]
fn mutation_requires_explicit_confirmation() {
    for action in ["install", "uninstall"] {
        let result = dispatch("terminal.open", json!({"key":action,"action":action}));
        assert_eq!(result.unwrap_err(), "terminal.confirmation_required");
        let resume = dispatch(
            "terminal.open",
            json!({"key":action,"action":action,"resumeOnly":true,"confirmed":true}),
        );
        assert_eq!(resume.unwrap_err(), "terminal.session_missing");
    }
}

#[cfg(unix)]
#[test]
fn tty_resize_environment_unicode_ctrl_c_and_exit_status() {
    let dir = std::env::temp_dir().canonicalize().unwrap();
    let req = json!({
        "key":"pty-integration","action":"shell","cwd":dir,
        "env":{"SHELL":"/bin/sh","HOME":dir,"HISTFILE":"/dev/null","FLYENV_TEST":"ok","LC_ALL":"en_US.UTF-8"}
    });
    let session = OpenSession::open(req.clone());
    let resumed = dispatch("terminal.open", req).unwrap();
    assert_eq!(resumed["id"], session.0);
    assert_eq!(resumed["resumed"], true);
    dispatch(
        "terminal.resize",
        json!({"id":session.0,"cols":95,"rows":31}),
    )
    .unwrap();
    session.write("stty -echo; test -t 0 && test -t 1 && printf '\\033[32m中-%s\\033[0m' \"$FLYENV_TEST\"; stty size; pwd -P; printf '\\036BUSY\\037'; sleep 30\r");
    let (output, _) = session.read_until(|text, _| text.contains("\u{1e}BUSY\u{1f}"));
    assert!(output.contains("\x1b[32m中-ok\x1b[0m31 95"), "{output:?}");
    assert!(output.contains(dir.to_str().unwrap()));
    session.write("\x03");
    session.write("printf '\\rprogress'; exit 17\r");
    let (output, state) = session.read_until(|_, batch| batch["finished"] == true);
    assert!(output.contains("\rprogress"));
    assert_eq!(state["code"], 17);
}

#[cfg(unix)]
#[test]
#[ignore = "requires the user's Homebrew installation; reads its version only"]
fn installed_homebrew_reports_version_through_pty() {
    let session = OpenSession::open(json!({"key":"brew-version-test", "action":"version"}));
    let (text, state) = session.read_until(|_, batch| batch["finished"] == true);
    assert!(text.contains("Homebrew "), "{text:?}");
    assert_eq!(state["code"], 0);
    println!("{}", text.trim());
}

#[cfg(unix)]
#[test]
fn real_pty_drives_the_shipped_nsh_emulator_with_scrollback_sgr_and_cursor_moves() {
    use nsh_base::{TerminalColor, TerminalEmulator, TerminalSize, VtEmulator};

    let session = OpenSession::open(json!({
        "key":"screen-test", "action":"shell", "cols":24, "rows":3,
        "env":{"SHELL":"/bin/sh","HOME":"/tmp","HISTFILE":"/dev/null","LC_ALL":"en_US.UTF-8"}
    }));
    session.write("printf '\\033cfirst\\nsecond\\nthird\\nfourth\\nOLD\\r\\033[2K\\033[31m中文\\033[0m\\033[1D!'; exit 0\r");
    let (output, batch) = session.read_until(|_, state| state["finished"] == true);
    assert_eq!(batch["code"], 0);
    let mut emulator = VtEmulator::new(TerminalSize::new(24, 3), 10);
    emulator.feed(output.as_bytes());
    let lines: Vec<_> = (0..emulator.line_count())
        .map(|n| emulator.line(n))
        .collect();
    assert!(lines.len() > 3, "scrollback was empty: {lines:?}");
    assert!(lines.iter().any(|line| line.text().contains("fourth")));
    assert!(lines.iter().any(|line| {
        line.runs
            .iter()
            .any(|r| r.style.fg == Some(TerminalColor::Indexed(1)) && r.text.contains('中'))
    }));
    assert!(lines.iter().any(|line| line.text().contains('!')));
    assert!(!lines.iter().any(|line| line.text().contains("OLD")));
}

#[cfg(unix)]
#[test]
fn ending_a_session_removes_its_stubborn_foreground_job() {
    use nix::{errno::Errno, sys::signal::kill, unistd::Pid};

    let session = OpenSession::open(json!({
        "key":"foreground-close-test","action":"shell",
        "env":{"SHELL":"/bin/sh","HOME":"/tmp","HISTFILE":"/dev/null","LC_ALL":"en_US.UTF-8"}
    }));
    session.write(r#"/bin/sh -c 'trap "" HUP; printf "\036%s\037" "$$"; exec sleep 45'"#);
    session.write("\r");
    let (text, _) = session.read_until(|text, _| text.contains('\u{1f}'));
    let (_, record) = text.split_once('\u{1e}').unwrap();
    let (pid, _) = record.split_once('\u{1f}').unwrap();
    let job = Pid::from_raw(pid.parse().unwrap());
    drop(session);
    let deadline = Instant::now() + Duration::from_secs(3);
    while !matches!(kill(job, None), Err(Errno::ESRCH)) {
        assert!(
            Instant::now() < deadline,
            "foreground job survived End session"
        );
        thread::sleep(Duration::from_millis(20));
    }
}
