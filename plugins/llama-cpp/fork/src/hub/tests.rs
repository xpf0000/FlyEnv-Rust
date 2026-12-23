use super::{
    catalog::{Item, next_from_link, pages, search_url, tree_url},
    transfer::install,
    *,
};
use crate::models::{Catalogue, download_path, resolve_root, scan};
use flyenv_core::download::{Progress, TransferState, runtime};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::Instant,
};

fn gguf() -> Vec<u8> {
    let mut data = b"GGUF".to_vec();
    fn string(data: &mut Vec<u8>, value: &str) {
        data.extend_from_slice(&(value.len() as u64).to_le_bytes());
        data.extend_from_slice(value.as_bytes());
    }
    data.extend_from_slice(&3u32.to_le_bytes());
    data.extend_from_slice(&2u64.to_le_bytes());
    data.extend_from_slice(&1u64.to_le_bytes());
    string(&mut data, "general.architecture");
    data.extend_from_slice(&8u32.to_le_bytes());
    string(&mut data, "llama");
    for tensor in ["token_embd.weight", "blk.0.attn.weight"] {
        string(&mut data, tensor);
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&1u64.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
    }
    data
}

#[test]
fn anonymous_query_and_resolver_encode_paths_and_validate_boundaries() {
    let first = search_url("", 3).unwrap();
    let params: BTreeMap<_, _> = first.query_pairs().into_owned().collect();
    assert!(!params.contains_key("search"));
    assert_eq!(params["skip"], "60");
    assert_eq!(params["limit"], "20");
    assert_eq!(params["filter"], "gguf");
    assert_eq!(params["sort"], "downloads");
    assert_eq!(params["direction"], "-1");
    let query = search_url("汉字 &/\n", 0).unwrap();
    assert_eq!(
        query
            .query_pairs()
            .find(|(key, _)| key == "search")
            .unwrap()
            .1,
        "汉字 &/\n"
    );

    let mut selection = Selection {
        repo_id: "owner/repo".to_owned(),
        revision: "main".to_owned(),
        path: "Models & Test/中文#?.gguf".to_owned(),
    };
    let url = resolver(&selection, "main").unwrap();
    assert_eq!(
        url.as_str(),
        "https://huggingface.co/owner/repo/resolve/main/Models%20&%20Test/%E4%B8%AD%E6%96%87%23%3F.gguf?download=true"
    );
    selection.path = "dir/../not-allowed.gguf".to_owned();
    assert!(resolver(&selection, "main").is_err());
    assert!(!official_asset(
        &Url::parse("https://huggingface.co.example.net/pkg").unwrap()
    ));
    assert!(official_asset(
        &Url::parse("https://cas-bridge.xethub.hf.co/pkg").unwrap()
    ));
}

#[test]
fn tree_pagination_rejects_loops_and_changes_to_origin_or_repository() {
    let rt = runtime().unwrap();
    rt.block_on(async {
        let url = tree_url("a/b", "main").unwrap();
        let link = "<https://huggingface.co/api/models/a/b/tree/main?cursor=prev>; rel=prev, <?cursor=next>; rel=\"next\"";
        assert_eq!(next_from_link(link), Some("?cursor=next"));
        let files = pages(url.clone(), |url, _| async move {
            let items: Vec<Item> = serde_json::from_str(
                r#"[{"type":"file","path":"x.gguf","lfs":{"size":120,"oid":"hash"}},
                    {"type":"file","path":"x.txt"},{"type":"file","path":"x/../escaped.gguf"}]"#)
                .unwrap();
            let next = (url.query() == Some("recursive=true")).then(|| "?cursor=next".to_owned());
            Ok((items, next, url))
        }).await.unwrap();
        assert_eq!(files.len(), 1);
        for (next, expected) in [
            ("?recursive=true", "pagination loop"),
            ("https://huggingface.co.example.net/api/models/a/b/tree/main?next", "continuation"),
            ("https://x@huggingface.co/api/models/a/b/tree/main?next", "continuation"),
            ("/api/models/a/b/tree/other?next", "continuation"),
            ("http://huggingface.co/api/models/a/b/tree/main?next", "continuation"),
        ] {
            let result = pages(url.clone(), |effective, _| async move { Ok((vec![], Some(next.into()), effective)) }).await;
            assert!(matches!(result, Err(error) if error.message.contains(expected)));
        }
    });
}

