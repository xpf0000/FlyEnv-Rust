#![cfg(target_os = "macos")]

use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_http_serve::HttpServe;
use flyenv_module_api::module::SoftwareModule;
use serde_json::{Value, json};
use std::{
    fs, io,
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    time::Duration,
};

fn call(module: &HttpServe, name: &str, input: Value) -> flyenv_shared::Result<Value> {
    let operation = module
        .operations()
        .into_iter()
        .find(|operation| operation.name == name)
        .unwrap();
    Ok(serde_json::from_str(&operation.invoke(&input.to_string())?).unwrap())
}

fn address(row: &Value) -> (Ipv4Addr, u16) {
    let port = row["port"].as_u64().unwrap().try_into().unwrap();
    (Ipv4Addr::LOCALHOST, port)
}

fn get(row: &Value) -> io::Result<String> {
    let mut stream = TcpStream::connect(address(row))?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    assert!(response.starts_with("HTTP/1.1 200 "), "{response}");
    Ok(response.split_once("\r\n\r\n").unwrap().1.to_owned())
}

#[test]
fn roots_are_independent_and_persist_as_stopped_in_the_original_order() {
    let temp = tempfile::tempdir().unwrap();
    let parent = temp.path().canonicalize().unwrap();
    let app = parent.join("app");
    fs::create_dir(&app).unwrap();
    let first = parent.join("Public 目录 ' alpha");
    let second = parent.join("Second");
    let file = parent.join("ordinary.txt");
    for (directory, body) in [(&first, "first fixture"), (&second, "second fixture")] {
        fs::create_dir(directory).unwrap();
        fs::write(directory.join("index.html"), body).unwrap();
    }
    fs::write(&file, "only directories can be registered").unwrap();
    let module = HttpServe::new(&app).unwrap();
    assert_eq!(call(&module, "list", json!({})).unwrap(), json!([]));
    assert!(call(&module, "start", json!({"path": first})).is_err());
    module
        .add_selected_directories(&[first.clone(), file, second.clone(), first.clone()])
        .unwrap();
    let rows = call(&module, "list", json!({})).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    let before = &rows[0];
    let neighbor = &rows[1];
    assert_eq!(before["path"], json!(first));
    assert_eq!(neighbor["path"], json!(second));
    assert_eq!(get(before).unwrap(), "first fixture");
    assert_eq!(get(neighbor).unwrap(), "second fixture");
    assert_ne!(address(before), address(neighbor));
    let url = before["host"][0].as_str().unwrap();
    for (save, width) in [(false, 240_u32), (true, 300)] {
        let encoded = call(&module, "qr", json!({"path":first,"url":url,"export":save})).unwrap();
        let png = STANDARD
            .decode(
                encoded
                    .as_str()
                    .unwrap()
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[16..20], &width.to_be_bytes());
        assert_eq!(&png[20..24], &width.to_be_bytes());
    }
    assert!(call(&module, "qr", json!({"path":second,"url":url})).is_err());
    let rows = call(&module, "stop", json!({"path":first})).unwrap();
    assert_eq!(rows[0]["host"], Value::Null);
    assert!(TcpStream::connect(address(before)).is_err());
    assert_eq!(get(neighbor).unwrap(), "second fixture");
    module.shutdown().unwrap();
    assert!(TcpStream::connect(address(neighbor)).is_err());
    drop(module);

    let restored = HttpServe::new(&app).unwrap();
    let rows = call(&restored, "list", json!({})).unwrap();
    assert_eq!(
        rows[0],
        json!({"path":second,"run":false,"port":0,"host":[]})
    );
    assert_eq!(
        rows[1],
        json!({"path":first,"run":false,"port":0,"host":[]})
    );
    let moved = parent.join("temporarily moved");
    fs::rename(&first, &moved).unwrap();
    assert!(call(&restored, "start", json!({"path":first})).is_err());
    assert_eq!(call(&restored, "list", json!({})).unwrap(), rows);
    fs::rename(&moved, &first).unwrap();
    let served = call(&restored, "start", json!({"path":first})).unwrap();
    assert_eq!(get(&served[1]).unwrap(), "first fixture");
    let removed = call(&restored, "remove", json!({"path":first})).unwrap();
    assert_eq!(removed.as_array().unwrap().len(), 1);
    assert!(TcpStream::connect(address(&served[1])).is_err());
    assert_eq!(
        fs::read_to_string(first.join("index.html")).unwrap(),
        "first fixture"
    );
}

