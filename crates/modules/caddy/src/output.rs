//! One Caddy process emits its regular and bootstrap diagnostics into a private
//! local stream. Synchronous reads/clear drain pending bytes under the writer lock.
use super::{
    archive::{Maintenance, Policy, archive},
    *,
};
use flyenv_core::files;
use flyenv_module_api::files::LogChunk;
use flyenv_shared::Error;
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::{
            fs::{MetadataExt, OpenOptionsExt},
            net::UnixStream,
        },
    },
    thread::{self, JoinHandle},
};

fn verify_handle(file: &File, path: &Path, root: &Path) -> Result<()> {
    let named = files::checked_private_file(path, root)?.metadata()?;
    let handle = file.metadata()?;
    if handle.nlink() != 1 || (handle.dev(), handle.ino()) != (named.dev(), named.ino()) {
        return Err(Error::new(
            "conflict",
            "Caddy journal changed before writing",
        ));
    }
    Ok(())
}
fn open_journal(root: &Path) -> Result<File> {
    open_append(root, "caddy.log")
}
pub(super) fn open_append(root: &Path, name: &str) -> Result<File> {
    if root.canonicalize()? != root {
        return Err(Error::new(
            "ownership",
            "The Caddy journal directory changed",
        ));
    }
    let path = root.join(name);
    let file = File::options()
        .append(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)?;
    verify_handle(&file, &path, root)?;
    Ok(file)
}
struct Sink {
    root: PathBuf,
    socket: UnixStream,
    policy: Policy,
    maintenance: Maintenance,
    pending: Vec<u8>,
}
impl Sink {
    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        let mut file = open_journal(&self.root)?;
        let len = file.metadata()?.len();
        if self.policy.limit > 0
            && len > 0
            && len.saturating_add(bytes.len() as u64) > self.policy.limit
        {
            drop(file);
            archive(&self.root, &self.root.join("caddy.log"))?;
            file = open_journal(&self.root)?;
            self.maintenance.notify();
        }
        if let Err(error) = verify_handle(&file, &self.root.join("caddy.log"), &self.root) {
            if !matches!(error.code, "conflict" | "missing") {
                return Err(error);
            }
            file = open_journal(&self.root)?;
        }
        file.write_all(bytes)?;
        Ok(())
    }
    fn drain(&mut self) -> Result<bool> {
        // Bound each turn to the bytes already queued. Continuous access logs
        // must not starve a concurrent clear or service shutdown.
        let mut available: libc::c_int = 0;
        // SAFETY: the socket is borrowed for the call and FIONREAD writes one c_int.
        if unsafe { libc::ioctl(self.socket.as_raw_fd(), libc::FIONREAD, &mut available) } < 0 {
            return Err(io::Error::last_os_error().into());
        }
        let mut remaining = available.max(1) as usize;
        let mut buf = [0; 32 * 1024];
        while remaining > 0 {
            let size = buf.len().min(remaining);
            match self.socket.read(&mut buf[..size]) {
                Ok(0) => {
                    self.flush_pending()?;
                    return Ok(false);
                }
                Ok(n) => {
                    remaining -= n;
                    self.pending.extend_from_slice(&buf[..n]);
                    let split = self
                        .pending
                        .iter()
                        .rposition(|c| *c == b'\n')
                        .map(|i| i + 1)
                        .unwrap_or_else(|| {
                            if self.pending.len() >= 1024 * 1024 {
                                self.pending.len()
                            } else {
                                0
                            }
                        });
                    if split > 0 {
                        let tail = self.pending.split_off(split);
                        let bytes = std::mem::replace(&mut self.pending, tail);
                        self.write(&bytes)?;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Ok(true)
    }
    fn flush_pending(&mut self) -> Result<()> {
        let tail = std::mem::take(&mut self.pending);
        self.write(&tail)
    }
}
pub(super) struct Output {
    sink: Arc<Mutex<Sink>>,
    error: Arc<Mutex<Option<Error>>>,
    wake: UnixStream,
    worker: Option<JoinHandle<()>>,
    _claim: File,
}
impl Output {
    pub fn open(root: &Path, policy: Policy) -> Result<(Self, File)> {
        open_journal(root)?;
        let claim_path = root.join("caddy-journal-owner");
        let claim = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&claim_path)?;
        verify_handle(&claim, &claim_path, root)?;
        claim
            .try_lock()
            .map_err(|e| Error::new("inUse", format!("Cannot claim Caddy journal: {e}")))?;
        let error = Arc::new(Mutex::new(None));
        let (socket, child) = UnixStream::pair()?;
        socket.set_nonblocking(true)?;
        let fd = socket.as_raw_fd();
        let maintenance = Maintenance::new(root.into(), policy, Arc::clone(&error))?;
        let sink = Arc::new(Mutex::new(Sink {
            root: root.into(),
            socket,
            policy,
            maintenance,
            pending: Vec::new(),
        }));
        let (wake, shutdown) = UnixStream::pair()?;
        let (state, failure) = (sink.clone(), error.clone());
        let worker = thread::Builder::new()
            .name("caddy-log-output".into())
            .spawn(move || {
                let pump = || -> Result<()> {
                    loop {
                        let mut descriptors = [
                            libc::pollfd {
                                fd,
                                events: libc::POLLIN,
                                revents: 0,
                            },
                            libc::pollfd {
                                fd: shutdown.as_raw_fd(),
                                events: libc::POLLIN,
                                revents: 0,
                            },
                        ];
                        // SAFETY: both pollfd entries live in this mutable array through poll.
                        let ready = unsafe { libc::poll(descriptors.as_mut_ptr(), 2, -1) };
                        if ready < 0 {
                            let err = io::Error::last_os_error();
                            if err.kind() == io::ErrorKind::Interrupted {
                                continue;
                            }
                            return Err(err.into());
                        }
                        if descriptors[1].revents != 0 {
                            break;
                        }
                        if descriptors[0].revents != 0 && !lock(&state)?.drain()? {
                            break;
                        }
                    }
                    Ok(())
                };
                if let Err(err) = pump() {
                    if let Ok(mut failure) = failure.lock() {
                        *failure = Some(err);
                    }
                    if let Ok(sink) = state.lock() {
                        let _ = sink.socket.shutdown(std::net::Shutdown::Read);
                    }
                }
            })?;
        Ok((
            Self {
                sink,
                error,
                wake,
                worker: Some(worker),
                _claim: claim,
            },
            File::from(OwnedFd::from(child)),
        ))
    }
    pub fn failure(&self) -> Result<Option<Error>> {
        Ok(lock(&self.error)?.clone())
    }
    pub fn flush(&self) -> Result<()> {
        lock(&self.sink)?.drain()?;
        Ok(())
    }
    pub fn clear(&self, kind: &str, id: Option<&str>) -> Result<LogChunk> {
        let mut sink = lock(&self.sink)?;
        sink.drain()?;
        sink.flush_pending()?;
        files::clear_module_log(&sink.root.join("caddy.log"), &sink.root, kind, id)
    }
    pub fn finish(&mut self) -> Result<()> {
        let _ = self.wake.shutdown(std::net::Shutdown::Write);
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| Error::new("log", "Caddy journal worker stopped unexpectedly"))?;
        }
        let mut sink = lock(&self.sink)?;
        sink.drain()?;
        sink.flush_pending()
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        if self.worker.is_some() {
            let _ = self.finish();
        }
    }
}
