#![cfg(unix)]
use std::{
    thread,
    time::{Duration, Instant},
};

use flyenv_terminal::{CommandSpec, OpenMode, SessionOptions, TerminalBatch, TerminalManager};

struct OpenSession {
    id: u64,
    manager: TerminalManager,
}

impl OpenSession {
    fn open(key: &str) -> Self {
        let manager = TerminalManager::default();
        let dir = std::env::temp_dir().canonicalize().unwrap();
        let spec = CommandSpec {
            cwd: Some(dir.clone()),
            env: [
                ("SHELL".into(), "/bin/sh".into()),
                ("HOME".into(), dir.to_str().unwrap().into()),
                ("HISTFILE".into(), "/dev/null".into()),
                ("LC_ALL".into(), "en_US.UTF-8".into()),
                ("FLYENV_TEST".into(), "ok".into()),
            ]
            .into(),
            ..Default::default()
        };
        let id = manager
            .open(SessionOptions::new(key), "test-shell", spec)
            .unwrap()
            .id;
        Self { id, manager }
    }
    fn write(&self, text: &str) {
        self.manager.write(self.id, text).unwrap();
    }
    fn read_until(
        &self,
        predicate: impl Fn(&str, &TerminalBatch) -> bool,
    ) -> (String, TerminalBatch) {
        let start = Instant::now();
        let mut next = 0;
        let mut text = String::new();
        loop {
            let batch = self.manager.read(self.id, next).unwrap();
            next = batch.next;
            text.push_str(&batch.data);
            if predicate(&text, &batch) {
                return (text, batch);
            }
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "Timed out: {text:?}; {batch:?}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for OpenSession {
    fn drop(&mut self) {
        self.manager.close(self.id).unwrap();
    }
}

#[test]
fn tty_resize_environment_unicode_ctrl_c_and_exit_status() {
    let dir = std::env::temp_dir().canonicalize().unwrap();
    let session = OpenSession::open("pty-integration");
    let mut options = SessionOptions::new("pty-integration");
    options.mode = OpenMode::ResumeOnly;
    let resumed = session
        .manager
        .open(options.clone(), "test-shell", CommandSpec::default())
        .unwrap();
    assert_eq!(resumed.id, session.id);
    assert!(resumed.resumed);
    assert_eq!(
        session
            .manager
            .open(options, "different-owner", CommandSpec::default())
            .unwrap_err(),
        "terminal.session_action_mismatch"
    );
    session.manager.resize(session.id, 95, 31).unwrap();
    // Signal the job only after it owns the foreground, then wait for the
    // shell to regain it before sending the next line (VINTR can flush input).
    session.write("PS1=$(printf '\\036READY\\037'); stty -echo; test -t 0 && test -t 1 && printf '\\033[32m中-%s\\033[0m' \"$FLYENV_TEST\"; stty size; pwd -P; /bin/sh -c 'printf \"\\036BUSY\\037\"; exec sleep 30'\r");
    let (output, _) = session.read_until(|text, _| text.contains("\u{1e}BUSY\u{1f}"));
    assert!(output.contains("\x1b[32m中-ok\x1b[0m31 95"), "{output:?}");
    assert!(output.contains(dir.to_str().unwrap()));
    session.write("\x03");
    session.read_until(|text, _| {
        text.split_once("\u{1e}BUSY\u{1f}")
            .is_some_and(|(_, rest)| rest.contains("\u{1e}READY\u{1f}"))
    });
    session.write("printf '\\rprogress'; exit 17\r");
    let (output, state) = session.read_until(|_, batch| batch.finished);
    assert!(output.contains("\rprogress"));
    assert_eq!(state.code, Some(17));
}

#[test]
fn ending_a_session_removes_its_stubborn_foreground_job() {
    use nix::{errno::Errno, sys::signal::kill, unistd::Pid};

    let session = OpenSession::open("foreground-close-test");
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

#[test]
fn trusted_command_runs_literal_arguments_and_preserves_the_original_owner() {
    use flyenv_terminal::Program;
    use std::path::PathBuf;
    let manager = TerminalManager::default();
    let options = SessionOptions::new("trusted-exec");
    let literal = "a b $HOME ; echo SHOULD_STAY_LITERAL";
    let opened = manager
        .open(
            options.clone(),
            "example-tool",
            CommandSpec {
                program: Program::EchoExecutable {
                    path: PathBuf::from("/bin/echo"),
                    args: vec![literal.to_owned()],
                },
                ..Default::default()
            },
        )
        .unwrap();
    let session = OpenSession {
        id: opened.id,
        manager,
    };
    let (output, result) = session.read_until(|_, state| state.finished);
    assert_eq!(
        output.lines().collect::<Vec<_>>(),
        [format!("/bin/echo '{literal}'"), literal.to_owned()]
    );
    assert_eq!(result.code, Some(0));
    assert_eq!(
        session
            .manager
            .existing(&options, "other-source")
            .unwrap_err(),
        "terminal.session_action_mismatch"
    );
}

#[test]
fn providers_can_reuse_the_same_key_without_attaching_to_another_shell() {
    let manager = TerminalManager::default();
    let mut first = SessionOptions::new("console");
    first.namespace = Some("first".into());
    let mut second = first.clone();
    second.namespace = Some("second".into());
    let original = manager
        .open(first.clone(), "shell", CommandSpec::default())
        .unwrap();
    second.mode = OpenMode::ResumeOnly;
    assert_eq!(
        manager
            .open(second.clone(), "shell", CommandSpec::default())
            .unwrap_err(),
        "terminal.session_missing"
    );
    second.mode = OpenMode::CreateOrResume;
    let other = manager
        .open(second.clone(), "shell", CommandSpec::default())
        .unwrap();
    assert_ne!(original.id, other.id);
    assert_eq!(
        manager.existing(&first, "shell").unwrap().unwrap().id,
        original.id
    );
    assert_eq!(
        manager.existing(&second, "shell").unwrap().unwrap().id,
        other.id
    );
    manager.close_all().unwrap();
}
