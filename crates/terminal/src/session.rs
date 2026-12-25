use std::{
    io::Write,
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::Duration,
};

use portable_pty::{Child, MasterPty, PtySize, native_pty_system};

use crate::{
    CommandSpec, SessionOptions, TerminalBatch,
    output::{Output, drain},
};

pub(crate) fn size(cols: u16, rows: u16) -> Result<PtySize, String> {
    if !(1..=1000).contains(&cols) || !(1..=500).contains(&rows) {
        return Err("terminal.invalid_size".into());
    }
    Ok(PtySize {
        cols,
        rows,
        pixel_width: 0,
        pixel_height: 0,
    })
}

pub(crate) fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|poison| poison.into_inner())
}

pub(super) enum Lifetime {
    Interactive,
    #[cfg(target_os = "macos")]
    Managed,
}

pub(super) enum Request {
    Poll,
    #[cfg(target_os = "macos")]
    Cancel,
}

struct Process {
    #[cfg(target_os = "macos")]
    managed: Option<crate::managed::Managed>,
    #[cfg(target_os = "macos")]
    after_success: Option<crate::AfterSuccess>,
    #[cfg(target_os = "macos")]
    finishing: Option<thread::JoinHandle<Result<(), String>>>,
    #[cfg(target_os = "macos")]
    postprocess_error: Option<String>,
    child: Box<dyn Child + Send + Sync>,
    exit: Option<(u32, Option<String>)>,
    error: Option<String>,
    #[cfg(target_os = "macos")]
    cancel_requested: bool,
}

impl Process {
    fn poll(&mut self) -> Result<bool, String> {
        self.update(Request::Poll)
    }

    fn update(&mut self, _request: Request) -> Result<bool, String> {
        #[cfg(target_os = "macos")]
        if self.exit.is_none() && matches!(_request, Request::Cancel) {
            self.cancel_requested = true;
        }
        if self.exit.is_some() {
            #[cfg(target_os = "macos")]
            if let Some(worker) = self.finishing.take() {
                if !worker.is_finished() {
                    self.finishing = Some(worker);
                    return Ok(false);
                }
                self.postprocess_error = worker
                    .join()
                    .unwrap_or_else(|_| Err("Terminal postprocessing panicked".into()))
                    .err();
            }
            return Ok(true);
        }
        #[cfg(target_os = "macos")]
        if let Some(tree) = &mut self.managed
            && !tree
                .settled(self.child.process_id(), _request)
                .map_err(|e| e.to_string())?
        {
            return Ok(false);
        }
        if let Some(status) = self.child.try_wait().map_err(|e| e.to_string())? {
            self.error = None;
            self.exit = Some((status.exit_code(), status.signal().map(str::to_owned)));
            // The first poller can be the watcher, admission check or close.
            // Never run file I/O under the process lock. While the worker is
            // alive the command tree is already reaped, so no more signals
            // are sent, but the session still owns its mutation slot.
            #[cfg(target_os = "macos")]
            if let Some(work) = self.after_success.take()
                && status.success()
                && !self.cancel_requested
                && self.managed.as_ref().is_none_or(|tree| !tree.canceled())
            {
                match thread::Builder::new()
                    .name("terminal-after-success".into())
                    .spawn(work)
                {
                    Ok(worker) => {
                        self.finishing = Some(worker);
                        return Ok(false);
                    }
                    Err(error) => self.postprocess_error = Some(error.to_string()),
                }
            }
        }
        Ok(self.exit.is_some())
    }
}

pub(crate) struct Session {
    pub id: u64,
    pub namespace: Option<String>,
    pub key: String,
    pub owner: String,
    pub pid: Option<u32>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    input: Mutex<Box<dyn Write + Send>>,
    process: Arc<Mutex<Process>>,
    output: Arc<Mutex<Output>>,
}

pub(super) struct Prepared {
    #[cfg(target_os = "macos")]
    pub(super) after_success: Option<crate::AfterSuccess>,
    pair: portable_pty::PtyPair,
    reader: Box<dyn std::io::Read + Send>,
    input: Box<dyn Write + Send>,
    command: portable_pty::CommandBuilder,
}

impl Prepared {
    pub(super) fn new(request: &SessionOptions, spec: CommandSpec) -> Result<Self, String> {
        let command = spec.build()?;
        let dims = size(request.cols, request.rows)?;
        let pair = native_pty_system()
            .openpty(dims)
            .map_err(|e| e.to_string())?;
        let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let input = pair.master.take_writer().map_err(|e| e.to_string())?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            after_success: None,
            pair,
            reader,
            input,
            command,
        })
    }
}

impl Session {
    pub fn start(
        id: u64,
        request: SessionOptions,
        owner: &str,
        prepared: Prepared,
        _lifetime: Lifetime,
    ) -> Result<Self, String> {
        let Prepared {
            #[cfg(target_os = "macos")]
            after_success,
            pair,
            reader,
            input,
            command,
        } = prepared;
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| e.to_string())?;
        drop(pair.slave);

