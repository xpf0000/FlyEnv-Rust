use super::*;
use crate::download::TransferState;
use std::{
    net::TcpListener,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Fixture<const PROGRESS: bool>;

impl<const PROGRESS: bool> Publisher for Fixture<PROGRESS> {
    const CACHED_ARCHIVE_PROGRESS: bool = PROGRESS;
    const INSTALLED_ROW_REMOVAL: bool = PROGRESS;
    const BIN: &'static str = "fixture";

    fn url(_version: &str) -> String {
        "https://example.invalid/fixture".into()
    }
    fn catalog(_cache: &Path) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
    fn valid(_version: &str) -> bool {
        true
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        let tree = tempfile::tempdir_in(staging.path())?;
        let package = tree.path().join("package");
        fs::create_dir(&package)?;
        let bytes = fs::read(archive)?;
        // Observe the phase at extraction itself. Polling can miss a short
        // cache check, especially when a corrupt file fails immediately.
        let mut progress = Progress::default();
        ctx.update(|snapshot| progress = snapshot.clone())?;
        assert_eq!(progress.state, TransferState::Installing);
        if bytes == b"bad" {
            assert_eq!(progress.bytes, 0);
            assert_eq!(progress.total, None);
            assert_eq!(progress.percent, PROGRESS.then_some(100.0));
        } else if progress.bytes != 0 {
            assert_eq!(progress.bytes, bytes.len() as u64);
            assert_eq!(progress.percent, Some(100.0));
        }
        fs::write(package.join(Self::EXECUTABLE), bytes)?;
        Ok(tree)
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.join("package")
    }
    fn verify(_ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        if fs::read(root.join(Self::EXECUTABLE))?.starts_with(b"bad") {
            return Err(Error::new("archive", "invalid cache"));
        }
        Ok(())
    }
}

#[test]
fn invalid_cache_is_replaced_after_install_check_fails() -> Result<()> {
    check_cache::<false>("bad")
}

#[test]
fn service_rescan_reads_admitted_rows_while_an_independent_feed_is_pending() -> Result<()> {
    use std::sync::OnceLock;

    #[derive(Default)]
    struct SlowFeed;
    static PAUSE: OnceLock<(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>)> = OnceLock::new();
    impl Publisher for SlowFeed {
        const BIN: &'static str = "fixture";
        fn catalog(_: &Path) -> Result<Vec<String>> {
            let (entered, resume) = PAUSE.get().unwrap();
            entered.send(()).unwrap();
            lock(resume)?.recv_timeout(Duration::from_secs(15)).unwrap();
            Ok(vec!["2.0".into()])
        }
        fn url(version: &str) -> String {
            format!("https://example.invalid/{version}")
        }
        fn valid(_: &str) -> bool {
            true
        }
        fn root(tree: &Path, _: &str) -> PathBuf {
            tree.to_owned()
        }
    }
    let temp = tempfile::tempdir()?;
    let owner = ManagedDirectory::open(temp.path(), "service")?;
    let releases = Packages::<SlowFeed>::per_version();
    record_state::<SlowFeed>(&mut *lock(&releases.catalog)?, "1.0", None);
    let (entered, paused) = mpsc::channel();
    let (resume, waiting) = mpsc::channel();
    let (result, local) = mpsc::channel();
    PAUSE.set((entered, Mutex::new(waiting))).unwrap();
    thread::scope(|scope| {
        let feed = scope.spawn(|| releases.catalog(&owner));
        paused.recv_timeout(Duration::from_secs(5)).unwrap();
        scope.spawn(|| {
            let operations = releases.transfer_operations(&owner);
            let read = operations
                .iter()
                .find(|op| op.name == "localReleases")
                .unwrap();
            result.send(read.invoke("{}")).unwrap();
        });
        let scanned = local.recv_timeout(Duration::from_secs(3));
        resume.send(()).unwrap();
        assert_eq!(feed.join().unwrap()?[0].version, "2.0");
        let data = scanned.expect("service scan waited for the remote catalog")?;
        let rows: serde_json::Value = serde_json::from_str(&data).unwrap();
        assert_eq!(rows[0]["version"], "1.0");
        assert!(releases.listed("2.0")?);
        assert!(!releases.listed("1.0")?);
        Ok(())
    })
}

#[test]
fn cached_archives_report_completion_and_return_to_download_only_on_failure() -> Result<()> {
    check_cache::<true>("good")?;
    check_cache::<true>("bad")
}

fn check_cache<const PROGRESS: bool>(cached: &str) -> Result<()> {
    let invalid = cached == "bad";
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let cache = root.join("cache");
    fs::create_dir(&cache)?;
    fs::write(cache.join("fixture-1.0.0.zip"), cached)?;
    let destination = root.join("packages/fixture-1.0.0");
    fs::create_dir_all(root.join("packages"))?;
    let transfer = Arc::new(Transfer::default());
    let (sender, receiver) = mpsc::channel();
    let worker_cache = cache.clone();
    let monitor = Arc::clone(&transfer);
    transfer.start("1.0.0", &destination, move |ctx| {
        let mut fetched = false;
        let result = install_with::<Fixture<PROGRESS>>(
            ctx,
            "1.0.0",
            &Fixture::<PROGRESS>::url("1.0.0"),
            &worker_cache,
            &Fixture::<PROGRESS>,
            || Ok(()),
            |_ctx, archive| {
                fetched = true;
                let snapshot = monitor.snapshot()?;
                assert_eq!(snapshot.bytes, 0);
                assert_eq!(snapshot.percent, None);
                assert_eq!(
                    snapshot.state,
                    if PROGRESS {
                        TransferState::Downloading
                    } else {
                        TransferState::Installing
                    }
                );
                fs::write(archive, b"good")?;
                Ok(())
            },
        );
        assert_eq!(fetched, invalid);
        let snapshot = monitor.snapshot()?;
        assert_eq!(snapshot.bytes, 0);
        assert_eq!(snapshot.percent, (PROGRESS && !invalid).then_some(100.0));
        sender
            .send(result.as_ref().map(|_| ()).map_err(|e| format!("{e:?}")))
            .map_err(|e| Error::new("fixture", e))?;
        result
    })?;
    assert_eq!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .map_err(|e| Error::new("fixture", e))?,
        Ok(())
    );
    transfer.shutdown(Duration::from_secs(3))?;
    assert_eq!(fs::read(destination.join("fixture"))?, b"good");
    assert_eq!(fs::read(cache.join("fixture-1.0.0.zip"))?, b"good");
    Ok(())
}

