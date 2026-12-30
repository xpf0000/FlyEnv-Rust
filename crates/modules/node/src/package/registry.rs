//! One Node package check owns these HTTP requests. Dropping the query on
//! cancellation aborts its JoinSet. Results never outlive this check's registry
//! configuration, including when the user changes .npmrc and presses Check again.
mod config;

use config::Config;
use flyenv_core::download::{read_bounded, request_io};
use flyenv_shared::{Error, Result};
use reqwest::{
    Client, StatusCode, Url,
    header::{ACCEPT, AUTHORIZATION, HeaderValue},
    redirect::Policy,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::{
    task::JoinSet,
    time::{Instant, sleep, timeout_at},
};

const CONCURRENCY: usize = 8;
const METADATA_LIMIT: usize = 16 * 1024 * 1024;
const INSTALL_METADATA: &str =
    "application/vnd.npm.install-v1+json; q=1.0, application/json; q=0.8, */*";
type RegistryData = HashMap<String, Value>;

fn cancelled() -> Error {
    Error::new("cancelled", "Package check cancelled")
}

fn network_failure() -> Error {
    // Never surface request URLs, response bodies, or registry credentials.
    Error::new(
        "network",
        "Unable to read package versions from the npm registry",
    )
}

pub(super) fn query(
    project: &Path,
    cwd: Option<&Path>,
    names: &[String],
    cancelled_flag: &AtomicBool,
    user_home: Option<&Path>,
) -> Result<RegistryData> {
    if cancelled_flag.load(Ordering::Acquire) {
        return Err(cancelled());
    }
    let config = Config::load(project, cwd, user_home)?;
    if names.is_empty() {
        return Ok(HashMap::new());
    }
    request_io(async {
        let abort = async {
            while !cancelled_flag.load(Ordering::Acquire) {
                sleep(Duration::from_millis(40)).await;
            }
        };
        tokio::select! {
            biased;
            _ = abort => Err(cancelled()),
            result = collect(&config, names, cancelled_flag) => result,
        }
    })
}

fn client(url: &Url) -> Result<Client> {
    // No redirects to a different registry or path. Avoid routing a loopback
    // registry through a system proxy.
    let builder = flyenv_core::download::client_builder()
        .user_agent("FlyEnv")
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(16));
    let builder = if config::loopback(url) {
        builder.no_proxy()
    } else {
        builder.https_only(true)
    };
    builder.build().map_err(|_| network_failure())
}

async fn collect(
    config: &Config,
    names: &[String],
    cancelled_flag: &AtomicBool,
) -> Result<RegistryData> {
    let deadline = Instant::now() + Duration::from_secs(90);
    let mut seen = HashSet::new();
    let mut queue = names.iter().filter(|s| seen.insert(s.as_str()));
    let mut results = HashMap::new();
    let mut clients = HashMap::new();
    let mut pending = JoinSet::new();
    let mut failure = None;
    loop {
        if cancelled_flag.load(Ordering::Acquire) {
            return Err(cancelled());
        }
        while pending.len() < CONCURRENCY {
            let Some(name) = queue.next() else { break };
            let (url, auth) = match config.endpoint(name) {
                Ok(endpoint) => endpoint,
                Err(err) => {
                    failure = Some(err);
                    continue;
                }
            };
            let local = config::loopback(&url);
            let http = match clients.entry(local) {
                std::collections::hash_map::Entry::Vacant(slot) => slot.insert(client(&url)?),
                std::collections::hash_map::Entry::Occupied(slot) => slot.into_mut(),
            }
            .clone();
            let name = name.clone();
            pending.spawn(async move { (name, fetch(&http, &url, auth).await) });
        }
        let done = match timeout_at(deadline, pending.join_next()).await {
            Ok(Some(done)) => done,
            Ok(None) => break,
            Err(_) => {
                failure = Some(network_failure());
                break;
            }
        };
        let (name, outcome) = done.map_err(|_| network_failure())?;
        match outcome {
            Ok(Some(data)) => {
                results.insert(name, data);
            }
            Ok(None) => {} // E404 only, as in npm-check-updates
            Err(error) => failure = Some(error),
        }
    }
    if results.is_empty()
        && let Some(error) = failure
    {
        return Err(error);
    }
    Ok(results)
}

