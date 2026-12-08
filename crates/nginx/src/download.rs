use super::*;
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    process::Command,
    thread,
    time::{Duration, Instant},
};
use tokio::io::AsyncWriteExt;

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const MAX_PACKAGE: u64 = 128 * 1024 * 1024;

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Release {
    version: String,
    url: String,
    #[serde(default)]
    sha256: Option<String>,
}
#[derive(Serialize, Default)]
struct Progress {
    state: &'static str,
    version: String,
    bytes: u64,
    total: Option<u64>,
    speed: f64,
    percent: Option<f64>,
    error: Option<String>,
    sha256: Option<String>,
    warning: Option<String>,
}
struct Task {
    progress: Progress,
    cancel: Option<tokio::sync::watch::Sender<bool>>,
    published: bool,
}
pub(crate) struct Transfer(Mutex<Task>);
impl Default for Transfer {
    fn default() -> Self {
        Self(Mutex::new(Task {
            progress: Progress {
                state: "idle",
                ..Default::default()
            },
            cancel: None,
            published: false,
        }))
    }
}
impl Transfer {
    pub(crate) fn snapshot(&self) -> Result<Value> {
        Ok(json!(lock(&self.0)?.progress))
    }
    pub(crate) fn cancel(&self) -> Result<Value> {
        let task = lock(&self.0)?;
        if !task.published
            && let Some(tx) = &task.cancel
        {
            tx.send_replace(true);
        }
        Ok(json!(task.progress))
    }
}
fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Into::into)
}
fn network(e: reqwest::Error) -> Error {
    Error::new("network", e)
}
fn client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .user_agent("FlyEnv-Native-PoC")
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(network)
}

fn descriptor(release: &Release) -> Result<Url> {
    if !super::scan::valid_version(&release.version) {
        return Err(Error::new("version", &release.version));
    }
    let url = Url::parse(&release.url).map_err(|e| Error::new("url", e))?;
    let ok = match url.host_str() {
        Some("github.com") => {
            url.path()
                .starts_with("/jingjingxyk/build-static-nginx/releases/download/")
                && url.path().ends_with(".tar.xz")
        }
        Some("nginx.org") => url.path() == format!("/download/nginx-{}.zip", release.version),
        _ => false,
    };
    if !ok || url.scheme() != "https" {
        return Err(Error::new(
            "source",
            format!("Unrecognized Nginx release URL {url}"),
        ));
    }
    Ok(url)
}
fn cancelled() -> Error {
    Error::new("cancelled", "Download cancelled")
}
fn ensure_active(rx: &tokio::sync::watch::Receiver<bool>) -> Result<()> {
    if *rx.borrow() {
        Err(cancelled())
    } else {
        Ok(())
    }
}
async fn metadata(client: &Client, url: &Url) -> Result<Option<String>> {
    let mut segments = url.path_segments().ok_or_else(|| Error::new("url", url))?;
    let asset = segments.next_back().ok_or_else(|| Error::new("url", url))?;
    let tag = segments.next_back().ok_or_else(|| Error::new("url", url))?;
    let api =
        format!("https://api.github.com/repos/jingjingxyk/build-static-nginx/releases/tags/{tag}");
    let meta: Value = client
        .get(api)
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?
        .json()
        .await
        .map_err(network)?;
    let assets = meta["assets"]
        .as_array()
        .ok_or_else(|| Error::new("metadata", "Release has no assets"))?;
    let item = assets
        .iter()
        .find(|a| a["name"] == asset)
        .ok_or_else(|| Error::new("metadata", "Asset missing from release"))?;
    if let Some(d) = item["digest"].as_str() {
        return d
            .strip_prefix("sha256:")
            .map(|s| Some(s.to_owned()))
            .ok_or_else(|| Error::new("checksum", "Unsupported publisher digest"));
    }
    if assets
        .iter()
        .filter_map(|a| a["name"].as_str())
        .any(|name| {
            let n = name.to_ascii_lowercase();
            n.contains("checksum")
                || n.contains("sha256")
                || n == format!("{asset}.sig")
                || n == format!("{asset}.asc")
        })
    {
        return Err(Error::new(
            "checksum",
            "Release supplies a separate integrity file; cannot verify this format",
        ));
    }
    Ok(None)
}

