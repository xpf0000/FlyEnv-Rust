//! Never connect to a configured server. Both ends and every listener use
//! disposable home directories and ephemeral loopback ports.
use super::*;
use std::{net::TcpStream, path::PathBuf};

#[cfg(test)]
fn install(app: &AppContext, base: &Path, url: &str, key: &str, version: &str) -> Result<PathBuf> {
    let package = fs::read(base.join(format!("{key}-package")))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    let artifact = format!("{url}/demo.flyenv-plugin");
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"),json!({"plugins":[{"id":key,"name":key,"apiVersion":1,"version":version,"artifact":{"url":artifact,"sha256":digest}}]}).to_string())?;
    let mut request = confirmed(version)?;
    request["id"] = json!(key);
    assert!(call(app, &format!("{key}.status"), json!({})).is_err());
    assert!(!base.join("data").join(key).exists());
    assert_eq!(call(app, "plugins.install", request)?, true);
    let root = PathBuf::from(env::var_os("FLYENV_TEST_FRP_ROOT").unwrap());
    let mut dirs = fs::read_dir(root.join(key).join("packages"))?;
    let dir = dirs.next().expect("official installation")?;
    assert!(dirs.next().is_none());
    let target = base.join("data/app").join(key).join(dir.file_name());
    fs::create_dir_all(&target)?;
    let bin = target.join(key);
    fs::copy(dir.path().join(key), &bin)?;
    let scan = call(
        app,
        "application.installed",
        json!({"targets":[{"module":key,"dirs":[]}],"mode":"refresh"}),
    )?;
    assert_eq!(scan[0]["items"][0]["bin"], json!(bin));
    let mut prefs = call(app, &format!("{key}Preferences.get"), json!({}))?;
    prefs["selected"] = json!(bin);
    call(app, &format!("{key}Preferences.save"), prefs)?;
    Ok(bin)
}

fn local() -> Result<TcpListener> {
    Ok(TcpListener::bind(("127.0.0.1", 0))?)
}
fn save(app: &AppContext, key: &str, file: &Value, text: &str) -> Result<()> {
    let method = format!("{key}.configSave");
    let args = json!({"text":text,"revision":file["revision"]});
    call(app, &method, args.clone())?;
    assert!(call(app, &method, args).is_err());
    Ok(())
}
fn roundtrip(endpoint: &TcpListener, remote: SocketAddr) -> Result<()> {
    endpoint.set_nonblocking(true)?;
    let mut sender = TcpStream::connect_timeout(&remote, Duration::from_secs(3))?;
    sender.set_read_timeout(Some(Duration::from_secs(5)))?;
    sender.write_all(b"proof")?;
    for _ in 0..100 {
        match endpoint.accept() {
            Ok((mut socket, peer)) => {
                assert!(peer.ip().is_loopback());
                socket.set_read_timeout(Some(Duration::from_secs(3)))?;
                let mut request = [0; 5];
                socket.read_exact(&mut request)?;
                assert_eq!(&request, b"proof");
                socket.write_all(b"reply")?;
                sender.read_exact(&mut request)?;
                assert_eq!(&request, b"reply");
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(30))
            }
            Err(e) => return Err(e.into()),
        }
    }
    Err(Error::new("test", "No connection at the private target"))
}