async fn fetch(http: &Client, url: &Url, auth: Option<HeaderValue>) -> Result<Option<Value>> {
    // npm-check-updates retries three times. Each 404 on the abbreviated
    // document first falls back to full metadata for older registries.
    for attempt in 0..4 {
        if attempt > 0 {
            sleep(Duration::from_millis(100 << attempt)).await;
        }
        for accept in [INSTALL_METADATA, "application/json"] {
            let mut request = http.get(url.clone()).header(ACCEPT, accept);
            if let Some(value) = &auth {
                request = request.header(AUTHORIZATION, value);
            }
            let Ok(response) = request.send().await else {
                break;
            };
            let status = response.status();
            if status == StatusCode::NOT_FOUND {
                if attempt == 3 && accept == "application/json" {
                    return Ok(None);
                }
                continue;
            }
            if status.is_server_error() || status == StatusCode::REQUEST_TIMEOUT {
                break;
            }
            if !status.is_success() {
                return Err(network_failure());
            }
            let bytes = read_bounded(response, METADATA_LIMIT, network_failure())
                .await
                .map_err(|_| network_failure())?;
            return compact(&bytes).map(Some);
        }
    }
    Err(network_failure())
}

// Retain only the fields npm-check-updates uses for its default target. Avoid
// parsing every version's dependency tree, scripts, tarball URLs and README into
// a long-lived serde_json::Value.
#[derive(Deserialize)]
struct Packument {
    #[serde(rename = "dist-tags", default)]
    tags: Tags,
    versions: Option<HashMap<String, Release>>,
}

#[derive(Deserialize, Default)]
struct Tags {
    latest: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    version: Option<String>,
}