#[test]
fn failed_cache_retries_one_stream_and_publishes_only_a_verified_tree() -> Result<()> {
    for body in [b"good", b"bad!"] {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let cache = root.join("cache");
        fs::create_dir(&cache)?;
        let archive = cache.join("fixture-1.0.0.zip");
        fs::write(&archive, "bad")?;
        let destination = root.join("packages/fixture-1.0.0");
        fs::create_dir_all(root.join("packages"))?;
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let url = format!("http://{}/archive", listener.local_addr()?);
        let transfer = Arc::new(Transfer::default());
        let (done, result) = mpsc::channel();
        transfer.start("1.0.0", &destination, move |ctx| {
            let installed = install_with(
                ctx,
                "1.0.0",
                &url,
                &cache,
                &Fixture::<true>,
                || Ok(()),
                |ctx, stage| {
                    runtime()?.block_on(async {
                        let response = reqwest::Client::builder()
                            .no_proxy()
                            .timeout(Duration::from_secs(8))
                            .build()
                            .map_err(network)?
                            .get(&url)
                            .send()
                            .await
                            .map_err(network)?;
                        write_archive(response, stage, ctx).await
                    })
                },
            );
            done.send(installed.is_ok())
                .map_err(|e| Error::new("fixture", e))?;
            installed
        })?;
        listener.set_nonblocking(true)?;
        let deadline = Instant::now() + Duration::from_secs(6);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => return Err(e.into()),
            }
        };
        // macOS passes the listener's nonblocking mode to the accepted socket.
        // A connection can arrive before the client writes the HTTP headers.
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut request = [0; 1024];
        stream.read_exact(&mut request[..13])?;
        assert_eq!(&request[..13], b"GET /archive ");
        let waiting = transfer.snapshot()?;
        assert_eq!(waiting.state, TransferState::Downloading);
        assert_eq!(
            (waiting.bytes, waiting.total, waiting.percent),
            (0, None, None)
        );
        assert!(!archive.exists() && !destination.exists());
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n")?;
        stream.write_all(&body[..1])?;
        loop {
            let current = transfer.snapshot()?;
            assert_eq!(current.state, TransferState::Downloading);
            if current.bytes != 0 {
                assert_eq!(
                    (current.bytes, current.total, current.percent),
                    (1, Some(4), Some(25.0))
                );
                break;
            }
            assert!(Instant::now() < deadline, "{current:?}");
            thread::sleep(Duration::from_millis(5));
        }
        stream.write_all(&body[1..])?;
        let valid = body == b"good";
        assert_eq!(
            result
                .recv_timeout(Duration::from_secs(6))
                .map_err(|e| Error::new("fixture", e))?,
            valid
        );
        transfer.shutdown(Duration::from_secs(3))?;
        assert_eq!(
            transfer.snapshot()?.state,
            if valid {
                TransferState::Installed
            } else {
                TransferState::Error
            }
        );
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(
            fs::read_dir(root.join("packages"))?.count(),
            usize::from(valid)
        );
        assert_eq!(archive.exists(), valid);
        if valid {
            assert_eq!(fs::read(&archive)?, body);
            assert_eq!(fs::read(destination.join("fixture"))?, body);
        }
    }
    Ok(())
}

