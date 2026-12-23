//! PH08–11 via AppContext. Only the child sees the registry override and synthetic identity.
mod frp_flow;
mod kafka_flow;
#[cfg(target_arch = "aarch64")]
mod llama_flow;
mod mcp_flow;
mod ntp_flow;
mod opensearch_flow;
mod shortcut_flow;
use super::{Authority, verify};
use crate::AppContext;
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener},
    path::Path,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const PROOF: &str = include_str!("../../tests/fixtures/license/synthetic-code.txt");
const ID: &str = "demo.market";
const CHILD: &str = "FLYENV_TEST_MARKET_CHILD";

fn serve(listener: TcpListener, base: &Path, done: &AtomicBool) -> io::Result<()> {
    listener.set_nonblocking(true)?;
    while !done.load(Ordering::Acquire) {
        let mut stream = match listener.accept() {
            Ok((client, _)) => client,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(4));
                continue;
            }
            Err(e) => return Err(e),
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut lines = BufReader::new((&stream).take(16 * 1024)).lines();
        let line = lines.next().transpose()?.unwrap_or_default();
        for header in lines {
            if header?.is_empty() {
                break;
            }
        }
        fs::write(base.join("requested"), &line)?;
        let (status, body) = match line.split_whitespace().nth(1) {
            Some("/registry.json") => ("200 OK", fs::read(base.join("registry.json"))?),
            Some("/demo.flyenv-plugin") => {
                fs::write(base.join("package-requested"), "")?;
                ("200 OK", fs::read(base.join("demo.flyenv-plugin"))?)
            }
            Some("/broken") => {
                fs::write(base.join("broken-requested"), "")?;
                ("503 Unavailable", vec![])
            }
            _ => ("404 Not Found", vec![]),
        };
        write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )?;
        stream.write_all(&body)?;
    }
    Ok(())
}

