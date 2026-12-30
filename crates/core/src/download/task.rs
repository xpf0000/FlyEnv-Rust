use super::{Progress, TransferState};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    future::Future,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};
use tokio::sync::watch;

#[derive(Default)]
struct Task {
    progress: Progress,
    cancel: Option<watch::Sender<bool>>,
    published: bool,
}
#[derive(Default)]
pub struct Transfer(Mutex<Task>, Condvar);

pub struct InstallContext {
    transfer: Arc<Transfer>,
    cancel: watch::Receiver<bool>,
    destination: PathBuf,
}
fn cancelled() -> Error {
    Error::new("cancelled", "Download cancelled")
}
impl Transfer {
    pub fn snapshot(&self) -> Result<Progress> {
        Ok(lock(&self.0)?.progress.clone())
    }
    pub fn cancel(&self) -> Result<Progress> {
        let task = lock(&self.0)?;
        if !task.published
            && let Some(tx) = &task.cancel
        {
            tx.send_replace(true);
        }
        Ok(task.progress.clone())
    }
    /// Cancel the current operation and wait until staging and its owner lock are released.
    pub fn shutdown(&self, timeout: Duration) -> Result<()> {
        let task = lock(&self.0)?;
        if !task.published
            && let Some(cancel) = &task.cancel
        {
            cancel.send_replace(true);
        }
        let (task, _) = self
            .1
            .wait_timeout_while(task, timeout, |task| task.cancel.is_some())
            .map_err(|_| Error::new("internal", "worker lock poisoned"))?;
        if task.cancel.is_some() {
            return Err(Error::new(
                "stopping",
                "Waiting for the install worker to finish",
            ));
        }
        Ok(())
    }

    pub fn while_idle<T>(&self, action: impl FnOnce() -> Result<T>) -> Result<T> {
        let task = lock(&self.0)?;
        if task.cancel.is_some() {
            return Err(Error::new("busy", "Wait for the current download"));
        }
        action()
    }
    pub fn start(
        self: &Arc<Self>,
        version: &str,
        destination: &Path,
        work: impl FnOnce(&InstallContext) -> Result<()> + Send + 'static,
    ) -> Result<Progress> {
        self.begin(version, destination, false, work)
    }

    /// A provider with a rollback strategy may replace an existing installation.
    /// The worker must verify the old target and activate through commit.
    pub fn start_replacement(
        self: &Arc<Self>,
        version: &str,
        destination: &Path,
        work: impl FnOnce(&InstallContext) -> Result<()> + Send + 'static,
    ) -> Result<Progress> {
        self.begin(version, destination, true, work)
    }

    fn begin(
        self: &Arc<Self>,
        version: &str,
        destination: &Path,
        replacement: bool,
        work: impl FnOnce(&InstallContext) -> Result<()> + Send + 'static,
    ) -> Result<Progress> {
        flyenv_platform::command::check_active()?;
        let mut task = lock(&self.0)?;
        if task.cancel.is_some() {
            return Err(Error::new("busy", "A download is active"));
        }
        if !replacement && destination.try_exists()? {
            return Err(Error::new("installed", "Destination already exists"));
        }
        let (tx, rx) = watch::channel(false);
        task.cancel = Some(tx);
        task.published = false;
        task.progress = Progress {
            state: TransferState::Downloading,
            version: version.to_owned(),
            ..Progress::default()
        };
        let context = InstallContext {
            transfer: Arc::clone(self),
            cancel: rx,
            destination: destination.to_owned(),
        };
        let network = super::NetworkProfile::current();
        let spawned = thread::Builder::new()
            .name("package-download".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    network.run(|| work(&context))
                }))
                .unwrap_or_else(|_| Err(Error::new("internal", "Install worker panicked")));
                match context.transfer.0.lock() {
                    Ok(mut task) => {
                        match result {
                            Ok(()) if task.published => {
                                task.progress.state = TransferState::Installed
                            }
                            Ok(()) => {
                                task.progress.state = TransferState::Error;
                                task.progress.error =
                                    Some("Install worker did not publish a package".into());
                            }
                            Err(error) => {
                                task.progress.state = if error.code == "cancelled" {
                                    TransferState::Cancelled
                                } else {
                                    TransferState::Error
                                };
                                task.progress.error = Some(error.message);
                            }
                        }
                        task.progress.speed = 0.0;
                        task.cancel = None;
                        context.transfer.1.notify_all();
                    }
                    Err(error) => eprintln!("Download state: {error}"),
                }
            });
        if let Err(error) = spawned {
            task.cancel = None;
            task.progress.state = TransferState::Error;
            task.progress.error = Some(error.to_string());
            return Err(error.into());
        }
        Ok(task.progress.clone())
    }
}

impl InstallContext {
    /// Config files written in staging may need paths at their final location.
    pub fn destination(&self) -> &Path {
        &self.destination
    }