impl Backend {
    pub(crate) fn fetch_catalog(&self) -> Result<Value> {
        let os = match std::env::consts::OS {
            "macos" => "mac",
            "windows" => "win",
            "linux" => "linux",
            p => return Err(Error::new("platform", p)),
        };
        let arch = if os == "win" {
            "x86"
        } else {
            match std::env::consts::ARCH {
                "aarch64" | "arm" => "arm",
                "x86_64" | "x86" => "x86",
                p => return Err(Error::new("platform", p)),
            }
        };
        let raw: Value = runtime()?.block_on(async {
            client()?
                .post(CATALOG)
                .json(&json!({"app":"nginx","os":os,"arch":arch}))
                .send()
                .await
                .map_err(network)?
                .error_for_status()
                .map_err(network)?
                .json()
                .await
                .map_err(network)
        })?;
        if raw["code"] != 200 {
            return Err(Error::new("catalog", &raw["msg"]));
        }
        let releases: Vec<Release> =
            serde_json::from_value(raw["data"].clone()).map_err(|e| Error::new("catalog", e))?;
        let mut result = vec![];
        for r in &releases {
            descriptor(r)?;
            result.push(json!({"version":r.version,"url":r.url,"installed":self.packages().join(format!("nginx-{}",r.version)).join(".flyenv-install.json").is_file()}));
        }
        *lock(&self.catalog)? = releases;
        Ok(json!(result))
    }
    pub(crate) fn download(&self, version: &str) -> Result<Value> {
        let release = lock(&self.catalog)?
            .iter()
            .find(|r| r.version == version)
            .cloned()
            .ok_or_else(|| Error::new("catalog", "Refresh versions before installing"))?;
        let mut task = lock(&self.transfer.0)?;
        if task.cancel.is_some() {
            return Err(Error::new("busy", "A download is active"));
        }
        let folder = self.packages();
        let install = folder.join(format!("nginx-{version}"));
        if install.try_exists()? {
            return Err(Error::new("installed", "Destination already exists"));
        }
        let (tx, rx) = tokio::sync::watch::channel(false);
        task.cancel = Some(tx);
        task.published = false;
        task.progress = Progress {
            state: "downloading",
            version: version.to_owned(),
            ..Default::default()
        };
        let response = json!(task.progress);
        let transfer = Arc::clone(&self.transfer);
        let instance = Arc::clone(&self.instance);
        let spawned = thread::Builder::new()
            .name("nginx-download".into())
            .spawn(move || {
                let _instance = instance;
                let result = install_release(&release, &folder, &install, &transfer, rx);
                match transfer.0.lock() {
                    Ok(mut t) => {
                        match result {
                            Ok(()) => t.progress.state = "installed",
                            Err(e) => {
                                t.progress.state = if e.code == "cancelled" {
                                    "cancelled"
                                } else {
                                    "error"
                                };
                                t.progress.error = Some(e.message);
                            }
                        }
                        t.progress.speed = 0.0;
                        t.cancel = None;
                    }
                    Err(e) => eprintln!("Nginx download state: {e}"),
                }
            });
        if let Err(e) = spawned {
            task.cancel = None;
            task.progress.state = "error";
            task.progress.error = Some(e.to_string());
            return Err(e.into());
        }
        Ok(response)
    }
    pub(crate) fn uninstall(&self, version: &str) -> Result<Value> {
        let _operation = lock(&self.operations)?;
        if !super::scan::valid_version(version) {
            return Err(Error::new("version", version));
        }
        let task = lock(&self.transfer.0)?;
        if task.cancel.is_some() {
            return Err(Error::new("busy", "Wait for the current download"));
        }
        let dir = self.packages().join(format!("nginx-{version}"));
        if dir.symlink_metadata()?.file_type().is_symlink()
            || !dir.join(".flyenv-install.json").is_file()
        {
            return Err(Error::new(
                "ownership",
                "Only PoC installations can be removed",
            ));
        }
        let state = self.status()?;
        if ["starting", "running", "stopping"].contains(&state["state"].as_str().unwrap_or(""))
            && state["bin"]
                .as_str()
                .is_some_and(|b| Path::new(b).starts_with(&dir))
        {
            return Err(Error::new("running", "Stop this Nginx version first"));
        }
        // Renaming first removes the entire version from the scanner atomically.
        let trash = tempfile::Builder::new()
            .prefix(".uninstall-")
            .tempdir_in(self.packages())?;
        fs::rename(&dir, trash.path().join("package"))?;
        trash.close()?;
        Ok(json!({"removed":version}))
    }
}