#[test]
fn marketplace_install_reinstall_upgrade_and_uninstall() -> Result<()> {
    if let Some(addr) = env::var_os(CHILD) {
        let addr = addr.to_str().unwrap().parse::<SocketAddr>().unwrap();
        assert!(addr.ip().is_loopback());
        let base = env::current_dir()?;
        let url = format!("http://{addr}");
        assert_eq!(
            env::var("FLYENV_PLUGIN_REGISTRY_URL").unwrap(),
            format!("{url}/registry.json")
        );
        assert_eq!(env::var_os("HOME").unwrap(), base.join("home").as_os_str());
        assert_eq!(
            env::var_os("FLYENV_POC_HOME").unwrap(),
            base.join("data").as_os_str()
        );
        assert_eq!(fs::read_to_string(base.join("isolated"))?, url);
        fs::create_dir(base.join("data"))?;
        #[cfg(target_arch = "aarch64")]
        if base.join("llama-package").is_file() {
            llama_flow::verify(&base, &url)?;
            fs::write(base.join("completed"), "")?;
            return Ok(());
        }
        if base.join("opensearch-package").is_file() {
            opensearch_flow::verify(&base, &url)?;
        } else if base.join("frpc-package").is_file() {
            frp_flow::verify(&base, &url)?;
        } else if base.join("kafka-package").is_file() {
            kafka_flow::verify(&base, &url)?;
        } else if base.join("ntp-package").is_file() {
            ntp_flow::verify(&base, &url)?;
        } else if base.join("memory-package").is_file() {
            memory_flow(&base, &url)?;
        } else if base.join("shortcuts-package").is_file() {
            shortcut_flow::verify(&base, &url)?;
        } else {
            flow(&base, &url)?;
        }
        fs::write(base.join("completed"), "")?;
        return Ok(());
    }
    isolated(None, None, None)
}
#[test]
#[ignore = "Requires the pinned macOS official ai-memory archive and native worker"]
fn approved_memory_package_and_host_lifecycle() -> Result<()> {
    let package = env::var_os("FLYENV_TEST_MEMORY_ARCHIVE").expect("pinned archive");
    isolated(Some(Path::new(&package)), None, None)
}
#[test]
#[ignore = "Requires the pinned macOS official command-shortcuts archive"]
fn approved_shortcuts_package_and_host_lifecycle() -> Result<()> {
    let package = env::var_os("FLYENV_TEST_SHORTCUTS_ARCHIVE").expect("pinned archive");
    isolated(None, Some(Path::new(&package)), None)
}
#[test]
#[ignore = "Requires the official NTP Server archive and network for the macOS release"]
fn approved_ntp_package_and_host_lifecycle() -> Result<()> {
    let package = env::var_os("FLYENV_TEST_NTP_ARCHIVE").expect("pinned archive");
    isolated(None, None, Some(Path::new(&package)))
}
fn isolated(package: Option<&Path>, shortcuts: Option<&Path>, ntp: Option<&Path>) -> Result<()> {
    sandbox(package, shortcuts, ntp, None, None, None, None)
}
#[test]
#[ignore = "Requires the pinned Kafka archive and a verified Kafka binary directory with Java 17+"]
fn approved_kafka_package_and_host_lifecycle() -> Result<()> {
    let package = env::var_os("FLYENV_TEST_KAFKA_ARCHIVE").expect("pinned archive");
    sandbox(
        None,
        None,
        None,
        Some(Path::new(&package)),
        None,
        None,
        None,
    )
}
#[test]
#[ignore = "Requires pinned frpc and frps plugins and the private official binary pair"]
fn approved_frp_package_and_host_lifecycle() -> Result<()> {
    let dir = env::var_os("FLYENV_TEST_FRP_PLUGINS").expect("pinned plugins");
    sandbox(None, None, None, None, Some(Path::new(&dir)), None, None)
}
#[cfg(test)]
fn sandbox(
    package: Option<&Path>,
    shortcuts: Option<&Path>,
    ntp: Option<&Path>,
    kafka: Option<&Path>,
    frp: Option<&Path>,
    opensearch: Option<&Path>,
    llama: Option<&Path>,
) -> Result<()> {
    let tmp = tempfile::Builder::new()
        .prefix(if kafka.is_some() {
            "测试 Kafka "
        } else {
            ".tmp"
        })
        .tempdir()?;
    let base = tmp.path().canonicalize()?;
    let home = base.join("home");
    fs::create_dir(&home)?;
    fs::create_dir(base.join("tmp"))?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let addr = listener.local_addr()?;
    fs::write(base.join("isolated"), format!("http://{addr}"))?;
    let mut child = if let Some(file) = opensearch {
        opensearch_flow::child(&base, file)?
    } else {
        Command::new(env::current_exe()?)
    };
    child
        .current_dir(&base)
        .env_clear()
        .env("HOME", &home)
        .env("CFFIXED_USER_HOME", &home)
        .env("TMPDIR", base.join("tmp"))
        .env("PATH", "/usr/bin:/bin")
        .env("NO_PROXY", "*")
        .env("FLYENV_POC_HOME", base.join("data"))
        .env(
            "FLYENV_PLUGIN_REGISTRY_URL",
            format!("http://{addr}/registry.json"),
        )
        .env(CHILD, addr.to_string())
        .args([
            "--exact",
            "licensing::market_flow::marketplace_install_reinstall_upgrade_and_uninstall",
            "--nocapture",
        ]);
    if opensearch.is_some() {
        child.env(
            "PATH",
            env::join_paths([base.join("guard"), "/usr/bin".into(), "/bin".into()]).unwrap(),
        );
    }
    if let Some(dir) = frp {
        for (id, version) in [("frpc", "0.4.9"), ("frps", "0.3.1")] {
            fs::copy(
                dir.join(format!("{id}-{version}.flyenv-plugin")),
                base.join(format!("{id}-package")),
            )?;
        }
        child.env(
            "FLYENV_TEST_FRP_ROOT",
            env::var_os("FLYENV_TEST_FRP_ROOT").expect("verified private archive directory"),
        );
    }
    if let Some(file) = kafka {
        fs::copy(file, base.join("kafka-package"))?;
        child.env(
            "FLYENV_TEST_KAFKA_BIN",
            env::var_os("FLYENV_TEST_KAFKA_BIN").expect("Kafka launcher"),
        );
        child.env("LANG", "en_US.UTF-8");
    }
    if let Some(file) = ntp {
        fs::copy(file, base.join("ntp-package"))?;
        child.env("NO_PROXY", "127.0.0.1,localhost,::1");
        for name in ["HTTPS_PROXY", "HTTP_PROXY"] {
            if let Some(value) = env::var_os(name) {
                child.env(name, value);
            }
        }
    }
    if let Some(file) = shortcuts {
        fs::copy(file, base.join("shortcuts-package"))?;
    }
    if let Some(file) = llama {
        fs::copy(file, base.join("llama-package"))?;
    }
    if let Some(package) = package {
        fs::copy(package, base.join("memory-package"))?;
        child.env(
            "FLYENV_PLUGIN_WORKER_BIN",
            env::var_os("FLYENV_TEST_WORKER_BIN").expect("native worker"),
        );
    }
    let done = AtomicBool::new(false);
    thread::scope(|scope| -> Result<()> {
        let server = scope.spawn(|| serve(listener, &base, &done));
        let result = child.status();
        done.store(true, Ordering::Release);
        server.join().unwrap()?;
        assert!(result?.success());
        assert!(base.join("completed").is_file(), "child did not run");
        Ok(())
    })
}

