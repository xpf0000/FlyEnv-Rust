//! Only use disposable Tomcat installation archives and the test-only profile root.
#![cfg(unix)]

use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider, SoftwareModule},
    preferences::VersionPreferencesProvider,
    service::{Phase, ServiceAction},
};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_tomcat::TomcatModule;
use std::{
    env, fs,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

fn private_port() -> TcpListener {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap()
}

fn request(port: u16) -> String {
    let response = Command::new("/usr/bin/curl")
        .args([
            "--disable",
            "--noproxy",
            "*",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "12",
        ])
        .arg(format!("http://127.0.0.1:{port}/index.jsp"))
        .output()
        .unwrap();
    assert!(
        response.status.success(),
        "{}",
        String::from_utf8_lossy(&response.stderr)
    );
    String::from_utf8(response.stdout).unwrap()
}

fn select(module: &TomcatModule, bin: &Path) {
    let mut prefs = module.get_preferences().unwrap();
    prefs.selected = bin.to_str().unwrap().into();
    module.save_preferences(prefs).unwrap();
}

fn open(path: &Path) -> TomcatModule {
    TomcatModule::new(
        path,
        Arc::new(VersionCache::new(path.to_owned())),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap()
}

#[test]
#[ignore = "requires two official Tomcat installations and an actual JAVA_HOME"]
fn both_foreground_jvms_serve_their_private_jsp_and_reclaim_the_ports() {
    let dirs = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .map(|path| path.canonicalize().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(dirs.len(), 2);
    let bins = dirs
        .iter()
        .map(|root| root.join("bin/catalina.sh"))
        .collect::<Vec<PathBuf>>();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let module = open(&root);
    let mut prefs = module.get_preferences().unwrap();
    prefs.dirs = dirs.clone();
    module.save_preferences(prefs).unwrap();
    let installed = module.scan(&dirs).unwrap();
    let hold = [private_port(), private_port()];
    let ports = hold
        .each_ref()
        .map(|listener| listener.local_addr().unwrap().port());
    drop(hold);
    let mut ids = Vec::new();
    let mut profiles = Vec::new();
    for (i, bin) in bins.iter().enumerate() {
        let row = installed
            .iter()
            .find(|installed| installed.bin == *bin)
            .unwrap();
        select(&module, bin);
        let read = module.read().unwrap();
        assert!(read.text.contains("address=\"127.0.0.1\""));
        let config = read
            .text
            .replace("port=\"8080\"", &format!("port=\"{}\"", ports[i]));
        assert_ne!(config, read.text);
        let mut saved = module.save(&config, &read.revision).unwrap();
        let dir = module.service_data_directory(bin).unwrap();
        let jsp = dir.join("webapps/ROOT/index.jsp");
        fs::create_dir(jsp.parent().unwrap()).unwrap();
        fs::write(&jsp, "<%= application.getServerInfo() %>").unwrap();
        profiles.push(dir);
        if i == 1 {
            let broken = config.replace(
                "<Server ",
                "<Server className=\"org.flyenv.fixture.MissingServer\" ",
            );
            let before = ids[0];
            saved = module.save(&broken, &saved.revision).unwrap();
            let err = module.control(ServiceAction::Start, Some(bin)).unwrap_err();
            assert!(err.message.contains("Restored"), "{err}");
            assert_ne!(module.status().unwrap().pid.unwrap(), before);
            assert!(
                request(ports[0]).contains(
                    &installed
                        .iter()
                        .find(|row| row.bin == bins[0])
                        .unwrap()
                        .version
                )
            );
            saved = module.save(&config, &saved.revision).unwrap();
        }
        let active = module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_eq!(active.state, Phase::Running);
        assert!(request(ports[i]).contains(&row.version));
        ids.push(active.pid.unwrap());
        let held = private_port();
        let in_use = held.local_addr().unwrap().port();
        let blocked = config.replace(
            &format!("port=\"{}\"", ports[i]),
            &format!("port=\"{in_use}\""),
        );
        let updated = module.save(&blocked, &saved.revision).unwrap();
        let err = module
            .control(ServiceAction::Restart, Some(bin))
            .unwrap_err();
        assert_eq!(err.code, "listen");
        assert_eq!(module.status().unwrap().pid, active.pid);
        assert!(request(ports[i]).contains(&row.version));
        module.save(&config, &updated.revision).unwrap();
    }
    drop(module);
    for port in ports {
        assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
    }
    let module = open(&root);
    module.scan(&dirs).unwrap();
    for (i, bin) in bins.iter().enumerate().rev() {
        select(&module, bin);
        let active = module.control(ServiceAction::Start, Some(bin)).unwrap();
        assert_ne!(active.pid.unwrap(), ids[i]);
        let row = installed
            .iter()
            .find(|installed| installed.bin == *bin)
            .unwrap();
        assert!(request(ports[i]).contains(&row.version));
        assert!(
            profiles[i]
                .join("logs/catalina.out")
                .metadata()
                .unwrap()
                .len()
                > 0
        );
    }
    module.shutdown().unwrap();
    for port in ports {
        assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
    }
    println!(
        "Actual versions {:?}, original JVMs {ids:?}, both private JSP directories, HTTP {ports:?}",
        installed
            .iter()
            .filter(|row| bins.contains(&row.bin))
            .map(|row| &row.version)
            .collect::<Vec<_>>()
    );
}