fn install_release(
    release: &Release,
    folder: &Path,
    dest: &Path,
    transfer: &Transfer,
    mut rx: tokio::sync::watch::Receiver<bool>,
) -> Result<()> {
    let url = descriptor(release)?;
    let staging = tempfile::Builder::new()
        .prefix(".transfer-")
        .tempdir_in(folder)?;
    let archive = staging.path().join("download");
    let format = if url.path().ends_with(".zip") {
        super::archive::Format::Zip
    } else {
        super::archive::Format::TarXz
    };
    let runtime = runtime()?;
    let hash = runtime.block_on(async {
        let client = client()?;
        tokio::select! {
            result=stream_and_verify(&client,&url,release,&archive,transfer)=>result,
            _=rx.changed()=>Err(cancelled()),
        }
    })?;
    ensure_active(&rx)?;
    if format == super::archive::Format::Zip {
        // Windows nginx.org ZIP files are distributed with a detached PGP signature.
        let ring = std::env::var_os("FLYENV_NGINX_KEYRING").ok_or_else(|| {
            Error::new(
                "signature",
                "Set FLYENV_NGINX_KEYRING to a trusted nginx.org signing keyring",
            )
        })?;
        let signature = staging.path().join("nginx.asc");
        runtime.block_on(async {
            let bytes = client()?
                .get(format!("{url}.asc"))
                .send()
                .await
                .map_err(network)?
                .error_for_status()
                .map_err(network)?
                .bytes()
                .await
                .map_err(network)?;
            if bytes.len() > 64 * 1024 {
                return Err(Error::new("signature", "Oversized signature"));
            }
            tokio::fs::write(&signature, bytes)
                .await
                .map_err(Error::from)
        })?;
        let out = Command::new("gpgv")
            .arg("--keyring")
            .arg(ring)
            .arg(signature)
            .arg(&archive)
            .output()?;
        if !out.status.success() {
            return Err(Error::new(
                "signature",
                String::from_utf8_lossy(&out.stderr),
            ));
        }
    }
    lock(&transfer.0)?.progress.state = "installing";
    let tree = staging.path().join("tree");
    fs::create_dir(&tree)?;
    super::archive::unpack(&archive, &tree, format)?;
    ensure_active(&rx)?;
    let root = if format == super::archive::Format::Zip {
        tree.join(format!("nginx-{}", release.version))
    } else {
        tree.join("nginx")
    };
    let bin = root.join(if format == super::archive::Format::Zip {
        "nginx.exe"
    } else {
        "sbin/nginx"
    });
    if super::scan::version(&bin)? != release.version {
        return Err(Error::new(
            "version",
            "Installed binary reports a different version",
        ));
    }
    fs::write(
        root.join(".flyenv-install.json"),
        json!({"url":release.url,"version":release.version,"sha256":hash}).to_string(),
    )?;
    let mut task = lock(&transfer.0)?;
    ensure_active(&rx)?;
    if dest.try_exists()? {
        return Err(Error::new("installed", dest.display()));
    }
    fs::rename(&root, dest)?;
    task.published = true;
    drop(task);
    if let Err(error) = staging.close() {
        lock(&transfer.0)?.progress.warning = Some(format!(
            "Installed successfully; staging cleanup will retry on the next launch: {error}"
        ));
    }
    Ok(())
}