        let pid = child.process_id();
        let process = Arc::new(Mutex::new(Process {
            #[cfg(target_os = "macos")]
            managed: matches!(_lifetime, Lifetime::Managed).then(crate::managed::Managed::default),
            #[cfg(target_os = "macos")]
            after_success,
            #[cfg(target_os = "macos")]
            finishing: None,
            #[cfg(target_os = "macos")]
            postprocess_error: None,
            child,
            exit: None,
            error: None,
            #[cfg(target_os = "macos")]
            cancel_requested: false,
        }));
        let output = Arc::new(Mutex::new(Output::default()));
        let shared_output = Arc::clone(&output);
        thread::spawn(move || drain(reader, shared_output));
        let watched = Arc::clone(&process);
        // Reap even when no view is attached. Closing and reaping share the
        // child lock, so a later close never signals an already-reused PID.
        thread::spawn(move || {
            loop {
                {
                    let mut proc = lock(&watched);
                    match proc.poll() {
                        Ok(true) => break,
                        Ok(false) => {}
                        Err(err) => {
                            proc.error = Some(err);
                            break;
                        }
                    }
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
        Ok(Self {
            id,
            namespace: request.namespace,
            key: request.key,
            owner: owner.to_owned(),
            pid,
            master: Mutex::new(pair.master),
            input: Mutex::new(input),
            process,
            output,
        })
    }

    pub fn running(&self) -> Result<bool, String> {
        lock(&self.process).poll().map(|exited| !exited)
    }

    pub fn read(&self, after: u64) -> Result<TerminalBatch, String> {
        let proc = lock(&self.process);
        if let Some(error) = &proc.error {
            return Err(error.clone());
        }
        let exit = proc.exit.as_ref();
        #[cfg(target_os = "macos")]
        let exit = exit.filter(|_| proc.finishing.is_none());
        let code = exit.map(|s| s.0);
        let signal = exit.and_then(|s| s.1.as_deref());
        let batch = lock(&self.output).read(after, code, signal);
        #[cfg(target_os = "macos")]
        {
            Ok(TerminalBatch {
                canceled: proc.cancel_requested
                    || proc
                        .managed
                        .as_ref()
                        .is_some_and(crate::managed::Managed::canceled),
                postprocess_error: proc.postprocess_error.clone(),
                ..batch
            })
        }
        #[cfg(not(target_os = "macos"))]
        Ok(batch)
    }

    pub fn write(&self, data: &str) -> Result<(), String> {
        if data.len() > 1024 * 1024 {
            return Err("terminal.input_too_large".into());
        }
        #[cfg(target_os = "macos")]
        if data == "\x03" {
            let mut proc = lock(&self.process);
            if proc.exit.is_none() {
                proc.cancel_requested = true;
            }
            if proc.managed.is_some() {
                return proc.update(Request::Cancel).map(|_| ());
            }
        }
        let mut input = lock(&self.input);
        input
            .write_all(data.as_bytes())
            .and_then(|()| input.flush())
            .map_err(|e| e.to_string())
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        lock(&self.master)
            .resize(size(cols, rows)?)
            .map_err(|e| e.to_string())
    }

    pub fn close(&self) -> Result<(), String> {
        let mut proc = lock(&self.process);
        #[cfg(target_os = "macos")]
        if proc.managed.is_some() {
            while !proc.update(Request::Cancel)? {
                drop(proc);
                thread::sleep(Duration::from_millis(50));
                proc = lock(&self.process);
            }
            return Ok(());
        }
        if proc.poll()? {
            return Ok(());
        }
        #[cfg(target_os = "macos")]
        if proc.exit.is_some() {
            while !proc.poll()? {
                drop(proc);
                thread::sleep(Duration::from_millis(50));
                proc = lock(&self.process);
            }
            return Ok(());
        }
        #[cfg(target_os = "macos")]
        if proc.managed.is_none() {
            proc.cancel_requested = true;
        }
        #[cfg(unix)]
        self.close_foreground()?;
        if proc.poll()? {
            return Ok(());
        }
        proc.child.kill().map_err(|e| e.to_string())?;
        let status = proc.child.wait().map_err(|e| e.to_string())?;
        proc.exit = Some((status.exit_code(), status.signal().map(str::to_owned)));
        Ok(())
    }
    #[cfg(unix)]
    fn close_foreground(&self) -> Result<(), String> {
        use nix::{
            errno::Errno,
            sys::signal::{Signal, killpg},
            unistd::Pid,
        };
        let master = lock(&self.master);
        let Some(group) = master.process_group_leader() else {
            return Ok(());
        };
        let signal_group = |sig| match killpg(Pid::from_raw(group), sig) {
            Ok(()) | Err(Errno::ESRCH) => Ok(()),
            Err(e) => Err(e.to_string()),
        };
        // Signal only the foreground group identified by THIS controlling TTY.
        // Give ordinary jobs time to release resources. A job ignoring hangup
        // must not survive End session. Check the current terminal ownership
        // again before escalating, as the shell may already own the TTY again.
        signal_group(Signal::SIGHUP)?;
        for _ in 0..6 {
            thread::sleep(Duration::from_millis(40));
            if master.process_group_leader() != Some(group) {
                return Ok(());
            }
        }
        signal_group(Signal::SIGKILL)
    }
}
