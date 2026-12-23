//! One short-lived macOS system generator per Tools instance. No key files or shell.
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::Mutex,
    thread::{Builder, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    bits: u32,
}

#[derive(Deserialize, Serialize, Copy, Clone, PartialEq)]
pub(super) struct Job {
    id: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pair {
    private_key: String,
    public_key: String,
}

#[derive(Default)]
pub(super) struct Generator(Mutex<State>);

#[derive(Default)]
struct State {
    sequence: u32,
    active: Option<Running>,
}

struct Running {
    child: OwnedProcess,
    output: Option<JoinHandle<std::io::Result<String>>>,
    since: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.request_stop(|| Ok::<_, std::io::Error>(()));
        while let Ok(None) = self.child.try_wait() {
            std::thread::sleep(Duration::from_millis(10));
        }
        if let Some(reader) = self.output.take() {
            let _ = reader.join();
        }
    }
}

fn failed() -> Error {
    Error::new("rsa", "RSA key generation failed")
}

fn openssl() -> Command {
    let mut command = Command::new("/usr/bin/openssl");
    command
        .env_clear()
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}

// OwnedProcess closes its private control pipe even on abrupt host death.
// The normal command-output helper spools to disk, which is unsuitable for PEM.
#[cfg(unix)]
fn spawn_generator(bits: u32) -> Result<(OwnedProcess, std::io::PipeReader)> {
    use std::{fs::File, os::fd::OwnedFd, path::Path};
    let (read, write) = std::io::pipe()?;
    let mut command = openssl();
    command.arg("genrsa").arg(bits.to_string());
    let child = OwnedProcess::start_group(
        command,
        File::from(OwnedFd::from(write)),
        File::create("/dev/null")?,
        Path::new("/dev/null"),
    )?;
    Ok((child, read))
}

#[cfg(not(unix))]
fn spawn_generator(_: u32) -> Result<(OwnedProcess, std::io::PipeReader)> {
    Err(failed())
}

impl Generator {
    pub(super) fn start(&self, input: Input) -> Result<Job> {
        if !cfg!(target_os = "macos")
            || !(512..=16384).contains(&input.bits)
            || !input.bits.is_multiple_of(8)
        {
            return Err(failed());
        }
        let mut state = lock(&self.0)?;
        state.active = None;
        let (child, output) = spawn_generator(input.bits)?;
        let mut running = Running {
            child,
            output: None,
            since: Instant::now(),
        };
        // Drain even when a large PEM exceeds the pipe capacity.
        running.output = Some(Builder::new().spawn(move || {
            let mut pem = String::new();
            output.take(32768).read_to_string(&mut pem)?;
            Ok(pem)
        })?);
        state.sequence = state.sequence.wrapping_add(1);
        state.active = Some(running);
        Ok(Job { id: state.sequence })
    }

    pub(super) fn cancel(&self, job: Job) -> Result<bool> {
        let mut state = lock(&self.0)?;
        Ok(state.sequence == job.id && state.active.take().is_some())
    }

    pub(super) fn stop(&self) -> Result<()> {
        lock(&self.0)?.active = None;
        Ok(())
    }

    pub(super) fn poll(&self, job: Job) -> Result<Option<Pair>> {
        let mut state = lock(&self.0)?;
        if state.sequence != job.id {
            return Err(failed());
        }
        let mut running = state.active.take().ok_or_else(failed)?;
        match running.child.try_wait()? {
            None if running.since.elapsed() < Duration::from_secs(900) => {
                state.active = Some(running);
                Ok(None)
            }
            Some(status) if status.success() => {
                let private = running
                    .output
                    .take()
                    .ok_or_else(failed)?
                    .join()
                    .map_err(|_| failed())??;
                derive_pair(private).map(Some)
            }
            _ => Err(failed()),
        }
    }
}

fn derive_pair(private: String) -> Result<Pair> {
    // Match the PKCS#1 PEM label before forwarding the input to OpenSSL.
    const LABEL: &str = "RSA PRIVATE KEY";
    if !private.starts_with(&format!("-----BEGIN {LABEL}-----")) {
        return Err(failed());
    }
    let mut child = openssl()
        .args(["rsa", "-pubout"])
        .stdin(Stdio::piped())
        .spawn()?;
    let written = child
        .stdin
        .take()
        .ok_or_else(failed)?
        .write_all(private.as_bytes());
    let output = child.wait_with_output()?;
    written?;
    let public = String::from_utf8(output.stdout).map_err(|_| failed())?;
    if !output.status.success() || !public.starts_with("-----BEGIN PUBLIC KEY-----") {
        return Err(failed());
    }
    Ok(Pair {
        private_key: private.replace('\n', "\r\n"),
        public_key: public.replace('\n', "\r\n"),
    })
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn rsa_host_exit() {
        const GROUP_FILE: &str = "FLYENV_RSA_TEST_GROUP";
        if let Some(file) = std::env::var_os(GROUP_FILE) {
            let generator = Generator::default();
            generator.start(Input { bits: 16384 }).unwrap();
            let group = generator
                .0
                .lock()
                .unwrap()
                .active
                .as_ref()
                .unwrap()
                .child
                .group_id()
                .unwrap();
            std::fs::write(file, group.to_string()).unwrap();
            // Skip destructors, just like a development host that is killed.
            std::thread::sleep(Duration::from_millis(200));
            std::process::exit(0);
        }
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("group");
        assert!(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "rsa::tests::rsa_host_exit"])
                .env(GROUP_FILE, &file)
                .status()
                .unwrap()
                .success()
        );
        let group = std::fs::read_to_string(file).unwrap();
        for _ in 0..60 {
            let output = Command::new("/bin/ps")
                .args(["-axo", "pgid="])
                .output()
                .unwrap();
            assert!(output.status.success());
            if !String::from_utf8(output.stdout)
                .unwrap()
                .lines()
                .any(|line| line.trim() == group)
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("orphaned RSA process group");
    }

    #[test]
    fn rsa_validation_and_replacement() {
        let generator = Generator::default();
        for bits in [0, 504, 513, 16392] {
            assert!(generator.start(Input { bits }).is_err());
        }
        let old = generator.start(Input { bits: 16384 }).unwrap();
        let current = generator.start(Input { bits: 512 }).unwrap();
        assert!(!generator.cancel(old).unwrap());
        assert!(generator.poll(old).is_err());
        let pair = loop {
            if let Some(pair) = generator.poll(current).unwrap() {
                break pair;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(
            pair.private_key
                .ends_with("-----END RSA PRIVATE KEY-----\r\n")
        );
        assert!(pair.public_key.ends_with("-----END PUBLIC KEY-----\r\n"));
        assert!(generator.poll(current).is_err());
        assert!(derive_pair("-----BEGIN RSA PRIVATE KEY-----\ninvalid".into()).is_err());
        let job = generator.start(Input { bits: 16384 }).unwrap();
        assert!(generator.cancel(job).unwrap());
        assert!(!generator.cancel(job).unwrap());
        let job = generator.start(Input { bits: 16384 }).unwrap();
        generator.stop().unwrap();
        assert!(generator.poll(job).is_err());
    }
}