#[test]
fn duplicate_registration_and_stale_exports_follow_the_listener() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let site = root.join("site");
    let alias = root.join("alias");
    fs::create_dir(&site).unwrap();
    fs::write(site.join("index.html"), "owned").unwrap();
    std::os::unix::fs::symlink(&site, &alias).unwrap();
    let module = HttpServe::new(&root).unwrap();
    module
        .add_selected_directories(std::slice::from_ref(&site))
        .unwrap();
    let rows = call(&module, "list", json!({})).unwrap();
    let target = json!({"path":site});
    let link = json!({"path":site,"url":rows[0]["host"][0],"export":true});
    let prepared = call(&module, "qr", link.clone()).unwrap();
    module
        .add_selected_directories(&[alias, site.clone()])
        .unwrap();
    assert_eq!(call(&module, "list", json!({})).unwrap(), rows);
    assert_eq!(call(&module, "qr", link.clone()).unwrap(), prepared);
    let mut held = TcpStream::connect(address(&rows[0])).unwrap();
    held.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    held.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut body = Vec::new();
    while !body.ends_with(b"owned") {
        let mut buf = [0; 256];
        let n = held.read(&mut buf).unwrap();
        assert_ne!(n, 0);
        body.extend_from_slice(&buf[..n]);
    }
    call(&module, "stop", target.clone()).unwrap();
    assert_eq!(held.read(&mut [0]).unwrap(), 0);
    assert!(call(&module, "qr", link).is_err());
    call(&module, "stop", target.clone()).unwrap();
    let restarted = call(&module, "start", target).unwrap();
    assert_eq!(get(&restarted[0]).unwrap(), "owned");
    module.shutdown().unwrap();
    assert!(TcpStream::connect(address(&restarted[0])).is_err());
}

#[test]
fn preferences_failure_does_not_replay_or_unpublish_a_neighbor() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let sites = [root.join("a"), root.join("b")];
    for site in &sites {
        fs::create_dir(site).unwrap();
        fs::write(site.join("index.html"), "preserved").unwrap();
    }
    let module = HttpServe::new(&root).unwrap();
    module.add_selected_directories(&sites).unwrap();
    let before = call(&module, "list", json!({})).unwrap();
    let config = root.join("httpserver/directories.json");
    let original = root.join("saved");
    fs::rename(&config, &original).unwrap();
    fs::create_dir(&config).unwrap();
    let target = json!({"path":sites[0]});
    assert!(call(&module, "remove", target.clone()).is_err());
    let partial = call(&module, "list", json!({})).unwrap();
    assert_eq!(partial[0]["run"], false);
    assert!(TcpStream::connect(address(&before[0])).is_err());
    assert_eq!(partial[1], before[1]);
    assert_eq!(get(&partial[1]).unwrap(), "preserved");
    fs::remove_dir(&config).unwrap();
    fs::rename(original, &config).unwrap();
    let after = call(&module, "remove", target).unwrap();
    assert_eq!(after, json!([before[1]]));
    assert_eq!(fs::read(sites[0].join("index.html")).unwrap(), b"preserved");
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(config).unwrap()).unwrap(),
        json!([sites[1]])
    );
}

#[test]
fn other_interface_consumers_retain_their_default_classification() {
    use flyenv_platform::interfaces;
    let candidates = [
        ("en0".to_string(), Ipv4Addr::new(10, 0, 0, 1)),
        ("Hyper-V".into(), Ipv4Addr::new(192, 168, 0, 2)),
        ("utun4dev".into(), Ipv4Addr::new(172, 16, 0, 3)),
        ("bridge8".into(), Ipv4Addr::new(192, 168, 0, 4)),
    ];
    let expected = [1, 0, 2, 3].map(|i| (i == 3, candidates[i].1));
    assert_eq!(interfaces::order(candidates), expected);
}
