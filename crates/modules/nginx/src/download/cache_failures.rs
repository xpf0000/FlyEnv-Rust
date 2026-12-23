use super::*;
use flyenv_core::download::Transfer;
use std::{net::TcpListener, os::unix::fs::symlink, sync::mpsc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    ReplacedFile,
    ReplacedParent,
    Interrupted,
    BadResponse,
    BadRetry,
}

fn interrupted(archive: &Path, ctx: &InstallContext) -> Result<()> {
    // Only the test transport is local HTTP. Use the production stream writer.
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    runtime()?.block_on(async {
        listener.set_nonblocking(true)?;
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(4))
            .build()
            .map_err(network)?;
        let server =
            async {
                use tokio::io::{AsyncReadExt, AsyncWriteExt};
                let (mut socket, _) = listener.accept().await?;
                let mut buf = [0; 2048];
                assert!(socket.read(&mut buf).await? > 0);
                socket.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 1024\r\nConnection: close\r\n\r\npartial",
            ).await?;
                Ok(())
            };
        let download = async {
            let response = client
                .get(format!("http://{address}/archive"))
                .send()
                .await
                .map_err(network)?;
            write_download(response, archive, ctx).await
        };
        tokio::try_join!(server, download).map(|_| ())
    })
}

#[test]
fn changed_entries_and_partial_responses_do_not_publish() -> Result<()> {
    use Case::*;
    for case in [
        ReplacedFile,
        ReplacedParent,
        Interrupted,
        BadResponse,
        BadRetry,
    ] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let dir = root.join("cache");
        let packages = root.join("packages");
        fs::create_dir(&dir)?;
        fs::create_dir(&packages)?;
        let cache = dir.join("static-nginx-1.0.tar.xz");
        if case != BadResponse {
            fs::write(&cache, b"old")?;
        }
        let outside = root.join("outside");
        fs::create_dir(&outside)?;
        let other = outside.join(cache.file_name().unwrap());
        fs::write(&other, b"private")?;
        let target = cache.clone();
        let transfer = Arc::new(Transfer::default());
        let (tx, rx) = mpsc::channel();
        transfer.start("1.0", &packages.join("nginx-1.0"), move |ctx| {
            let staging = ctx.staging()?;
            let archive = staging.path().join("download");
            let mut calls = 0;
            let result = cached_release(
                ctx,
                "1.0",
                &archive,
                || {
                    calls += 1;
                    if case == Interrupted {
                        return interrupted(&archive, ctx);
                    }
                    fs::write(&archive, b"invalid xz")?;
                    Ok(())
                },
                || {
                    match case {
                        ReplacedFile => {
                            fs::rename(&target, root.join("old"))?;
                            fs::write(&target, b"replacement")?;
                        }
                        ReplacedParent => {
                            fs::rename(&dir, root.join("old"))?;
                            symlink(&outside, &dir)?;
                        }
                        _ => return unpack(&archive, &staging, Format::TarXz),
                    }
                    Err(Error::new("archive", "changed during extraction"))
                },
            );
            let err = result.unwrap_err();
            if case == Interrupted {
                assert_eq!(fs::read(archive)?, b"partial");
            }
            tx.send((calls, err.code)).unwrap();
            Err(err)
        })?;
        let (calls, code) = rx.recv_timeout(Duration::from_secs(8)).unwrap();
        transfer.shutdown(Duration::from_secs(3))?;
        assert_eq!(
            calls,
            usize::from(!matches!(case, ReplacedFile | ReplacedParent)),
            "{case:?} {code}"
        );
        assert_eq!(fs::read(&other)?, b"private");
        assert_eq!(fs::read_dir(&packages)?.count(), 0);
        match case {
            ReplacedFile => assert_eq!(fs::read(cache)?, b"replacement"),
            ReplacedParent => assert_eq!(code, "ownership"),
            Interrupted => {
                assert_eq!(code, "network");
                assert!(!cache.exists());
            }
            BadResponse | BadRetry => assert_eq!(fs::read(cache)?, b"invalid xz"),
        }
    }
    Ok(())
}

#[test]
fn valid_archive_without_nginx_is_not_a_successful_installation() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::create_dir(root.join("cache"))?;
    fs::create_dir(root.join("packages"))?;
    fs::write(root.join("README"), "no executable")?;
    let cache = root.join("cache/static-nginx-1.28.0.tar.xz");
    assert!(
        std::process::Command::new("/usr/bin/tar")
            .current_dir(&root)
            .env("COPYFILE_DISABLE", "1")
            .args(["-cJf"])
            .arg(&cache)
            .arg("README")
            .status()?
            .success()
    );
    let original = fs::read(&cache)?;
    let release = Release {
        version: "1.28.0".into(),
        url: "http://127.0.0.1:1/not-requested.tar.xz".into(),
    };
    let transfer = Arc::new(Transfer::default());
    let (tx, rx) = mpsc::channel();
    transfer.start("1.28.0", &root.join("packages/nginx-1.28.0"), move |ctx| {
        let result = install_release(&release, ctx);
        tx.send(result.as_ref().err().map(|err| err.code)).unwrap();
        result
    })?;
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some("missing")
    );
    transfer.shutdown(Duration::from_secs(3))?;
    assert_eq!(fs::read(cache)?, original);
    assert_eq!(fs::read_dir(root.join("packages"))?.count(), 0);
    Ok(())
}
