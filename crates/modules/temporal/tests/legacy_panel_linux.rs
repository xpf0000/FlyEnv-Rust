//! Run by tests/parity/verify-governance-legacy-linux.py in a loopback-only guest.
#![cfg(target_os = "linux")]

use flyenv_module_api::{
    module::SoftwareModule,
    service::{Phase, ServiceAction},
};
use flyenv_platform::{paths::ServerPaths, version_cache::VersionCache};
use flyenv_temporal::{Server, TemporalModule};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    os::unix::fs::MetadataExt,
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

fn expect_ok(path: &str) {
    let mut socket = TcpStream::connect(("127.0.0.1", 8233)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    write!(
        socket,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:8233\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let status = BufReader::new(socket).lines().next().unwrap().unwrap();
    assert_eq!(
        status.split_whitespace().nth(1),
        Some("200"),
        "{path} {status}"
    );
}

#[test]
#[ignore = "requires the disposable governance guest with the original desktop UI"]
fn local_panel_offline() {
    assert_eq!(env::var("FLYENV_GOVERNANCE_GUEST").as_deref(), Ok("1"));
    let paths = ServerPaths::current().unwrap();
    let root = &paths.run;
    assert_eq!(root, Path::new("/home/fly/.config/FlyEnv"));
    let bin = paths.app.join("temporal/1.31.2/temporal-server");
    let panel = paths.app.join("temporal-ui/ui-server");
    let original = panel.metadata().unwrap().ino();
    let app = TemporalModule::<Server>::new(
        root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )
    .unwrap();
    let rows = app.installations().unwrap().scan(&[]).unwrap();
    assert!(
        rows.iter().any(|r| r.bin == bin && r.version == "1.31.2"),
        "{rows:?}"
    );
    let service = app.service().unwrap();
    let start = service
        .control(ServiceAction::StartVersion, Some(&bin))
        .unwrap();
    assert_eq!(start.state, Phase::Running);
    let base = paths.server.join("temporal");
    let log = base.join("temporal-1.31.2-start-out.log");
    let until = Instant::now() + Duration::from_secs(25);
    while !fs::read_to_string(&log)
        .unwrap()
        .contains("Temporal default namespace is ready")
    {
        assert!(Instant::now() < until, "default namespace did not start");
        thread::sleep(Duration::from_millis(100));
    }
    let open = app
        .operations()
        .into_iter()
        .find(|op| op.name == "openPanel")
        .unwrap();
    let record = base.join("temporal-ui.pid");
    let mut previous = None;
    for round in 1..=2 {
        assert_eq!(open.invoke("{}").unwrap(), r#""http://127.0.0.1:8233/""#);
        let pid = fs::read_to_string(&record)
            .unwrap()
            .trim()
            .parse::<u32>()
            .unwrap();
        assert_eq!(*previous.get_or_insert(pid), pid);
        assert_eq!(fs::read_link(format!("/proc/{pid}/exe")).unwrap(), panel);
        assert_eq!(service.status().unwrap().pid, start.pid);
        expect_ok("/");
        expect_ok("/api/v1/namespaces/default/workflows");
        println!(
            "Linux UI 2.52.1 round {round} server {} panel {pid} HTML and workflows 200",
            start.pid.unwrap()
        );
    }
    let stop = service.control(ServiceAction::Stop, Some(&bin)).unwrap();
    assert_eq!(stop.state, Phase::Stopped);
    assert!(!record.exists());
    assert_eq!(panel.metadata().unwrap().ino(), original);
    assert_eq!(
        fs::read_to_string(panel.with_file_name("version.txt"))
            .unwrap()
            .trim(),
        "2.52.1"
    );
}
