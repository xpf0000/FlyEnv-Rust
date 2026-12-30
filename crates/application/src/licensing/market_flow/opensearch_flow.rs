//! Real local packages only. The temporary install shares engine code, never
//! the keg's config, extensions, plugins, logs or data directories.
use super::*;
use std::{
    net::TcpStream,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};

const KEY: &str = "opensearch";
const ENGINE: &str = "/opt/homebrew/Cellar/opensearch/3.9.0";
const DASH: &str = "/opt/homebrew/Cellar/opensearch-dashboards/3.9.0";
const NODE: &str = "/opt/homebrew/opt/node@22/bin/node";

#[test]
#[ignore = "Pinned OpenSearch plugin, existing Homebrew OpenSearch + Dashboards 3.9.0, Java 25 and Node 22 on macOS"]
fn approved_opensearch_package_and_host_lifecycle() -> Result<()> {
    let archive = env::var_os("FLYENV_TEST_OPENSEARCH_ARCHIVE").expect("pinned archive");
    sandbox(
        None,
        None,
        None,
        None,
        None,
        Some(Path::new(&archive)),
        None,
    )
}

fn script(path: &Path, body: &str) -> Result<()> {
    fs::write(path, format!("#!/bin/sh\nset -eu\n{body}\n"))?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[cfg(test)]
pub(super) fn child(base: &Path, file: &Path) -> Result<Command> {
    let dash = Path::new(DASH);
    assert_eq!(dash.canonicalize()?, dash);
    for executable in [
        "/opt/homebrew/bin/brew",
        "/opt/homebrew/opt/openjdk@25/bin/java",
        NODE,
    ] {
        assert!(Path::new(executable).is_file(), "missing {executable}");
    }
    assert!(Path::new(ENGINE).join("bin/opensearch").is_file());
    assert!(dash.join("src/cli/dist.js").is_file());
    assert!(fs::read_to_string(dash.join("bin/use_node"))?.contains(NODE));
    assert!(!dash.join("plugins/securityDashboards").try_exists()?);
    let manifest: Value = serde_json::from_slice(&fs::read(dash.join("package.json"))?).unwrap();
    assert_eq!(manifest["version"], "3.9.0");
    let package = fs::read(file)?;
    assert_eq!(
        format!("{:x}", Sha256::digest(&package)),
        "55530ebe6967a2b15fab50d15d7cfb3fa7afde76f461212c345d6eee370dbc45"
    );
    fs::write(base.join("opensearch-package"), package)?;
    fs::create_dir(base.join("guard"))?;
    // An isolated Dashboards keg can exercise the same use_node check when
    // the system Node installation is unavailable. Never relink Homebrew.
    if let Some(node) = env::var_os("FLYENV_TEST_OPENSEARCH_NODE22") {
        let copy = base.join("Cellar/opensearch-dashboards/3.9.0");
        fs::create_dir_all(copy.join("bin"))?;
        for name in ["config", "data", "plugins"] {
            fs::create_dir(copy.join(name))?;
        }
        fs::copy(dash.join("package.json"), copy.join("package.json"))?;
        symlink(dash.join("node_modules"), copy.join("node_modules"))?;
        assert!(
            Command::new("/bin/cp")
                .arg("-cR")
                .arg(dash.join("src"))
                .arg(copy.join("src"))
                .status()?
                .success()
        );
        let runtime = copy.join("bin/node");
        fs::copy(node, &runtime)?;
        fs::write(
            copy.join("bin/use_node"),
            format!("NODE=\"{}\"\n", runtime.display()),
        )?;
    }
    // catalog::locate selects PATH first. Fail closed even if the keg disappears
    // after preflight, before prepare/open revalidates the package.
    // Discovery asks both questions. A partial manager snapshot expires
    // after two seconds and invalidates an in-flight import on a cold JVM.
    script(
        &base.join("guard/brew"),
        r#"[ "$#" = 1 ] || exit 64
if [ "$1" = --prefix ]; then
  if [ -d "$PWD/Cellar" ]; then echo "$PWD"; else echo /opt/homebrew; fi
  exit 0
fi
[ "$1" = --cellar ] || exit 64
if [ -d "$PWD/Cellar" ]; then echo "$PWD/Cellar"; exit 0; fi
exec /opt/homebrew/bin/brew --cellar"#,
    )?;
    let mut command = Command::new("/usr/bin/sandbox-exec");
    command
        .arg("-D")
        .arg(format!("STAGE={}", base.display()))
        .args([
            "-p",
            r#"(version 1)
(allow default)
(deny file-write*)
(allow file-write* (subpath (param "STAGE")) (literal "/dev/null") (literal "/dev/tty"))
(deny network-outbound (remote ip "*:*"))
(allow network-outbound (remote ip "localhost:*"))"#,
        ])
        .arg(env::current_exe()?);
    Ok(command)
}

fn install(dir: &Path, http: u16, transport: u16) -> Result<PathBuf> {
    let home = dir.join("libexec");
    fs::create_dir_all(dir.join("bin"))?;
    fs::create_dir(&home)?;
    for name in ["agent", "bin", "lib", "modules"] {
        let path = Path::new(ENGINE).join("libexec").join(name);
        assert!(path.is_dir());
        symlink(path, home.join(name))?;
    }
    for name in ["extensions", "plugins", "logs", "data", "config"] {
        fs::create_dir(home.join(name))?;
    }
    let bin = dir.join("bin/opensearch");
    script(&bin, &format!(r#"exec "{ENGINE}/bin/opensearch" "$@""#))?;
    let config = home.join("config");
    fs::write(
        config.join("opensearch.yml"),
        format!(
            "cluster.name: flyenv-live\nnode.name: private\ndiscovery.type: single-node\nnetwork.host: 127.0.0.1\nhttp.port: {http}\ntransport.port: {transport}\npath.logs: logs\npath.data: data\n"
        ),
    )?;
    fs::write(
        config.join("jvm.options"),
        r#"-Xms512m
-Xmx512m
-XX:ActiveProcessorCount=2
-Djava.io.tmpdir=${OPENSEARCH_TMPDIR}
--add-modules=jdk.incubator.vector
-javaagent:agent/opensearch-agent.jar
--add-opens=java.base/java.nio=ALL-UNNAMED
"#,
    )?;
    fs::write(
        config.join("log4j2.properties"),
        r#"appender.file.type = File
appender.file.name = file
appender.file.fileName = ${sys:opensearch.logs.base_path}/flyenv-live.log
appender.file.layout.type = PatternLayout
appender.file.layout.pattern = [%c] [private] %m%n
rootLogger.level = info
rootLogger.appenderRef.file.ref = file
"#,
    )?;
    Ok(bin)
}

#[cfg(test)]
fn restore_preferences(app: &AppContext, base: &Path, dir: &Path, bin: &Path) -> Result<()> {
    // The desktop reader and the explicit backup importer have independent
    // directory policies. Exercise the latter through the enabled plugin.
    let config = base.join("user.json");
    let notes = base.join("notes.json");
    let key = json!([KEY, "3.9.0", bin, dir]).to_string();
    let data = json!({
        "setup":{(KEY):{"dirs":[dir]}},
        "server":{(KEY):{"current":{"bin":bin,"path":dir,"version":"3.9.0"}}}
    });
    fs::write(&config, data.to_string())?;
    fs::write(
        &notes,
        json!({"format":"flyenv-installed-version-notes","version":1,
               "notes":{(key.clone()):"Homebrew wrapper"}})
        .to_string(),
    )?;
    let args = json!({"preferences":config,"notes":notes});
    let preview = call(app, "settings.previewLegacyVersions", args)?;
    let row = &preview["modules"][0];
    assert_eq!(row["module"], KEY, "{preview}");
    assert_eq!(row["directories"], json!([dir]));
    assert_eq!(row["invalidEntries"], 0);
    assert_eq!(row["notes"], 1);
    let restored = call(
        app,
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    )?;
    assert_eq!(restored["modules"][0]["changed"], true, "{restored}");
    assert!(restored["modules"][0]["error"].is_null(), "{restored}");
    let saved = call(app, "opensearchPreferences.get", json!({}))?;
    assert_eq!(saved["dirs"], json!([dir]));
    assert_eq!(saved["selected"], json!(bin), "{restored}");
    assert_eq!(saved["notes"][&key], "Homebrew wrapper", "{restored}");
    assert_eq!(fs::read_to_string(config)?, data.to_string());
    println!("OpenSearch settings import retained the wrapper, custom directory and exact note");
    Ok(())
}

#[cfg(test)]
fn documents(app: &AppContext, dir: &Path, bin: &Path) -> Result<()> {
    let mut prefs = call(app, "opensearchPreferences.get", json!({}))?;
    prefs["selected"] = json!(bin);
    prefs["dirs"] = json!([dir]);
    call(app, "opensearchPreferences.save", prefs)?;
    let selection = json!({"bin":bin});
    let target = call(app, "opensearch.ext.documentTarget", selection.clone())?;
    assert_eq!(target["log"], "flyenv-live.log");
    let id = target["id"].as_str().unwrap();
    let config = dir.join("libexec/config");
    let read = |name: &str| {
        call(
            app,
            "opensearch.configRead",
            json!({"target":format!("{id}:{name}")}),
        )
    };
    for file in ["opensearch.yml", "log4j2.properties", "jvm.options"] {
        assert_eq!(read(file)?["text"], fs::read_to_string(config.join(file))?);
    }
    let doc = read("opensearch.yml")?;
    let text = format!("{}# private\n", doc["text"].as_str().unwrap());
    let save = json!({"text":text,"revision":doc["revision"]});
    call(app, "opensearch.configSave", save.clone())?;
    assert!(call(app, "opensearch.configSave", save).is_err());
    let state = || call(app, "opensearch.ext.fetchDevModeState", selection.clone());
    assert_eq!(state()?, false);
    // The clean Homebrew engine has no security plugin. Restore before launch.
    for enable in [true, false] {
        assert_eq!(
            call(
                app,
                "opensearch.ext.applyDevMode",
                json!({"bin":bin,"enable":enable})
            )?,
            enable
        );
        assert_eq!(state()?, enable);
        let yaml = fs::read_to_string(config.join("opensearch.yml"))?;
        assert_eq!(yaml.contains("plugins.security.disabled: true"), enable);
    }
    assert_eq!(read("opensearch.yml")?["text"], text);
    Ok(())
}

#[cfg(test)]
fn ready(addr: SocketAddr, path: &str) -> Result<()> {
    assert!(addr.ip().is_loopback());
    let mut socket = TcpStream::connect_timeout(&addr, Duration::from_secs(2))?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
    write!(
        socket,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )?;
    let line = BufReader::new(socket.take(1024)).lines().next().unwrap()?;
    assert_eq!(line.split_whitespace().nth(1), Some("200"), "{line}");
    Ok(())
}

#[cfg(test)]
fn dashboards(app: &AppContext, base: &Path, root: &Path, bin: &Path, pid: &Value) -> Result<()> {
    let instances = root.join("opensearch/opensearch-dashboards/instances");
    let generation = call(
        app,
        "opensearch.ext.prepareDashboards",
        json!({"bin":bin,"pid":pid}),
    )?;
    assert!(!generation.as_str().unwrap().is_empty());
    assert!(!instances.exists());
    // Exercise port fallback without contacting a pre-existing instance.
    let _reserved = match TcpListener::bind(("127.0.0.1", 5601)) {
        Ok(listener) => Some(listener),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => None,
        Err(error) => return Err(error.into()),
    };
    let launch = || {
        call(
            app,
            "opensearch.ext.openDashboards",
            json!({"bin":bin,"pid":pid,"generation":generation}),
        )
    };
    let url = launch()?;
    let addr: SocketAddr = url
        .as_str()
        .unwrap()
        .strip_prefix("http://127.0.0.1:")
        .map(|port| format!("127.0.0.1:{port}"))
        .unwrap()
        .parse()
        .unwrap();
    assert_ne!(addr.port(), 5601);
    ready(addr, "/api/status")?;
    let instance = fs::read_dir(&instances)?.next().unwrap()?.path();
    let receipt = instance.join("dashboards.pid");
    let metadata = instance.join("instance.json");
    let node = fs::read_to_string(&receipt)?;
    let info: Value = serde_json::from_slice(&fs::read(&metadata)?).unwrap();
    assert_eq!(info["pid"], node);
    assert_eq!(
        info["dashboard"]["nodeBin"],
        json!(
            ({
                let copy = base.join("Cellar/opensearch-dashboards/3.9.0/bin/node");
                if copy.is_file() {
                    copy
                } else {
                    Path::new(NODE).canonicalize()?
                }
            })
        )
    );
    assert_eq!(info["dashboard"]["backendPid"], pid.to_string());
    assert_eq!(info["dashboard"]["port"], addr.port());
    assert_eq!(launch()?, url);
    assert_eq!(fs::read_to_string(&receipt)?, node);
    assert_eq!(call(app, "opensearch.ext.stopDashboards", json!({}))?, true);
    assert!(TcpStream::connect(addr).is_err());
    assert!(!receipt.exists() && !metadata.exists());
    assert!(launch().is_err());
    let fresh = call(
        app,
        "opensearch.ext.prepareDashboards",
        json!({"bin":bin,"pid":pid}),
    )?;
    let reopened = call(
        app,
        "opensearch.ext.openDashboards",
        json!({"bin":bin,"pid":pid,"generation":fresh}),
    )?;
    let active: SocketAddr = reopened
        .as_str()
        .unwrap()
        .trim_end_matches('/')
        .strip_prefix("http://")
        .unwrap()
        .parse()
        .unwrap();
    ready(active, "/api/status")?;
    call(app, "opensearch.stop", json!({}))?;
    assert!(TcpStream::connect(active).is_err());
    assert!(!receipt.exists() && !metadata.exists());
    println!("Dashboards {addr}, Node {node}, reuse, retirement and stale generation verified");
    Ok(())
}

fn check_unrecognized_launcher(app: &AppContext, base: &Path) -> Result<()> {
    let dir = base.join("unrecognized");
    let bin = dir.join("bin/opensearch");
    fs::create_dir_all(dir.join("bin"))?;
    script(
        &bin,
        r#"test "$1" = "--version" && echo "missing library" >&2
exit 7"#,
    )?;
    let rows = call(
        app,
        "application.installed",
        json!({"targets":[{"module":KEY,"dirs":[dir]}],"mode":"refresh"}),
    )?;
    let command = format!("\"{}\" --version", bin.display());
    let reason = format!(
        "{command}\nmissing library\n\nError: Command failed: {command}\nmissing library\n"
    );
    assert!(rows[0]["issues"].as_array().is_some_and(|issues| {
        issues
            .iter()
            .any(|row| row["bin"] == json!(bin) && row["error"]["message"] == reason)
    }));
    assert_eq!(app.installation_directory(KEY, &bin)?, dir);
    let environment = || call(app, "application.commandEnvironment", json!({}));
    let before = environment()?;
    assert_eq!(before["isolated"], true);
    for (route, field, value) in [
        ("application.setCommandPath", "enabled", json!(true)),
        ("application.changeAlias", "name", json!("unverified")),
    ] {
        let mut args =
            json!({"module":KEY,"bin":bin,"revision":before["revision"],"confirmed":false});
        args[field] = value;
        assert!(matches!(call(app, route, args), Err(e) if e.code == "selection"));
    }
    assert_eq!(environment()?, before);
    Ok(())
}

#[cfg(test)]
pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    // The desktop profile contains spaces even when the Homebrew keg does not.
    let root = base.join("data/Application Support/PhpWebStudy");
    fs::create_dir_all(&root)?;
    let scratch = || -> Result<usize> {
        Ok(fs::read_dir(base.join("tmp"))?
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("flyenv-opensearch-")
            })
            .count())
    };
    let app = open(&root)?;
    let package = fs::read(base.join("opensearch-package"))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"),json!({"plugins":[{"id":KEY,"name":"OpenSearch","apiVersion":1,"version":"0.1.1","artifact":{"url":format!("{url}/demo.flyenv-plugin"),"sha256":digest}}]}).to_string())?;
    let mut request = confirmed("0.1.1")?;
    request["id"] = json!(KEY);
    let status = || call(&app, "opensearch.status", json!({}));
    assert!(status().is_err());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    assert_eq!(call(&app, "plugins.install", request)?, true);
    assert_eq!(status()?["state"], "stopped");
    check_unrecognized_launcher(&app, base)?;
    let http = TcpListener::bind(("127.0.0.1", 0))?;
    let transport = TcpListener::bind(("127.0.0.1", 0))?;
    let address = http.local_addr()?;
    let peer = transport.local_addr()?;
    let dir = base.join("engine");
    let bin = install(&dir, address.port(), peer.port())?;
    assert_eq!(app.selected_scan_directory(KEY, &dir)?, dir);
    let scan = call(
        &app,
        "application.installed",
        json!({"targets":[{"module":KEY,"dirs":[dir]}],"mode":"refresh"}),
    )?;
    assert!(
        scan[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["bin"] == json!(bin) && r["version"] == "3.9.0"),
        "{scan}"
    );
    assert_eq!(scratch()?, 0, "version probe left JVM files");
    restore_preferences(&app, base, &dir, &bin)?;
    documents(&app, &dir, &bin)?;
    drop((http, transport));
    let running = call(&app, "opensearch.start", json!({"bin":bin}))?;
    assert_eq!(running["state"], "running");
    let pid = &running["pid"];
    assert!(pid.as_u64().unwrap() > 1);
    assert_eq!(status()?["pid"], *pid);
    ready(address, "/")?;
    assert_eq!(scratch()?, 1, "running JVM lost its private scratch");
    assert!(
        fs::read_to_string(dir.join("libexec/logs/flyenv-live.log"))?
            .contains("[org.opensearch.node.Node] [private] started")
    );
    dashboards(&app, base, &root, &bin, pid)?;
    assert_eq!(scratch()?, 0, "stopped JVM left temporary files");
    assert_eq!(status()?["state"], "stopped");
    assert!(TcpStream::connect(address).is_err() && TcpStream::connect(peer).is_err());
    call(&app, "plugins.toggle", json!({"id":KEY,"enabled":false}))?;
    assert!(status().is_err());
    let denied = call(&app, "terminal.catalogOpen", json!({
        "module": KEY, "key": "disabled", "target":{"source":"brew","action":"install","name":KEY,"version":"3.9.0"},
        "rows":24,"cols":80,"confirmed":false,"resumeOnly":true
    })).unwrap_err();
    assert_eq!(denied.code, "plugin_unavailable");
    println!(
        "OpenSearch 3.9.0 JVM {pid} at {address}, transport {peer}, configuration and stop verified"
    );
    app.shutdown()
}