    pub fn ensure_active(&self) -> Result<()> {
        if *self.cancel.borrow() {
            Err(cancelled())
        } else {
            Ok(())
        }
    }

    pub async fn cancellable<T>(&self, operation: impl Future<Output = Result<T>>) -> Result<T> {
        let mut rx = self.cancel.clone();
        self.ensure_active()?;
        tokio::select! {
            result = operation => result,
            _ = rx.changed() => Err(cancelled()),
        }
    }

    pub(super) fn update(&self, f: impl FnOnce(&mut Progress)) -> Result<()> {
        f(&mut lock(&self.transfer.0)?.progress);
        Ok(())
    }

    /// Use the same bounded writer and cancellation as a single archive.
    /// Both requests finish independently so a successful sibling can be cached.
    pub async fn write_pair<F: Future<Output = Result<reqwest::Response>>>(
        &self,
        requests: [F; 2],
        paths: [&Path; 2],
    ) -> Result<[Result<()>; 2]> {
        let children = paths.map(|path| Self {
            transfer: Arc::default(),
            cancel: self.cancel.clone(),
            destination: path.into(),
        });
        let write = async |request: F, child: &Self| {
            super::http::write_archive(request.await?, &child.destination, child).await
        };
        let [first, second] = requests;
        let both = async {
            let (a, b) = tokio::join!(write(first, &children[0]), write(second, &children[1]));
            [a, b]
        };
        tokio::pin!(both);
        let sample = || {
            let a = children[0].transfer.snapshot()?;
            let b = children[1].transfer.snapshot()?;
            let percent = |item: &Progress| {
                if item.state == TransferState::Installing {
                    100.0
                } else {
                    item.percent.unwrap_or_default()
                }
            };
            self.update(|progress| {
                progress.bytes = a.bytes + b.bytes;
                progress.total = a.total.zip(b.total).map(|(a, b)| a + b);
                progress.speed = a.speed + b.speed;
                progress.percent = Some(((percent(&a) + percent(&b)) / 2.0).round());
            })
        };
        self.cancellable(async {
            loop {
                tokio::select! {
                    results = &mut both => {
                        sample()?;
                        return Ok(results);
                    },
                    _ = tokio::time::sleep(Duration::from_millis(100)) => sample()?,
                }
            }
        })
        .await
    }

    pub fn metadata_source(&self, source: &'static str) -> Result<()> {
        self.update(|progress| progress.metadata_source = Some(source))
    }

    /// A complete local archive has no network bytes. If extraction fails,
    /// restore the pending download state before a provider retries.
    pub fn extract_cached<T>(&self, extract: impl FnOnce() -> Result<T>) -> Result<T> {
        self.ensure_active()?;
        self.update(|progress| {
            progress.state = TransferState::Installing;
            progress.percent = Some(100.0);
        })?;
        let result = extract();
        if result.is_err() {
            self.update(|progress| {
                progress.state = TransferState::Downloading;
                progress.percent = None;
            })?;
        }
        result
    }

    pub fn installing(&self) -> Result<()> {
        self.ensure_active()?;
        self.update(|progress| progress.state = TransferState::Installing)
    }

    pub fn staging(&self) -> Result<tempfile::TempDir> {
        let parent = self
            .destination
            .parent()
            .ok_or_else(|| Error::new("path", self.destination.display()))?;
        Ok(tempfile::Builder::new()
            .prefix(".transfer-")
            .tempdir_in(parent)?)
    }

    /// Order a short provider-specific activation against user cancellation.
    /// No transfer or progress calls are allowed from inside the callback.
    pub fn commit(&self, activate: impl FnOnce() -> Result<()>) -> Result<()> {
        let mut task = lock(&self.transfer.0)?;
        self.ensure_active()?;
        if task.published {
            return Err(Error::new("installed", self.destination.display()));
        }
        activate()?;
        task.published = true;
        Ok(())
    }

