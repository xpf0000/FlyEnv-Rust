//! FTPSrv/index.ts, f84aed13. One listener belongs to the module across page
//! changes. Stop joins the listener and every connection before reporting success.
//! No system process is signalled. A timeout retains the worker for a later retry.
use super::Accounts;
use flyenv_shared::{Error, Result};
use home::{Home, Login, Storage};
use libunftp::{ServerBuilder, options::ActivePassiveMode};
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, mpsc},
    thread::{self, JoinHandle},
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    runtime::Builder,
    sync::{mpsc as channel, oneshot},
};

mod home;
#[cfg(test)]
mod tests;

const DRAIN: Duration = Duration::from_secs(10);
// Each session owns a runtime. Bound concurrent workers even before login.
const MAX_SESSIONS: usize = 128;
pub(super) struct Server {
    #[cfg(test)]
    address: SocketAddr,
    stopping: bool,
    commands: channel::UnboundedSender<Command>,
    worker: Option<JoinHandle<Result<()>>>,
    done: mpsc::Receiver<()>,
}
enum Command {
    Stop,
    Disconnect(String, mpsc::SyncSender<Result<()>>),
}

fn stopping() -> Error {
    Error::new("ftpStopping", "FTP connection cleanup is still pending")
}
fn worker_error() -> Error {
    Error::new("ftpWorker", "FTP worker terminated unexpectedly")
}
impl Server {
    pub(super) fn start(address: SocketAddr, accounts: Accounts) -> Result<Self> {
        let (commands, receiver) = channel::unbounded_channel();
        let (ready, started) = mpsc::sync_channel(1);
        let (exited, done) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("flyenv-ftp".into())
            .spawn(move || {
                let result = Builder::new_current_thread()
                    .enable_all()
                    .build()?
                    .block_on(async move {
                        let listener = TcpListener::bind(address).await?;
                        if ready.send(listener.local_addr()?).is_err() {
                            return Ok(());
                        }
                        listen(listener, accounts, receiver).await
                    });
                exited.send(()).unwrap_or_else(|_| {
                    // The recipient is gone. Its cancellation does not change the worker result.
                });
                result
            })?;
        let Ok(_bound) = started.recv() else {
            worker.join().map_err(|_| worker_error())??;
            return Err(worker_error());
        };
        Ok(Self {
            #[cfg(test)]
            address: _bound,
            stopping: false,
            commands,
            worker: Some(worker),
            done,
        })
    }
    pub(super) fn running(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| !worker.is_finished())
    }

    // The caller has already committed the deletion and released the account lock.
    pub(super) fn disconnect(&self, user: &str) -> Result<()> {
        if !self.running() {
            return Ok(());
        }
        let (reply, result) = mpsc::sync_channel(1);
        self.commands
            .send(Command::Disconnect(user.to_owned(), reply))
            .map_err(|_| worker_error())?;
        result.recv_timeout(DRAIN).map_err(|_| stopping())?
    }
    pub(super) fn ensure_started(&self) -> Result<bool> {
        if self.stopping {
            Err(stopping())
        } else {
            Ok(true)
        }
    }
    pub(super) fn stop(&mut self) -> Result<()> {
        self.stop_for(DRAIN)
    }
    fn stop_for(&mut self, timeout: Duration) -> Result<()> {
        let Some(worker) = self.worker.as_ref() else {
            return Ok(());
        };
        self.stopping = true;
        self.commands.send(Command::Stop).unwrap_or_else(|_| {
            // A closed receiver means the worker no longer needs a stop signal.
        });
        if !worker.is_finished()
            && matches!(
                self.done.recv_timeout(timeout),
                Err(mpsc::RecvTimeoutError::Timeout)
            )
        {
            return Err(stopping());
        }
        self.worker
            .take()
            .ok_or_else(worker_error)?
            .join()
            .map_err(|_| worker_error())?
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

async fn listen(
    listener: TcpListener,
    accounts: Accounts,
    mut commands: channel::UnboundedReceiver<Command>,
) -> Result<()> {
    let mut sessions = Vec::<Session>::new();
    let mut reap = tokio::time::interval(Duration::from_secs(1));
    let result = loop {
        tokio::select! {
                    biased;
                    request = commands.recv() => match request {
                        None | Some(Command::Stop) => break Ok(()),
                        Some(Command::Disconnect(user, reply)) => {
                            let result = drain(&mut sessions,|s|s.login.belongs_to(&user));
                            reply.send(result).unwrap_or_else(|_| {
        // The recipient is gone. Its cancellation does not change the worker result.
        });
                        }
                    },
                    _ = reap.tick() => {
                        sessions.retain(|s| s.worker.as_ref().is_some_and(|worker| !worker.is_finished()));
                    },
                    next = listener.accept(), if sessions.len() < MAX_SESSIONS => match next {
                        Ok((stream,peer)) => match Session::new(stream, peer, accounts.clone()) {
                            Ok(session) => sessions.push(session),
                            Err(e) => break Err(e),
                        },
                        Err(e) if matches!(e.kind(), std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::Interrupted) => continue,
                        Err(error) => break Err(error.into()),
                    }
                }
    };
    drop(listener);
    result.and(drain(&mut sessions, |_| true))
}

// Signal everyone first. One slow transfer cannot delay cancellation of another.
fn drain(sessions: &mut Vec<Session>, matches: impl Fn(&Session) -> bool) -> Result<()> {
    for session in sessions.iter_mut().filter(|s| matches(s)) {
        session.cancel();
    }
    let mut result = Ok(());
    sessions.retain_mut(|session| {
        if session.stop.is_some() {
            return true;
        }
        if let Err(error) = session.join() {
            result = Err(error);
        }
        false
    });
    result
}

struct Session {
    login: Arc<Login>,
    stop: Option<oneshot::Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl Session {
    fn new(stream: TcpStream, peer: SocketAddr, accounts: Accounts) -> Result<Self> {
        let stream = stream.into_std()?;
        let login = Arc::new(Login::new(accounts));
        let auth = login.clone();
        let (stop, cancelled) = oneshot::channel();
        // libunftp::service spawns independent tasks, including passive listeners.
        // A per-connection runtime drops all of them on disconnect, even mid-transfer.
        let worker =
            thread::Builder::new()
                .name("flyenv-ftp-client".into())
                .spawn(move || {
                    let Ok(rt) = Builder::new_current_thread().enable_all().build() else {
                        return;
                    };
                    rt.block_on(async move {
                        let Ok(stream) = TcpStream::from_std(stream) else {
                            return;
                        };
                        let host = if peer.ip().is_loopback() {
                            Ipv4Addr::LOCALHOST
                        } else {
                            flyenv_platform::interfaces::addresses()
                                .into_iter()
                                .next()
                                .unwrap_or(Ipv4Addr::LOCALHOST)
                        };
                        let Ok(ftp) = ServerBuilder::<Storage, Home>::with_user_detail_provider::<
                            Home,
                        >(Box::new(|| Storage), auth.clone())
                        .authenticator(auth)
                        .active_passive_mode(ActivePassiveMode::ActiveAndPassive)
                        .passive_host(host)
                        .passive_ports(49152..=65535)
                        .logger(slog::Logger::root(slog::Discard, slog::o!()))
                        .build() else {
                            return;
                        };
                        tokio::select! {
                            _ = cancelled => {},
                            _ = ftp.service(stream) => {},
                        }
                    });
                })?;
        Ok(Self {
            login,
            stop: Some(stop),
            worker: Some(worker),
        })
    }
    fn cancel(&mut self) {
        if let Some(stop) = self.stop.take() {
            stop.send(()).unwrap_or_else(|_| {
                // A closed receiver means the worker no longer needs a stop signal.
            });
        }
    }
    fn join(&mut self) -> Result<()> {
        if let Some(worker) = self.worker.take() {
            worker.join().map_err(|_| worker_error())?;
        }
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.cancel();
        let _ = self.join();
    }
}
