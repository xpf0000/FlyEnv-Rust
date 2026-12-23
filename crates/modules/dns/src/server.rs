use crate::{
    Config, Log, Sites,
    rules::Rules,
    wire::{Question, Upstream},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::VecDeque,
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
};
use tokio::{net::UdpSocket, sync::oneshot, task::JoinSet};

pub(super) type History = Arc<Mutex<VecDeque<Log>>>;
pub(super) struct Server {
    pub(super) bind: Ipv4Addr,
    cancel: oneshot::Sender<()>,
    worker: JoinHandle<Result<()>>,
}

impl Server {
    pub(super) fn start(
        config: Config,
        port: u16,
        sites: Sites,
        local: Ipv4Addr,
        history: History,
    ) -> Result<Self> {
        let bind = config.bind;
        let (cancel, stop) = oneshot::channel();
        let (ready, started) = std::sync::mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("flyenv-dns".into())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()?;
                rt.block_on(async move {
                    let upstream = Arc::new(Upstream::new(&config.resolve_server)?);
                    let socket = Arc::new(UdpSocket::bind((config.bind, port)).await?);
                    let rules = Rules::new(config.resolve_ip, sites, local, "/etc/hosts".into());
                    if ready.send(()).is_err() {
                        return Ok(());
                    }
                    serve(socket, rules, upstream, history, stop).await
                })
            })?;
        let server = Self {
            bind,
            cancel,
            worker,
        };
        if started.recv().is_err() {
            server.stop()?;
            return Err(Error::new("start", "DNS listener ended before startup"));
        }
        Ok(server)
    }
    pub(super) fn finished(&self) -> bool {
        self.worker.is_finished()
    }
    pub(super) fn stop(self) -> Result<()> {
        self.cancel.send(()).unwrap_or_else(|_| {
            // A closed receiver means the worker no longer needs a stop signal.
        });
        self.worker
            .join()
            .map_err(|_| Error::new("dns", "DNS worker panicked"))?
    }
}
async fn answer(
    socket: &UdpSocket,
    addr: SocketAddr,
    query: Question,
    name: String,
    rows: Vec<(Ipv4Addr, u32)>,
    history: &History,
) {
    let Some(reply) = query.reply(&rows) else {
        return;
    };
    if socket.send_to(&reply, addr).await.is_err() {
        return;
    }
    if let Ok(mut history) = lock(history) {
        for (ip, ttl) in rows {
            history.push_front(Log {
                host: name.clone(),
                ip,
                ttl,
            });
        }
        history.truncate(1000);
    }
}

async fn serve(
    socket: Arc<UdpSocket>,
    mut rules: Rules,
    upstream: Arc<Upstream>,
    history: History,
    mut stop: oneshot::Receiver<()>,
) -> Result<()> {
    let mut pending = JoinSet::new();
    let mut buf = [0; 4096];
    loop {
        tokio::select! {
            biased;
            _=&mut stop=>break,
            Some(_)=pending.join_next(), if !pending.is_empty()=>(),
            incoming=socket.recv_from(&mut buf)=>{
                let (len,peer)=incoming?;
                let Some(query)=Question::parse(&buf[..len]) else{continue};
                let name=query.name();
                let rows=match rules.lookup(&name){
                    Ok(Some(ip))=>vec![(ip,60)],
                    Ok(None) if pending.len()<64=>{
                        let (socket,upstream,history)=(socket.clone(),upstream.clone(),history.clone());
                        pending.spawn(async move{
                            let rows=upstream.resolve(&name).await;
                            answer(&socket,peer,query,name,rows,&history).await
                        });
                        continue;
                    },
                    _=>vec![],
                };
                answer(&socket,peer,query,name,rows,&history).await;
            }
        }
    }
    pending.shutdown().await;
    Ok(())
}
