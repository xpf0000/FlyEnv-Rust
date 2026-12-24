use super::{http, interfaces::published_urls, root::Root};
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    collections::BTreeMap,
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};
use tokio::{
    net::TcpListener,
    runtime::Runtime,
    sync::oneshot,
    task::{JoinHandle, JoinSet},
};

pub struct Server {
    pub port: u16,
    pub urls: Vec<String>,
    pub exports: BTreeMap<String, String>,
    close: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

impl Server {
    pub fn start(runtime: &Runtime, path: &Path) -> io::Result<Self> {
        let root = Arc::new(Root::open(path)?);
        let listener = bind()?;
        let port = listener.local_addr()?.port();
        let listener = {
            let _entered = runtime.enter();
            TcpListener::from_std(listener)?
        };
        let (close, closed) = oneshot::channel();
        let task = runtime.spawn(serve(listener, root, closed));
        Ok(Self {
            port,
            urls: published_urls(port),
            exports: BTreeMap::new(),
            close,
            task,
        })
    }

    pub fn close(self, runtime: &Runtime) {
        // A closed receiver means the worker no longer needs a stop signal.
        self.close.send(()).unwrap_or(());
        let mut task = self.task;
        runtime.block_on(async {
            if tokio::time::timeout(Duration::from_secs(3), &mut task)
                .await
                .is_err()
            {
                task.abort();
                let _ = task.await;
            }
        });
    }
}

fn bind() -> io::Result<std::net::TcpListener> {
    let ipv6 = || -> io::Result<std::net::TcpListener> {
        let socket = Socket::new(Domain::IPV6, Type::STREAM, Some(Protocol::TCP))?;
        socket.set_only_v6(false)?;
        socket.bind(&SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)).into())?;
        socket.listen(128)?;
        Ok(socket.into())
    };
    let listener = ipv6().or_else(|_| std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

async fn serve(listener: TcpListener, root: Arc<Root>, mut closed: oneshot::Receiver<()>) {
    const MAX_CONNECTIONS: usize = 128;
    let mut clients = JoinSet::new();
    loop {
        tokio::select! {
            biased;
            _ = &mut closed => break,
            result = listener.accept(), if clients.len() < MAX_CONNECTIONS => {
                match result {
                    Ok((stream, _)) => {
                        let root = Arc::clone(&root);
                        clients.spawn(http::connection(stream, root));
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => tokio::time::sleep(Duration::from_millis(25)).await,
                }
            }
            _ = clients.join_next(), if !clients.is_empty() => {}
        }
    }
    drop(listener);
    clients.shutdown().await;
}