#[cfg(test)]
pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let app = open(&root)?;
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    let server = install(&app, base, url, "frps", "0.3.1")?;
    let client = install(&app, base, url, "frpc", "0.4.9")?;
    assert!(call(&app, "frpc.ext.getDashboard", json!({})).is_err());
    assert!(call(&app, "frps.ext.listConfigs", json!({"zh":true})).is_err());
    let (control, dashboard, proxy, endpoint) = (local()?, local()?, local()?, local()?);
    let address = control.local_addr()?;
    let web = dashboard.local_addr()?;
    let remote = proxy.local_addr()?;
    let file = call(&app, "frps.configRead", json!({}))?;
    let text = file["text"]
        .as_str()
        .unwrap()
        .replace("bindPort = 7000", &format!("bindPort = {}", address.port()))
        .replace(
            "webServer.port = 7500",
            &format!("webServer.port = {}", web.port()),
        );
    let secret = text
        .lines()
        .find(|line| line.starts_with("auth.token = "))
        .unwrap();
    assert!(text.contains("bindAddr = \"127.0.0.1\""));
    let text = format!("proxyBindAddr = \"127.0.0.1\"\n{text}");
    save(&app, "frps", &file, &text)?;
    assert_eq!(
        call(&app, "frps.ext.getDashboard", json!({}))?,
        format!("http://{web}/")
    );
    let start = || call(&app, "frps.start", json!({"bin":server}));
    assert!(
        start()
            .unwrap_err()
            .message
            .contains(&address.port().to_string())
    );
    drop((control, dashboard, proxy));
    let running = start()?;
    assert_eq!(running["state"], "running");
    assert_eq!(start()?["pid"], running["pid"]);
    let mut socket = TcpStream::connect(web)?;
    socket.set_read_timeout(Some(Duration::from_secs(4)))?;
    socket.write_all(b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
    let mut status = String::new();
    BufReader::new(socket).read_line(&mut status)?;
    assert!(
        status.contains("401") || status.contains("200") || status.contains("30"),
        "{status}"
    );
    let rows = || call(&app, "frpc.ext.listConfigs", json!({"zh":true}));
    assert_eq!(rows()?[0]["name"], "frpc.toml");
    let profile = "office.toml";
    call(
        &app,
        "frpc.ext.createConfig",
        json!({"zh":true,"name":"office","note":"temporary"}),
    )?;
    let backup = call(&app, "frpc.configRead", json!({"target":profile}))?;
    let value = format!(
        "serverAddr = \"127.0.0.1\"\nserverPort = {}\nauth.method = \"token\"\n{secret}\nlog.to = \"console\"\n",
        address.port()
    );
    save(&app, "frpc", &backup, &value)?;
    assert!(
        !call(&app, "frpc.configRead", json!({}))?["text"]
            .as_str()
            .unwrap()
            .contains(secret)
    );
    assert_eq!(
        call(
            &app,
            "frpc.ext.setActiveConfig",
            json!({"zh":false,"name":profile})
        )?,
        true
    );
    let args = json!({"zh":false,"profile":profile,"proxy":{"name":"test","type":"tcp","localIP":"127.0.0.1","localPort":endpoint.local_addr()?.port(),"remotePort":remote.port()}});
    assert_eq!(call(&app, "frpc.ext.addProxy", args.clone())?, true);
    assert!(call(&app, "frpc.ext.addProxy", args).is_err());
    assert_eq!(
        call(&app, "frpc.ext.getProxies", json!({"zh":false}))?["rows"][0]["name"],
        "test"
    );
    let started = call(&app, "frpc.start", json!({"bin":client}))?;
    assert_eq!(started["state"], "running");
    roundtrip(&endpoint, remote)?;
    let restart = |generation: &Value| {
        call(
            &app,
            "frpc.restartSaved",
            json!({"bin":client,"generation":generation}),
        )
    };
    let applied = restart(&started["generation"])?;
    assert_eq!(applied["state"], "running");
    assert_ne!(applied["pid"], started["pid"]);
    assert!(restart(&started["generation"]).is_err());
    assert_eq!(call(&app, "frpc.status", json!({}))?["pid"], applied["pid"]);
    roundtrip(&endpoint, remote)?;
    call(&app, "frpc.stop", json!({}))?;
    assert!(restart(&applied["generation"]).is_err());
    assert_eq!(call(&app, "frpc.status", json!({}))?["state"], "stopped");
    assert_eq!(
        call(&app, "frpc.start", json!({"bin":client}))?["state"],
        "running"
    );
    roundtrip(&endpoint, remote)?;
    call(&app, "plugins.toggle", json!({"id":"frpc","enabled":false}))?;
    assert!(call(&app, "frpc.status", json!({})).is_err());
    assert_eq!(call(&app, "frps.status", json!({}))?["pid"], running["pid"]);
    assert!(TcpStream::connect(remote).is_err());
    app.shutdown()?;
    assert!(TcpStream::connect(web).is_err() && TcpStream::connect(address).is_err());
    println!(
        "FRP local profile activation, port conflict, dashboard, TCP round trip and independent shutdown passed"
    );
    Ok(())
}