fn open(root: &Path) -> Result<AppContext> {
    let authority =
        Authority::with_verifier(root, || Some("test-machine-only".into()), verify::synthetic);
    AppContext::open_with_license(root.into(), Arc::new(authority))
}

fn call(app: &AppContext, route: &str, body: Value) -> Result<Value> {
    let response = app.request(route, &body.to_string())?;
    serde_json::from_str(&response).map_err(|err| Error::new("json", err))
}

#[cfg(test)]
fn confirmed(version: &str) -> Result<Value> {
    let catalog: Value = serde_json::from_slice(&fs::read("registry.json")?).unwrap();
    let row = &catalog["plugins"][0];
    Ok(
        json!({"id":ID,"version":version,"source":"official","apiVersion":row["apiVersion"],
        "artifactUrl":row["artifact"]["url"],"sha256":row["artifact"]["sha256"]}),
    )
}
fn install(app: &AppContext, version: &str) -> Result<Value> {
    call(app, "plugins.install", confirmed(version)?)
}

fn package(version: &str, flag: &str, revision: &str) -> Result<Vec<u8>> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join(ID).join(version);
    fs::create_dir_all(root.join("render"))?;
    let manifest = json!({"apiVersion":1,"id":ID,"name":"Demo","author":{"name":"demo"},"version":version,
        "module":{"typeFlag":flag,"platform":["macOS"]},"entry":{"render":"render/index.mjs"}});
    fs::write(root.join("plugin.json"), manifest.to_string())?;
    fs::write(root.join("render/index.mjs"), "")?;
    fs::write(root.join("revision.txt"), revision)?;
    let packed = Command::new("/usr/bin/tar")
        .current_dir(tmp.path())
        .env_clear()
        .env("LC_ALL", "en_US.UTF-8")
        .env("COPYFILE_DISABLE", "1")
        .args(["--format", "7zip", "-cf", "-", ID])
        .output()?;
    assert!(
        packed.status.success(),
        "{}",
        String::from_utf8_lossy(&packed.stderr)
    );
    Ok(packed.stdout)
}

fn publish(base: &Path, url: &str, version: &str, bytes: &[u8]) -> Result<()> {
    let digest = format!("{:x}", Sha256::digest(bytes));
    let catalog = json!({"plugins":[{"id":ID,"name":"Demo","apiVersion":1,"version":version,
        "artifact":{"url":format!("{url}/demo.flyenv-plugin"),"sha256":digest}}]});
    fs::write(base.join("demo.flyenv-plugin"), bytes)?;
    fs::write(base.join("registry.json"), catalog.to_string())?;
    Ok(())
}

#[cfg(test)]
fn check(app: &AppContext, modules: &Value, version: &str, enabled: bool) -> Result<()> {
    let installed = call(app, "plugins.installed", json!({}))?;
    assert_eq!(installed.as_array().unwrap().len(), 1);
    let row = &installed[0];
    assert_eq!(row["id"], ID);
    assert_eq!(row["version"], version);
    assert_eq!(row["enabled"], enabled);
    assert_eq!(row["official"], true);
    let catalog = call(app, "plugins.catalog", json!({}))?;
    let rows = catalog["items"].as_array().unwrap();
    assert!(rows.iter().all(|item| item["executable"] == false));
    let active = rows.iter().find(|item| item["version"] == version).unwrap();
    assert_eq!(active["eligibility"], "metadataVerified");
    assert_eq!(active["enabledPreference"], enabled);
    assert_eq!(&call(app, "application.modules", json!({}))?, modules);
    Ok(())
}

