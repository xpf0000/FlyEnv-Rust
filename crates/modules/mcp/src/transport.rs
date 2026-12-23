//! One stateless MCP HTTP listener. Each request owns its cancellation token.
//! The application owns Runtime and signals cancellation before stopping us.
mod http;
#[cfg(test)]
mod tests;

use super::{Config, Runtime};
use flyenv_shared::Result;
use hyper::{server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::Value;
use std::{
    convert::Infallible,
    io,
    sync::{Arc, Weak},
    thread::{self, JoinHandle},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    sync::{Semaphore, oneshot},
    task::JoinSet,
};

pub(super) const SUPPORTED: &str = "2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05, 2024-10-07";
const MAX_CONNECTIONS: usize = 128;
const MAX_WORKERS: usize = 16;

// The test implementation has no access to the actual tools or preferences.
trait Host: Send + Sync + 'static {
    fn config(&self) -> Result<Config>;
    fn epoch(&self) -> u64 {
        0
    }
    fn dispatch(&self, request: Value, epoch: u64) -> Option<Value>;
}
impl Host for Runtime {
    fn config(&self) -> Result<Config> {
        Runtime::config(self)
    }
    fn epoch(&self) -> u64 {
        self.epoch.load(std::sync::atomic::Ordering::Acquire)
    }
    fn dispatch(&self, request: Value, epoch: u64) -> Option<Value> {
        Runtime::dispatch(self, request, epoch)
    }
}

pub(super) struct Listener {
    close: Option<oneshot::Sender<()>>,
    worker: Option<JoinHandle<()>>,
    #[cfg(test)]
    address: std::net::SocketAddr,
}

impl Listener {
    pub(super) fn start(runtime: Arc<Runtime>, config: &Config) -> Result<Self> {
        Self::bind(&runtime, config)
    }
    fn bind<H: Host>(runtime: &Arc<H>, config: &Config) -> Result<Self> {
        let host = if config.allow_remote {
            config.host.as_str()
        } else {
            "127.0.0.1"
        };
        let socket = std::net::TcpListener::bind((host, config.port))?;
        #[cfg(test)]
        let address = socket.local_addr()?;
        socket.set_nonblocking(true)?;
        let executor = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .max_blocking_threads(MAX_WORKERS)
            .build()?;
        let listener = {
            let _entered = executor.enter();
            TcpListener::from_std(socket)?
        };
        let (close, closed) = oneshot::channel();
        let host = Arc::downgrade(runtime);
        let worker = thread::Builder::new()
            .name("flyenv-mcp-http".into())
            .spawn(move || {
                executor.block_on(serve(listener, host, closed));
                // Never hold an open socket while unwinding cancelled synchronous
                // work. In particular a tool might own the last Arc to Runtime.
                executor.shutdown_timeout(Duration::from_millis(150));
            })?;
        Ok(Self {
            close: Some(close),
            worker: Some(worker),
            #[cfg(test)]
            address,
        })
    }
    pub(super) fn running(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| !worker.is_finished())
            && self.close.as_ref().is_some_and(|close| !close.is_closed())
    }
    pub(super) fn stop(&mut self) {
        if let Some(close) = self.close.take() {
            close.send(()).unwrap_or_else(|_| {
                // A closed receiver means the worker no longer needs a stop signal.
            });
        }
        if let Some(worker) = self.worker.take()
            && worker.thread().id() != thread::current().id()
        {
            let _ = worker.join();
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop()
    }
}

async fn serve<H: Host>(listener: TcpListener, host: Weak<H>, mut closed: oneshot::Receiver<()>) {
    let mut clients = JoinSet::new();
    let workers = Arc::new(Semaphore::new(MAX_WORKERS));
    loop {
        tokio::select! {
            biased;
            _=&mut closed=>break,
            _=clients.join_next(),if !clients.is_empty()=>{},
            result=listener.accept(),if clients.len()<MAX_CONNECTIONS=>{
                let (stream,peer)=match result {
                    Ok(pair)=>pair,
                    Err(e) if e.kind()==io::ErrorKind::Interrupted=>continue,
                    Err(_)=>{tokio::time::sleep(Duration::from_millis(20)).await;continue}
                };
                let host=host.clone();
                let workers=workers.clone();
                clients.spawn(async move {
                    let service=service_fn(move |request|{
                        let host=host.clone();
                        let workers=workers.clone();
                        async move {
                            Ok::<_,Infallible>(http::respond(request,peer.ip(),host,workers).await)
                        }
                    });
                    let _=http1::Builder::new().timer(TokioTimer::new())
                        .header_read_timeout(Duration::from_secs(30))
                        .serve_connection(TokioIo::new(stream),service).await;
                });
            },
        }
    }
    drop(listener);
    clients.shutdown().await;
}