    /// Publish only a child of this operation's private staging directory.
    /// The same mutex orders publication and cancellation.
    pub fn publish(&self, staging: tempfile::TempDir, root: &Path) -> Result<()> {
        let dest = &self.destination;
        let staged = staging.path().canonicalize()?;
        let root = root.canonicalize()?;
        if !root.is_dir() || root == staged || !root.starts_with(&staged) {
            return Err(Error::new("outsideRoot", root.display()));
        }
        self.commit(|| {
            if dest.try_exists()? {
                return Err(Error::new("installed", dest.display()));
            }
            fs::rename(root, dest)?;
            Ok(())
        })?;
        if let Err(error) = staging.close() {
            self.update(|progress| {
                progress.warning = Some(format!(
                    "Installed successfully; staging cleanup will retry on the next launch: {error}"
                ))
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::download::{network, runtime};
    use std::{
        io::{Read, Write},
        net::TcpListener,
        sync::mpsc,
        time::{Duration, Instant},
    };

    fn wait_done(transfer: &Transfer) -> Progress {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let snapshot = transfer.snapshot().unwrap();
            if matches!(
                snapshot.state,
                TransferState::Cancelled | TransferState::Error | TransferState::Installed
            ) {
                return snapshot;
            }
            assert!(
                Instant::now() < deadline,
                "transfer did not reach terminal state"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn cancellation_interrupts_waiting_work_and_releases_staging_for_retry() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("installed");
        let transfer = Arc::new(Transfer::default());
        let (ready, staged) = mpsc::channel();
        transfer
            .start("1", &dest, move |ctx| {
                let staging = ctx.staging()?;
                ready.send(staging.path().to_owned()).unwrap();
                runtime()?.block_on(ctx.cancellable(std::future::pending()))
            })
            .unwrap();
        let scratch = staged.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(scratch.is_dir());
        assert_eq!(
            transfer.start("2", &dest, |_| Ok(())).unwrap_err().code,
            "busy"
        );
        assert_eq!(transfer.while_idle(|| Ok(())).unwrap_err().code, "busy");
        transfer.shutdown(Duration::from_secs(3)).unwrap();
        assert_eq!(wait_done(&transfer).state, TransferState::Cancelled);
        assert!(!scratch.exists());
        assert!(!dest.exists());
        transfer
            .start("2", &dest, |ctx| {
                let staging = ctx.staging()?;
                let package = staging.path().join("payload");
                fs::create_dir(&package)?;
                fs::write(package.join("file"), b"complete")?;
                ctx.publish(staging, &package)?;
                ctx.transfer.cancel()?;
                ctx.ensure_active()
            })
            .unwrap();
        assert_eq!(wait_done(&transfer).state, TransferState::Installed);
        assert_eq!(fs::read(dest.join("file")).unwrap(), b"complete");
        assert_eq!(
            transfer.start("2", &dest, |_| Ok(())).unwrap_err().code,
            "installed"
        );
    }

    #[test]
    fn replacement_obeys_cancellation_and_publishes_once() -> Result<()> {
        let root = tempfile::tempdir()?;
        let destination = root.path().join("current");
        fs::write(&destination, "old")?;
        let transfer = Arc::new(Transfer::default());
        transfer.start_replacement("v", &destination, |ctx| {
            ctx.transfer.cancel()?;
            ctx.commit(|| panic!("cancelled operation cannot activate"))
        })?;
        assert_eq!(wait_done(&transfer).state, TransferState::Cancelled);
        assert_eq!(fs::read(&destination)?, b"old");
        transfer.start_replacement("v", &destination, |ctx| {
            ctx.commit(|| {
                fs::write(ctx.destination(), "new")?;
                Ok(())
            })?;
            ctx.transfer.cancel()?;
            assert!(ctx.commit(|| panic!("already committed")).is_err());
            ctx.ensure_active()
        })?;
        assert_eq!(wait_done(&transfer).state, TransferState::Installed);
        assert_eq!(fs::read(&destination)?, b"new");
        Ok(())
    }

    fn response(raw: &'static [u8]) -> (Result<()>, Progress) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut buf = [0; 8192];
            assert!(socket.read(&mut buf).unwrap() > 0);
            socket.write_all(raw).unwrap();
        });
        let temp = tempfile::tempdir().unwrap();
        let (_tx, cancel) = watch::channel(false);
        let ctx = InstallContext {
            transfer: Arc::default(),
            cancel,
            destination: temp.path().join("installed"),
        };
        let result = runtime().unwrap().block_on(async {
            let response = reqwest::Client::new()
                .get(url)
                .send()
                .await
                .map_err(network)?;
            super::super::http::write_archive(response, &temp.path().join("download"), &ctx).await
        });
        server.join().unwrap();
        (result, ctx.transfer.snapshot().unwrap())
    }

    #[test]
    fn unknown_length_uses_actual_bytes_without_percentage() {
        let (result, progress) = response(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
        );
        assert!(result.is_ok());
        assert_eq!(progress.bytes, 5);
        assert_eq!(progress.total, None);
        assert_eq!(progress.percent, None);
        assert_eq!(progress.state, TransferState::Installing);
    }

    #[test]
    fn static_download_has_no_digest_size_or_empty_response_gate() {
        for raw in [
            &b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\nhello world"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n"[..],
        ] {
            let (result, _) = response(raw);
            assert!(result.is_ok(), "unexpected download error: {result:?}");
        }
    }

    #[test]
    fn rejects_http_error_and_interrupted_body() {
        for raw in [
            &b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort"[..],
        ] {
            assert_eq!(response(raw).0.unwrap_err().code, "network");
        }
    }
}