#[test]
fn installed_row_deletion_preserves_replacements_and_never_admits_a_download() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let owner = ManagedDirectory::open(temp.path(), "service")?;
    let releases = Packages::<Fixture<true>>::per_version();
    let version = "1.0";
    assert_eq!(releases.removal_identity(&owner, version)?, None);
    assert!(!owner.path.join("packages").exists());
    let dir = owner.create_subdirectory(Path::new("packages/fixture-1.0"))?;
    let bin = dir.join("fixture");
    let publish = || -> Result<()> {
        fs::write(&bin, "test")?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let receipt = Receipt {
            url: Fixture::<true>::url(version),
            directory: directory_id(&dir)?,
            executable: Fingerprint::read(&bin)?,
            bundled_config: None,
            resources: None,
        };
        fs::write(dir.join(RECEIPT), serde_json::to_vec(&receipt).unwrap())?;
        Ok(())
    };
    publish()?;
    let op = Mutex::new(());
    let first = releases.removal_identity(&owner, version)?.unwrap();
    assert!(releases.install(&owner, version).is_err());
    assert!(
        releases
            .remove(&owner, &op, version, None, |_, _| panic!())
            .is_err()
    );
    fs::rename(&dir, temp.path().join("previous"))?;
    fs::create_dir(&dir)?;
    publish()?;
    assert!(
        releases
            .remove(&owner, &op, version, Some(&first), |_, _| panic!())
            .is_err()
    );
    let current = releases.removal_identity(&owner, version)?.unwrap();
    assert_ne!(first, current);
    assert_eq!(
        releases.remove(&owner, &op, version, Some(&current), |_, verify| verify())?,
        None
    );
    assert!(!dir.exists());
    assert!(temp.path().join("previous/fixture").is_file());
    assert!(releases.install(&owner, version).is_err());
    Ok(())
}
