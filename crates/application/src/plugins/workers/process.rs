//! A mailbox belongs to one OS process. Exit and protocol failures retire
//! pending replies, never replaying writes or forwarding arbitrary error text.
use super::{fault, unavailable};
use flyenv_shared::{Error, Result, lock};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const REQUEST_LIMIT: usize = 1024 * 1024;
// A universe can span 64 merged project members and global metadata.
// Reserve one extra scope for the wire envelope and snapshot annotations.
const REPLY_LIMIT: u64 = (65 + 1) * 4 * 1024 * 1024;
const MAX_IN_FLIGHT: usize = 64;
struct Mailbox {
    outgoing: mpsc::SyncSender<Vec<u8>>,
    pending: BTreeMap<u64, mpsc::Sender<Result<Value>>>,
}
struct Control {
    child: Mutex<Child>,
    mailbox: Mutex<Option<Mailbox>>,
    timeout: Duration,
}
pub(super) struct Process {
    control: Arc<Control>,
    next: AtomicU64,
    stopping: OnceLock<Result<()>>,
}
pub(super) struct Frame {
    id: u64,
    bytes: Vec<u8>,
}

fn exited() -> Error {
    fault("plugin_worker_exited")
}
fn timeout() -> Error {
    fault("plugin_exit_timeout")
}

impl Control {
    fn exited(&self) -> Result<bool> {
        let exited = lock(&self.child)?
            .try_wait()
            .map_err(|_| timeout())?
            .is_some();
        if exited {
            self.retire();
        }
        Ok(exited)
    }
    fn wait(&self) -> Result<bool> {
        let end = Instant::now() + self.timeout;
        while !self.exited()? {
            if Instant::now() >= end {
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(true)
    }
    fn retire(&self) {
        // Disconnect the writer as well as every listener, even if a gated
        // registration remains in memory awaiting rollback.
        self.mailbox
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .take();
    }
    fn terminate(&self) -> Result<()> {
        self.retire();
        {
            let mut child = lock(&self.child)?;
            if child.try_wait()?.is_some() {
                return Ok(());
            }
            // try_wait can race an ordinary exit. Only the final OS status
            // determines whether a replacement can safely start.
            if child.kill().is_err() && child.try_wait()?.is_none() {
                return Err(timeout());
            }
        }
        if self.wait()? { Ok(()) } else { Err(timeout()) }
    }
    fn force_retire(&self) {
        if self.terminate().is_err() {
            tracing::warn!("plugin_exit_timeout");
        }
    }
    fn receive(&self, input: impl Read) -> Result<()> {
        let mut input = BufReader::new(input);
        loop {
            // Never reserve the reply ceiling or retain the previous frame's
            // high-water allocation while the worker sits idle.
            let mut line = Vec::new();
            let n = input
                .by_ref()
                .take(REPLY_LIMIT)
                .read_until(b'\n', &mut line)?;
            if n == 0 {
                if !self.wait()? {
                    return Err(timeout());
                }
                return Ok(());
            }
            if line.last() != Some(&b'\n') {
                return Err(exited());
            }
            let mut reply: Value = serde_json::from_slice(&line).map_err(|_| exited())?;
            let Some(id) = reply["id"].as_u64() else {
                continue;
            };
            let result = match (reply.get("result"), reply.get("error")) {
                (Some(_), None) => Ok(reply["result"].take()),
                (None, Some(Value::String(_))) => Err(fault("plugin_request_failed")),
                _ => return Err(exited()),
            };
            let mut guard = lock(&self.mailbox)?;
            let Some(mailbox) = guard.as_mut() else {
                return Ok(());
            };
            if let Some(sender) = mailbox.pending.remove(&id) {
                // A timed-out initialization may already have stopped listening.
                drop(sender.send(result));
            }
        }
    }
}

impl Process {
    pub(super) fn spawn(binary: &Path, timeout: Duration) -> Result<Self> {
        let child = Command::new(binary)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| unavailable())?;
        let (outgoing, frames) = mpsc::sync_channel::<Vec<u8>>(MAX_IN_FLIGHT + 1);
        let process = Self {
            control: Arc::new(Control {
                child: Mutex::new(child),
                mailbox: Mutex::new(Some(Mailbox {
                    outgoing,
                    pending: BTreeMap::new(),
                })),
                timeout,
            }),
            next: AtomicU64::new(1),
            stopping: OnceLock::new(),
        };
        let (mut stdin, stdout) = {
            let mut child = lock(&process.control.child)?;
            (
                child.stdin.take().ok_or_else(unavailable)?,
                child.stdout.take().ok_or_else(unavailable)?,
            )
        };
        let reader = Arc::clone(&process.control);
        thread::Builder::new()
            .name("plugin-replies".into())
            .spawn(move || {
                if reader.receive(stdout).is_err() {
                    reader.force_retire();
                }
            })?;
        let writer = Arc::clone(&process.control);
        thread::Builder::new()
            .name("plugin-requests".into())
            .spawn(move || {
                for frame in frames {
                    if stdin.write_all(&frame).is_err() {
                        writer.force_retire();
                        break;
                    }
                }
            })?;
        Ok(process)
    }
    pub(super) fn exited(&self) -> Result<bool> {
        self.control.exited()
    }
    pub(super) fn accepting(&self) -> Result<bool> {
        Ok(self.stopping.get().is_none() && lock(&self.control.mailbox)?.is_some())
    }
    pub(super) fn frame(&self, method: &str, args: Value) -> Result<Frame> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let mut bytes = serde_json::to_vec(&json!({"id":id,"method":method,"args":args}))
            .map_err(|_| fault("invalid_input"))?;
        bytes.push(b'\n');
        if bytes.len() > REQUEST_LIMIT {
            return Err(fault("invalid_input"));
        }
        Ok(Frame { id, bytes })
    }
    pub(super) fn send(&self, frame: Frame) -> Result<mpsc::Receiver<Result<Value>>> {
        let mut guard = lock(&self.control.mailbox)?;
        let mailbox = guard.as_mut().ok_or_else(exited)?;
        if mailbox.pending.len() >= MAX_IN_FLIGHT {
            return Err(fault("plugin_owner_busy"));
        }
        let (tx, rx) = mpsc::channel();
        mailbox
            .outgoing
            .try_send(frame.bytes)
            .map_err(|_| exited())?;
        mailbox.pending.insert(frame.id, tx);
        Ok(rx)
    }
    pub(super) fn stop(&self) -> Result<()> {
        if self.exited()? {
            return Ok(());
        }
        self.stopping
            .get_or_init(|| {
                // Reserve one queue slot for shutdown even when saturated. A
                // close reply alone never releases the process's directory.
                let frame = self.frame("close", Value::Null)?;
                let sent = lock(&self.control.mailbox)?
                    .as_ref()
                    .is_some_and(|mailbox| mailbox.outgoing.try_send(frame.bytes).is_ok());
                if sent && self.control.wait()? {
                    return Ok(());
                }
                self.control.terminate()
            })
            .clone()
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        if !matches!(self.control.exited(), Ok(true)) {
            self.control.force_retire();
        }
    }
}