async fn stream_and_verify(
    client: &Client,
    url: &Url,
    release: &Release,
    archive: &Path,
    transfer: &Transfer,
) -> Result<String> {
    let expected = if url.host_str() == Some("github.com") {
        metadata(client, url).await?
    } else {
        None
    };
    let mut response = client
        .get(url.clone())
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    let total = response.content_length();
    let mut bytes = 0u64;
    if total.is_some_and(|n| n > MAX_PACKAGE) {
        return Err(Error::new("size", "Package exceeds download limit"));
    }
    let mut output = tokio::fs::File::create_new(archive).await?;
    let mut digest = Sha256::new();
    let mut speed = 0.0;
    let mut sample = Instant::now();
    let mut last_bytes = 0;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        bytes += chunk.len() as u64;
        if bytes > MAX_PACKAGE {
            return Err(Error::new("size", "Package exceeds download limit"));
        }
        output.write_all(&chunk).await?;
        digest.update(&chunk);
        let elapsed = sample.elapsed().as_secs_f64();
        if elapsed >= 0.2 || last_bytes == 0 {
            speed = (bytes - last_bytes) as f64 / elapsed.max(0.001);
            sample = Instant::now();
            last_bytes = bytes;
        }
        let mut task = lock(&transfer.0)?;
        task.progress.bytes = bytes;
        task.progress.total = total;
        task.progress.speed = speed;
        task.progress.percent = total
            .filter(|n| *n > 0)
            .map(|n| 100.0 * bytes as f64 / n as f64);
    }
    output.sync_all().await?;
    if bytes == 0 || total.is_some_and(|n| n != bytes) {
        return Err(Error::new("length", "Incomplete response"));
    }
    lock(&transfer.0)?.progress.state = "verifying";
    let actual = format!("{:x}", digest.finalize());
    for hash in [expected.as_deref(), release.sha256.as_deref()]
        .into_iter()
        .flatten()
    {
        if !actual.eq_ignore_ascii_case(hash) {
            return Err(Error::new(
                "checksum",
                "SHA-256 differs from publisher metadata",
            ));
        }
    }
    lock(&transfer.0)?.progress.sha256 = Some(actual.clone());
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Read, net::TcpListener};
    fn response(raw: &'static [u8], expected: Option<&str>) -> (Result<String>, Value) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = Url::parse(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut buf = [0; 8192];
            assert!(socket.read(&mut buf).unwrap() > 0);
            socket.write_all(raw).unwrap();
        });
        let temp = tempfile::tempdir().unwrap();
        let transfer = Transfer::default();
        let release = Release {
            url: url.to_string(),
            version: "1.0".into(),
            sha256: expected.map(str::to_owned),
        };
        let result = runtime().unwrap().block_on(stream_and_verify(
            &Client::new(),
            &url,
            &release,
            &temp.path().join("download"),
            &transfer,
        ));
        server.join().unwrap();
        (result, transfer.snapshot().unwrap())
    }
    #[test]
    fn unknown_length_uses_actual_bytes_without_percentage() {
        let (result,progress)=response(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n",Some("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"));
        assert!(result.is_ok());
        assert_eq!(progress["bytes"], 5);
        assert!(progress["total"].is_null());
        assert!(progress["percent"].is_null());
    }
    #[test]
    fn rejects_http_error_corruption_and_interrupted_body() {
        assert_eq!(
            response(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n", None)
                .0
                .unwrap_err()
                .code,
            "network"
        );
        assert_eq!(
            response(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello",
                Some("bad")
            )
            .0
            .unwrap_err()
            .code,
            "checksum"
        );
        assert!(
            response(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort", None)
                .0
                .is_err()
        );
    }
}
