//! Run only the pinned native adapter and digest-verified macOS release.
//! Never set the system clock or contact upstream time servers.
use super::*;
use std::{
    net::UdpSocket,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
const KEY: &str = "ntp-server";
const LOOP: &str = "127.0.0.1";
const EPOCH: u64 = 2_208_988_800;
#[cfg(test)]
fn ask(port: u16) -> Result<u64> {
    let client = UdpSocket::bind((LOOP, 0))?;
    client.set_read_timeout(Some(Duration::from_secs(2)))?;
    client.connect((LOOP, port))?;
    let mut packet = [0u8; 48];
    packet[0] = 0x23;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + EPOCH;
    packet[40..44].copy_from_slice(&(now as u32).to_be_bytes());
    client.send(&packet)?;
    let mut reply = [0u8; 512];
    assert!(client.recv(&mut reply)? >= 48);
    assert_eq!(reply[0] & 7, 4);
    assert_eq!(&reply[24..32], &packet[40..48]);
    Ok(u32::from_be_bytes(reply[40..44].try_into().unwrap()) as u64 - EPOCH)
}

fn save(app: &AppContext, clock: Value, port: u16) -> Result<()> {
    let file = call(app, "ntp-server.configRead", json!({}))?;
    let values = json!({"clock":clock,
        "ntp":{"listenAddress":format!("{LOOP}:{port}"),"logRequests":true},
        "upstream":{"enabled":false,"servers":[]},"api":{"enabled":false}});
    let args = json!({"text":values.to_string(),"revision":file["revision"]});
    call(app, "ntp-server.configSave", args.clone())?;
    assert!(call(app, "ntp-server.configSave", args).is_err());
    Ok(())
}
#[cfg(test)]
pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let app = open(&root)?;
    let package = fs::read(base.join("ntp-package"))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    let artifact = format!("{url}/demo.flyenv-plugin");
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"),json!({"plugins":[{"id":KEY,"name":"NTP Server","apiVersion":1,"version":"0.1.7","artifact":{"url":artifact,"sha256":digest}}]}).to_string())?;
    let request = json!({"id":KEY,"version":"0.1.7","apiVersion":1,"source":"official","sha256":digest,"artifactUrl":artifact});
    let status = |app: &AppContext| call(app, "ntp-server.status", json!({}));
    assert!(status(&app).is_err());
    assert!(!root.join(KEY).exists());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    assert_eq!(call(&app, "plugins.install", request.clone())?, true);
    assert_eq!(
        call(&app, "plugins.catalog", json!({}))?["items"][0]["executable"],
        true
    );
    assert_eq!(status(&app)?["state"], "stopped");
    assert!(
        call(
            &app,
            "ntp-server.configRead",
            json!({"target":"getSettings"})
        )
        .is_err()
    );
    let rows = call(&app, "ntp-server.catalog", json!({}))?;
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["version"] == "0.0.3")
        .expect("pinned release");
    call(
        &app,
        "ntp-server.download",
        json!({"version":row["version"]}),
    )?;
    let deadline = Instant::now() + Duration::from_secs(150);
    loop {
        let tasks = call(&app, "ntp-server.ext.transfers", json!({}))?;
        let task = &tasks[0];
        if task["state"] == "installed" {
            break;
        }
        assert!(
            task["state"] != "error" && Instant::now() < deadline,
            "{tasks}"
        );
        thread::sleep(Duration::from_millis(120));
    }
    let query = json!({"targets":[{"module":KEY,"dirs":[]}],"mode":"refresh"});
    let scan = call(&app, "application.installed", query.clone())?;
    let bin = scan[0]["items"][0]["bin"]
        .as_str()
        .expect("managed release");
    let mut prefs = call(&app, "ntp-serverPreferences.get", json!({}))?;
    prefs["selected"] = json!(bin);
    call(&app, "ntp-serverPreferences.save", prefs)?;
    let start = |app: &AppContext| call(app, "ntp-server.start", json!({"bin":bin}));
    let occupied = UdpSocket::bind((LOOP, 0))?;
    let port = occupied.local_addr()?.port();
    save(&app, json!({"mode":"real"}), port)?;
    fs::write(root.join(KEY).join("ntp.log"), "OLD_OUTPUT\n")?;
    let failure = start(&app).unwrap_err();
    println!("occupied port diagnostic {}", failure.message);
    assert!(!failure.message.contains("OLD_OUTPUT"));
    assert!(
        failure.message.contains(&port.to_string())
            || failure.message.contains("address already in use")
    );
    drop(occupied);
    let running = start(&app)?;
    assert_eq!(running["state"], "running");
    assert_eq!(start(&app)?["pid"], running["pid"]);
    call(&app, "plugins.toggle", json!({"id":KEY,"enabled":true}))?;
    assert_eq!(status(&app)?["pid"], running["pid"]);
    // A digest-valid archive declaring a different ID must not stop this owner.
    let catalog = base.join("registry.json");
    let archive = base.join("demo.flyenv-plugin");
    let good = fs::read(&catalog)?;
    let bad = super::package("0.1.7", "unrelated", "mismatch")?;
    let bad_hash = format!("{:x}", Sha256::digest(&bad));
    let mut wrong = request.clone();
    wrong["sha256"] = json!(bad_hash);
    let mut listing: Value = serde_json::from_slice(&good).unwrap();
    listing["plugins"][0]["artifact"]["sha256"] = json!(bad_hash);
    fs::write(&catalog, listing.to_string())?;
    fs::write(&archive, bad)?;
    assert!(call(&app, "plugins.install", wrong).is_err());
    assert_eq!(status(&app)?["pid"], running["pid"]);
    fs::write(&catalog, good)?;
    fs::copy(base.join("ntp-package"), archive)?;
    let now = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    };
    assert!(ask(port)?.abs_diff(now()) <= 2);
    save(&app, json!({"mode":"offset","offsetSeconds":604800}), port)?;
    let restart = |generation: &Value| {
        call(
            &app,
            "ntp-server.restartSaved",
            json!({"generation":generation,"bin":bin}),
        )
    };
    let offset = restart(&status(&app)?["generation"])?;
    assert!(restart(&running["generation"]).is_err());
    assert!(ask(port)?.abs_diff(now() + 604800) <= 2);
    let first = ask(port)?;
    thread::sleep(Duration::from_millis(1100));
    assert!(ask(port)? > first);
    save(
        &app,
        json!({"mode":"frozen","frozenTime":"2030-01-01T00:00:00.000Z"}),
        port,
    )?;
    restart(&offset["generation"])?;
    assert_eq!(ask(port)?, 1_893_456_000);
    thread::sleep(Duration::from_millis(1100));
    assert_eq!(ask(port)?, 1_893_456_000);
    assert!(call(&app, "ntp-server.logs", json!({"kind":"ntp.log"}))?["exists"] == true);
    let config = root.join(KEY).join("config.json");
    let data = fs::read(&config)?;
    call(&app, "plugins.toggle", json!({"id":KEY,"enabled":false}))?;
    assert!(status(&app).is_err());
    assert_eq!(
        call(&app, "application.installed", query)?[0]["state"],
        "failed"
    );
    drop(UdpSocket::bind((LOOP, port))?);
    call(&app, "plugins.toggle", json!({"id":KEY,"enabled":true}))?;
    start(&app)?;
    call(&app, "plugins.install", request)?;
    drop(UdpSocket::bind((LOOP, port))?);
    start(&app)?;
    app.shutdown()?;
    drop(app);
    drop(UdpSocket::bind((LOOP, port))?);
    let app = open(&root)?;
    start(&app)?;
    assert_eq!(ask(port)?, 1_893_456_000);
    let state = root.join("plugins.json");
    let previous = fs::read(&state)?;
    fs::write(&state, b"{")?;
    assert!(start(&app).is_err());
    call(&app, "ntp-server.stop", json!({}))?;
    drop(UdpSocket::bind((LOOP, port))?);
    fs::write(state, previous)?;
    start(&app)?;
    let manifest = root.join("plugins/ntp-server/0.1.7/plugin.json");
    let original = fs::read(&manifest)?;
    fs::write(&manifest, b"{}")?;
    call(&app, "plugins.catalog", json!({}))?;
    assert!(status(&app).is_err());
    drop(UdpSocket::bind((LOOP, port))?);
    fs::write(&manifest, original)?;
    start(&app)?;
    call(&app, "plugins.uninstall", json!({"id":KEY}))?;
    drop(UdpSocket::bind((LOOP, port))?);
    assert!(status(&app).is_err());
    assert_eq!(fs::read(config)?, data);
    assert!(Path::new(bin).is_file());
    println!(
        "NTP real, advancing offset, frozen, restart, disable, reinstall, quit, reopen, uninstall passed"
    );
    app.shutdown()
}
