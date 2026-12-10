//! A child owned by this process. On Unix the inherited pipe also closes
//! after abrupt host death, so the supervisor can signal its own child.
use crate::command::{check_active, command_output};
use std::{
    ffi::OsString,
    fs::File,
    io,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
};

#[derive(Clone, Copy)]
pub enum StopSignal {
    Quit,
    Term,
}

#[cfg(unix)]
const SUPERVISOR: &str = r#"
signal=$1
shift
"$@" </dev/null &
service=$!
exec 3<&0
( IFS= read -r ignored <&3; kill -s "$signal" "$service" 2>/dev/null ) &
watcher=$!
wait "$service"
code=$?
kill "$watcher" 2>/dev/null
wait "$watcher" 2>/dev/null
exit "$code"
"#;

pub struct OwnedProcess(Child);

impl OwnedProcess {
    pub fn start(
        executable: &Path,
        arguments: &[OsString],
        directory: &Path,
        stderr: File,
        stop: StopSignal,
    ) -> io::Result<Self> {
        check_active()?;
        #[cfg(unix)]
        let mut command = {
            let mut command = Command::new("/bin/sh");
            let signal = match stop {
                StopSignal::Quit => "QUIT",
                StopSignal::Term => "TERM",
            };
            command
                .args(["-c", SUPERVISOR, "flyenv-service", signal])
                .arg(executable);
            command
        };
        #[cfg(not(unix))]
        let mut command = {
            let _ = stop;
            Command::new(executable)
        };
        command
            .args(arguments)
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(stderr)
            .spawn()
            .map(Self)
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.try_wait()
    }

    /// Close our private supervisor pipe. Other platforms supply the module's
    /// graceful shutdown command against its verified private instance.
    pub fn request_stop<E>(
        &mut self,
        platform_stop: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        #[cfg(unix)]
        {
            let _ = platform_stop;
            drop(self.0.stdin.take());
            Ok(())
        }
        #[cfg(not(unix))]
        platform_stop()
    }
}

/// Run a module-selected version probe with separate argv and retain both streams.
pub fn version_output(executable: &Path, arg: &str) -> io::Result<(bool, String)> {
    let output = command_output(
        Command::new(executable).arg(arg),
        std::time::Duration::from_secs(5),
    )?;
    Ok(version_text(output))
}

pub(crate) fn version_text(output: std::process::Output) -> (bool, String) {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    (output.status.success(), text)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn stops_the_owned_process_and_keeps_an_unrelated_child_alive() {
        let mut other = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let mut owned = OwnedProcess::start(
            Path::new("/bin/sleep"),
            &["60".into()],
            Path::new("/"),
            File::open("/dev/null").unwrap(),
            StopSignal::Term,
        )
        .unwrap();
        owned.request_stop::<io::Error>(|| unreachable!()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        while owned.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(10));
        }
        let still_running = other.try_wait().unwrap().is_none();
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(still_running);
    }
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod command_tests;