#[cfg(test)]
fn flow(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let dir = root.join("plugins").join(ID);
    let first = dir.join("1.0.0");
    let second = dir.join("2.0.0");
    let app = open(&root)?;
    let modules = call(&app, "application.modules", json!({}))?;
    let original = package("1.0.0", "demoMarket", "original")?;
    publish(base, url, "1.0.0", &original)?;
    assert_eq!(call(&app, "settings.licenseStatus", json!({}))?, "inactive");
    assert_eq!(install(&app, "1.0.0").unwrap_err().code, "license");
    assert!(!base.join("requested").exists());
    assert!(!root.join("plugins.json").exists());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    let broken = format!("{url}/broken");
    assert_eq!(
        call(&app, "plugins.addSource", json!({"url":broken}))?,
        json!([broken])
    );
    assert_eq!(call(&app, "plugins.sources", json!({}))?, json!([broken]));
    let market = call(&app, "plugins.market", json!({}))?;
    assert!(base.join("broken-requested").is_file());
    assert_eq!(market.as_array().unwrap().len(), 1);
    assert_eq!(market[0]["id"], ID);
    assert_eq!(market[0]["official"], true);
    assert_eq!(market[0]["installed"], "");
    assert_eq!(
        call(&app, "plugins.removeSource", json!({"url":broken}))?,
        json!([])
    );

    let state = root.join("plugins.json");
    let empty = fs::read(&state)?;
    for (field, value) in [
        ("sha256", json!("")),
        ("sha256", json!("a".repeat(64))),
        ("apiVersion", json!(2)),
        ("artifactUrl", json!(format!("{url}/old"))),
    ] {
        let mut body = confirmed("1.0.0")?;
        body[field] = value;
        assert_eq!(
            call(&app, "plugins.install", body).unwrap_err().code,
            "plugin_identity"
        );
        assert!(!base.join("package-requested").exists());
    }
    fs::write(base.join("demo.flyenv-plugin"), "corrupt")?;
    assert_eq!(install(&app, "1.0.0").unwrap_err().code, "checksum");
    publish(base, url, "1.0.0", b"not 7zip")?;
    assert_eq!(install(&app, "1.0.0").unwrap_err().code, "pluginArchive");
    publish(base, url, "2.0.0", &original)?;
    assert_eq!(install(&app, "2.0.0").unwrap_err().code, "plugin_identity");
    assert_eq!(fs::read(&state)?, empty);
    assert!(!dir.exists());
    assert!(!root.join(".plugin-install-secret").exists());

    publish(base, url, "1.0.0", &original)?;
    assert_eq!(install(&app, "1.0.0")?, true);
    check(&app, &modules, "1.0.0", true)?;
    assert_eq!(fs::metadata(first.join("render/index.mjs"))?.len(), 0);
    assert_eq!(
        call(&app, "plugins.toggle", json!({"id":ID,"enabled":false}))?,
        true
    );
    check(&app, &modules, "1.0.0", false)?;
    let previous = fs::read(&state)?;
    // A reserved module passes extraction but must fail the post-move catalog scan.
    publish(
        base,
        url,
        "1.0.0",
        &package("1.0.0", "application", "invalid")?,
    )?;
    assert_eq!(install(&app, "1.0.0").unwrap_err().code, "plugin_identity");
    assert_eq!(fs::read(&state)?, previous);
    assert_eq!(fs::read_to_string(first.join("revision.txt"))?, "original");
    check(&app, &modules, "1.0.0", false)?;
    publish(
        base,
        url,
        "1.0.0",
        &package("1.0.0", "demoMarket", "replacement")?,
    )?;
    assert_eq!(install(&app, "1.0.0")?, true);
    assert_eq!(
        fs::read_to_string(first.join("revision.txt"))?,
        "replacement"
    );
    check(&app, &modules, "1.0.0", false)?;
    publish(
        base,
        url,
        "2.0.0",
        &package("2.0.0", "demoMarket", "upgrade")?,
    )?;
    let upgrades = call(&app, "plugins.market", json!({}))?;
    assert_eq!(upgrades[0]["installed"], "1.0.0");
    assert_eq!(upgrades[0]["version"], "2.0.0");
    assert_eq!(install(&app, "2.0.0")?, true);
    check(&app, &modules, "2.0.0", false)?;
    assert_eq!(
        fs::read_to_string(first.join("revision.txt"))?,
        "replacement"
    );
    assert_eq!(fs::read_to_string(second.join("revision.txt"))?, "upgrade");
    app.shutdown()?;
    drop(app);

    let app = open(&root)?;
    check(&app, &modules, "2.0.0", false)?;
    assert_eq!(
        call(&app, "plugins.toggle", json!({"id":ID,"enabled":true}))?,
        true
    );
    check(&app, &modules, "2.0.0", true)?;
    let data = root.join("plugin-data").join(ID);
    fs::create_dir_all(&data)?;
    fs::write(data.join("notes"), "user")?;
    fs::write(dir.join("notes"), "sibling")?;
    assert_eq!(call(&app, "plugins.uninstall", json!({"id":ID}))?, true);
    assert!(!first.exists() && !second.exists());
    assert_eq!(fs::read_to_string(data.join("notes"))?, "user");
    assert_eq!(fs::read_to_string(dir.join("notes"))?, "sibling");
    assert_eq!(call(&app, "plugins.installed", json!({}))?, json!([]));
    let records: Value = serde_json::from_slice(&fs::read(&state)?).unwrap();
    assert!(!records["plugins"].as_object().unwrap().contains_key(ID));
    for entry in fs::read_dir(&root)? {
        let name = entry?.file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.starts_with(".plugin-stage-") && !name.starts_with(".plugins-"),
            "{name}"
        );
    }
    app.shutdown()
}