struct Feed {
    address: String,
    stopped: mpsc::Sender<()>,
    thread: thread::JoinHandle<()>,
}

#[cfg(test)]
impl Feed {
    fn open(data: Vec<u8>, slow: bool) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = format!("http://{}/model.gguf", listener.local_addr().unwrap());
        let (stopped, rx) = mpsc::channel();
        let thread = thread::spawn(move || {
            let (mut connection, _) = listener.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = [0u8; 1024];
            assert!(connection.read(&mut request).unwrap() > 0);
            write!(
                connection,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                data.len()
            )
            .unwrap();
            if slow {
                connection.write_all(&data[..10]).unwrap();
                let _ = rx.recv_timeout(Duration::from_secs(6));
            } else {
                connection.write_all(&data).unwrap();
            }
        });
        Self {
            address,
            stopped,
            thread,
        }
    }

    fn stop(self) {
        let _ = self.stopped.send(());
        self.thread.join().unwrap();
    }
}

#[cfg(test)]
fn wait(download: &Download, then: impl Fn(&Progress) -> bool) -> Progress {
    let cutoff = Instant::now() + Duration::from_secs(5);
    loop {
        let progress = download.progress().unwrap();
        if then(&progress) {
            return progress;
        }
        assert!(
            Instant::now() < cutoff,
            "download did not reach the expected state: {progress:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

fn terminal(download: &Download) -> Progress {
    wait(download, |p| {
        matches!(
            p.state,
            TransferState::Installed | TransferState::Error | TransferState::Cancelled
        )
    })
}

#[cfg(test)]
fn target(root: &Path) -> PathBuf {
    download_path(root, "test/model", "main", "model.gguf").unwrap()
}

#[cfg(test)]
fn start_fixture(
    download: &Download,
    root: &Path,
    catalogue: Arc<Catalogue>,
    feed: &Feed,
    publisher_sha: String,
) {
    let address = feed.address.clone();
    let selection = Selection {
        repo_id: "test/model".to_owned(),
        revision: "main".to_owned(),
        path: "model.gguf".to_owned(),
    };
    let file = HubFile {
        selection,
        size: gguf().len() as u64,
        sha256: Some(publisher_sha),
        download_url: "https://huggingface.co/test/model/resolve/main/model.gguf?download=true"
            .into(),
        license: Some("mit".into()),
    };
    download
        .start_job(catalogue, root, "test1", &target(root), move |root, ctx| {
            runtime()?.block_on(ctx.cancellable(async {
                let result = Client::builder()
                    .no_proxy()
                    .build()
                    .map_err(invalid)?
                    .get(address)
                    .send()
                    .await
                    .map_err(invalid)?;
                install(root, ctx, file, result, Some("b".repeat(40)), false).await
            }))
        })
        .unwrap();
}

#[cfg(test)]
fn fixture() -> (tempfile::TempDir, PathBuf, Arc<Catalogue>, Vec<u8>, String) {
    let dir = tempfile::tempdir().unwrap();
    let owner = fs::canonicalize(dir.path()).unwrap();
    let root = resolve_root(&owner, None, true).unwrap();
    let catalogue = Arc::new(Catalogue::open(&owner).unwrap());
    let data = gguf();
    let sha = format!("{:x}", Sha256::digest(&data));
    (dir, root, catalogue, data, sha)
}

#[test]
fn transfer_delivers_validated_model_and_retries_registration_without_redownload() {
    let (dir, root, catalogue, data, sha) = fixture();
    fs::create_dir(dir.path().join("models.json")).unwrap();
    let feed = Feed::open(data, false);
    let download = Download::default();
    start_fixture(&download, &root, Arc::clone(&catalogue), &feed, sha.clone());
    assert!(
        terminal(&download)
            .warning
            .unwrap()
            .contains("retry catalogue registration")
    );
    feed.stop();
    let model = download.record("test1").unwrap().unwrap();
    assert!(model.standalone);
    assert_eq!(model.sha256, Some(sha));
    assert_eq!(model.license.as_deref(), Some("mit"));
    assert_eq!(model.resolved_revision, Some("b".repeat(40)));
    assert_eq!(scan(&root).unwrap().models[0].local_path, model.local_path);
    assert!(catalogue.records().unwrap().is_empty());
    fs::remove_dir(dir.path().join("models.json")).unwrap();
    let restored = download.retry_registration("test1", &catalogue).unwrap();
    assert_eq!(restored.key(), model.key());
    assert_eq!(catalogue.records().unwrap().len(), 1);
    assert!(download.progress().unwrap().warning.is_none());
    assert_eq!(
        download.cancel("wrongOperation").unwrap_err().code,
        "staleOperation"
    );
}

#[test]
fn cancelled_transfer_removes_all_of_its_staging() {
    let (_dir, root, catalogue, data, sha) = fixture();
    let feed = Feed::open(data, true);
    let download = Download::default();
    start_fixture(&download, &root, catalogue, &feed, sha);
    wait(&download, |p| p.bytes > 0);
    assert!(download.cancel("previous").is_err());
    download.cancel("test1").unwrap();
    assert_eq!(terminal(&download).state, TransferState::Cancelled);
    assert!(download.record("test1").unwrap().is_none());
    assert_eq!(
        fs::read_dir(target(&root).parent().unwrap())
            .unwrap()
            .count(),
        0
    );
    feed.stop();
}

#[test]
fn bad_sha_or_sidecar_conflict_never_leaves_a_model_or_overwrites_content() {
    for bad_sha in [true, false] {
        let (_dir, root, catalogue, data, sha) = fixture();
        let path = target(&root);
        let sidecar = path.with_file_name("model.gguf.flyenv.json");
        if !bad_sha {
            fs::write(&sidecar, "new owner").unwrap();
        }
        let feed = Feed::open(data, false);
        let download = Download::default();
        start_fixture(
            &download,
            &root,
            catalogue,
            &feed,
            if bad_sha { "a".repeat(64) } else { sha },
        );
        assert_eq!(terminal(&download).state, TransferState::Error);
        assert!(download.record("test1").unwrap().is_none() && !path.exists());
        let count = fs::read_dir(path.parent().unwrap()).unwrap().count();
        assert_eq!(count, usize::from(!bad_sha));
        if !bad_sha {
            assert_eq!(fs::read_to_string(sidecar).unwrap(), "new owner");
        }
        feed.stop();
    }
}

#[test]
#[ignore = "Downloads a 1.2 MB public test GGUF from Hugging Face"]
fn public_hub_small_model_end_to_end() {
    let proxy = std::env::var("FLYENV_LLAMA_HUB_PROXY").ok();
    let hub = Arc::new(Hub::default());
    let query = hub.search("", 0, true, proxy.as_deref()).unwrap();
    assert_eq!(query.len(), PAGE_SIZE as usize);
    let second = hub.search("", 1, false, proxy.as_deref()).unwrap();
    assert!(!second.is_empty() && query[0].id != second[0].id);
    let file = hub
        .files("ggml-org/models", "main", false, proxy.as_deref())
        .unwrap()
        .into_iter()
        .find(|entry| entry.selection.path == "tinyllamas/stories260K.gguf")
        .unwrap();
    assert_eq!(file.size, 1_185_376);
    assert_eq!(
        file.sha256.as_deref(),
        Some("270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d")
    );
    let (_dir, root, catalogue, _, _) = fixture();
    let download = Download::default();
    download
        .start(
            hub,
            Arc::clone(&catalogue),
            &root,
            "public-test",
            file.selection,
            proxy.as_deref(),
        )
        .unwrap();
    let stop = Instant::now() + Duration::from_secs(45);
    loop {
        let progress = download.progress().unwrap();
        if progress.state == TransferState::Installed {
            assert!(progress.warning.is_none(), "{progress:?}");
            break;
        }
        assert!(
            matches!(
                progress.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ),
            "{progress:?}"
        );
        assert!(Instant::now() < stop, "{progress:?}");
        thread::sleep(Duration::from_millis(20));
    }
    let model = download.record("public-test").unwrap().unwrap();
    assert!(model.standalone);
    assert_eq!(model.sha256, file.sha256);
    assert_eq!(catalogue.records().unwrap()[0].key(), model.key());
    assert_eq!(
        scan(&root).unwrap().models[0].resolved_revision,
        model.resolved_revision
    );
    catalogue.delete(&model).unwrap();
    assert!(!model.local_path.exists());
}