fn compact(bytes: &[u8]) -> Result<Value> {
    let data: Packument = serde_json::from_slice(bytes).map_err(|_| network_failure())?;
    if data.tags.latest.is_none() && data.versions.is_none() {
        return Err(network_failure());
    }
    let mut doc = json!({"dist-tags": {"latest": data.tags.latest}});
    if let Some(releases) = data.versions {
        doc["versions"] = Value::Object(
            releases
                .into_iter()
                .map(|(name, release)| {
                    let value = match release.version {
                        Some(version) if version != name => json!({"version": version}),
                        _ => Value::Null,
                    };
                    (name, value)
                })
                .collect(),
        );
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{BufRead, BufReader, Read, Write},
        net::{TcpListener, TcpStream},
        sync::Arc,
        thread,
    };

    #[test]
    fn keep_only_the_lookup_fields_including_version_mismatches() {
        let doc = compact(br#"{"dist-tags":{"latest":"1.2.3"},"versions":{"1.2.3":{"scripts":{"hidden":"foo"}},"1.2.2":{"deprecated":"old"},"9.0.0":{"version":"8.0.0"}}}"#).unwrap();
        assert_eq!(
            doc,
            json!({"dist-tags":{"latest":"1.2.3"},"versions":{"1.2.3":null,"1.2.2":null,"9.0.0":{"version":"8.0.0"}}})
        );
        assert_eq!(
            compact(br#"{"dist-tags":{"latest":"1.0.0"}}"#).unwrap()["dist-tags"]["latest"],
            "1.0.0"
        );
        assert!(compact(br#"{"error":"forbidden"}"#).is_err());
    }

    fn project() -> (tempfile::TempDir, std::path::PathBuf, TcpListener) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::write(
            root.join(".npmrc"),
            format!("registry=http://{}/project", listener.local_addr().unwrap()),
        )
        .unwrap();
        (tmp, root, listener)
    }

    fn request(socket: &TcpStream) -> String {
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        BufReader::new(socket)
            .lines()
            .map_while(|s| s.ok().filter(|s| !s.is_empty()))
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase()
    }
    fn respond(mut socket: TcpStream, status: &str, data: &str) {
        write!(socket, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{data}",data.len()).unwrap();
    }

    #[test]
    fn unavailable_default_registry_cannot_discard_an_independent_scope() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let config = Config::isolated(&format!(
            "@org:registry=http://{}/private/",
            listener.local_addr().unwrap()
        ))
        .unwrap();
        let responder = thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            assert!(request(&s).starts_with("get /private/%40org%2fok "));
            respond(s, "200 OK", r#"{"dist-tags":{"latest":"2.3.4"}}"#);
        });
        let mut names: Vec<_> = (0..9).map(|i| format!("unavailable-{i}")).collect();
        names.push("@org/ok".into());
        let got = request_io(collect(&config, &names, &AtomicBool::new(false))).unwrap();
        responder.join().unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got["@org/ok"]["dist-tags"]["latest"], "2.3.4");
    }

    #[test]
    fn metadata_fallback_and_partial_results_do_not_persist_across_checks() {
        let (_tmp, root, listener) = project();
        let worker = thread::spawn(move || {
            for round in 0..4 {
                let (stream, _) = listener.accept().unwrap();
                let req = request(&stream);
                assert!(!req.contains("authorization:"));
                if round == 3 {
                    assert!(req.starts_with("get /project/pkg "));
                    respond(stream, "200 OK", r#"{"dist-tags":{"latest":"2.1.0"}}"#);
                } else if req.starts_with("get /project/missing ") {
                    respond(stream, "403 Forbidden", "{}");
                } else if req.starts_with("get /project/pkg ") && req.contains("install-v1") {
                    respond(stream, "404 Not Found", "{}");
                } else {
                    assert!(req.starts_with("get /project/pkg "));
                    assert!(req.contains("accept: application/json"));
                    respond(stream, "200 OK", r#"{"dist-tags":{"latest":"1.1.1"}}"#);
                }
            }
        });
        let cancel = AtomicBool::new(false);
        let first = query(
            &root,
            None,
            &["pkg".into(), "missing".into(), "pkg".into()],
            &cancel,
            None,
        )
        .unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first["pkg"]["dist-tags"]["latest"], "1.1.1");
        let second = query(&root, None, &["pkg".into()], &cancel, None).unwrap();
        assert_eq!(second["pkg"]["dist-tags"]["latest"], "2.1.0");
        worker.join().unwrap();
    }

    #[test]
    fn cancelling_a_check_drops_active_io_without_starting_queued_requests() {
        let (_tmp, root, listener) = project();
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&cancel);
        let worker = thread::spawn(move || {
            let mut streams = Vec::new();
            for _ in 0..CONCURRENCY {
                let (stream, _) = listener.accept().unwrap();
                assert!(request(&stream).starts_with("get /project/"));
                streams.push(stream);
            }
            signal.store(true, Ordering::Release);
            (listener, streams)
        });
        let names = (0..12).map(|n| format!("pkg-{n}")).collect::<Vec<_>>();
        let err = query(&root, None, &names, &cancel, None).unwrap_err();
        assert_eq!(err.code, "cancelled");
        let (listener, streams) = worker.join().unwrap();
        listener.set_nonblocking(true).unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        for mut stream in streams {
            assert_eq!(stream.read(&mut [0u8; 1]).unwrap(), 0);
        }
    }

    #[test]
    fn missing_packages_are_empty_only_after_the_original_retry_sequence() {
        let (_tmp, root, listener) = project();
        let worker = thread::spawn(move || {
            for attempt in 0..8 {
                let (stream, _) = listener.accept().unwrap();
                let req = request(&stream);
                assert_eq!(req.contains("install-v1"), attempt % 2 == 0);
                respond(stream, "404 Not Found", "{}");
            }
        });
        let names = ["pkg".to_owned()];
        assert!(
            query(&root, None, &names, &AtomicBool::new(false), None)
                .unwrap()
                .is_empty()
        );
        worker.join().unwrap();
    }
}