#[cfg(test)]
fn memory_flow(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let app = open(&root)?;
    let package = fs::read(base.join("memory-package"))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    let artifact = format!("{url}/demo.flyenv-plugin");
    let catalog = json!({"plugins":[{"id":"ai-memory","name":"AI Memory","apiVersion":2,"version":"0.1.5",
        "artifact":{"url":artifact,"sha256":digest}}]});
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"), catalog.to_string())?;
    let request = json!({"id":"ai-memory","version":"0.1.5","apiVersion":2,"source":"official","sha256":digest,"artifactUrl":artifact});
    let read = |app: &AppContext| {
        call(
            app,
            "plugins.memory",
            json!({"method":"search","args":[{"scope":"global"}]}),
        )
    };
    assert!(read(&app).is_err());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    assert_eq!(call(&app, "plugins.install", request.clone())?, true);
    assert!(!root.join("plugin-data").exists());
    assert_eq!(
        call(&app, "plugins.catalog", json!({}))?["items"][0]["executable"],
        true
    );
    let sample: Value = serde_json::from_str(include_str!(
        "../../../plugin-worker/src/memory/record/original.json"
    ))
    .unwrap();
    let stored = call(
        &app,
        "plugins.memory",
        json!({"method":"store","args":[sample["draft"]]}),
    )?;
    assert_eq!(stored["data"]["id"], sample["update"]["id"]);
    assert_eq!(read(&app)?["data"]["results"].as_array().unwrap().len(), 1);
    let toggle = |enabled| {
        call(
            &app,
            "plugins.toggle",
            json!({"id":"ai-memory","enabled":enabled}),
        )
    };
    assert_eq!(toggle(false)?, true);
    assert!(read(&app).is_err());
    assert_eq!(toggle(true)?, true);
    assert_eq!(
        read(&app)?["data"]["results"][0]["id"],
        stored["data"]["id"]
    );
    assert_eq!(call(&app, "plugins.install", request)?, true);
    assert_eq!(
        read(&app)?["data"]["results"][0]["id"],
        stored["data"]["id"]
    );
    app.shutdown()?;
    drop(app);
    let app = open(&root)?;
    assert_eq!(
        read(&app)?["data"]["results"][0]["id"],
        stored["data"]["id"]
    );
    mcp_flow::verify(&app, &root, &sample)?;
    let manifest = root.join("plugins/ai-memory/0.1.5/plugin.json");
    let raw = fs::read_to_string(&manifest)?;
    fs::write(&manifest, format!("{raw} "))?;
    assert!(read(&app).is_err());
    fs::write(&manifest, raw)?;
    assert_eq!(
        call(&app, "plugins.uninstall", json!({"id":"ai-memory"}))?,
        true
    );
    assert!(read(&app).is_err());
    assert!(root.join("plugin-data/ai-memory/global/records").is_dir());
    app.shutdown()
}
