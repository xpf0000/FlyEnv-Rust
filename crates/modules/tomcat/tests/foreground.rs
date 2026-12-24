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

#[test]
#[ignore = "requires an official Tomcat, JDK and openssl"]
fn selected_external_base_defaults_https_and_replacement() {
    let home = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .next()
        .unwrap()
        .canonicalize()
        .unwrap();
    let bin = home.join("bin/catalina.sh");
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let external = root.join("external Catalina");
    fs::create_dir(&external).unwrap();
    let module = open(&root);
    module.scan(std::slice::from_ref(&home)).unwrap();
    select(&module, &bin);
    let old = module.read().unwrap();
    assert_eq!(
        module
            .picked_service_data_directory(&bin, &external)
            .unwrap(),
        external
    );
    assert!(module.save(&old.text, &old.revision).is_err());
    let read = module.read().unwrap();
    let target = read.revision.rsplit_once(':').unwrap().0;
    assert_eq!(module.default_for_target(target).unwrap(), None);
    let original = external.join("conf/server.xml.default");
    fs::write(&original, "saved original").unwrap();
    assert_eq!(
        module.default_for_target(target).unwrap().unwrap(),
        "saved original"
    );
    assert_eq!(
        module.managed_files(Some("9"), Some(&bin), false).unwrap()[0].1,
        external.join("conf/server.xml")
    );
    let key = root.join("key.pem");
    let cert = root.join("cert.pem");
    assert!(
        Command::new("/usr/bin/openssl")
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-days",
                "1",
                "-subj",
                "/CN=localhost",
                "-keyout"
            ])
            .arg(&key)
            .arg("-out")
            .arg(&cert)
            .output()
            .unwrap()
            .status
            .success()
    );
    let sockets = [private_port(), private_port()];
    let [http, tls] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    let xml = read.text.replace("port=\"8080\"", &format!("port=\"{http}\"")).replace("</Service>", &format!(r#"<Connector address="127.0.0.1" port="{tls}" SSLEnabled="true" scheme="https" secure="true"><SSLHostConfig><Certificate certificateFile="{}" certificateKeyFile="{}" /></SSLHostConfig></Connector></Service>"#, cert.display(), key.display()));
    module.save(&xml, &read.revision).unwrap();
    let app = external.join("webapps/ROOT");
    fs::create_dir(&app).unwrap();
    fs::write(app.join("index.jsp"), "Selected base").unwrap();
    drop(sockets);
    module.control(ServiceAction::Start, Some(&bin)).unwrap();
    assert_eq!(request(http), "Selected base");
    let output = Command::new("/usr/bin/curl")
        .args([
            "--disable",
            "--noproxy",
            "*",
            "--fail",
            "--silent",
            "--max-time",
            "10",
            "--cacert",
        ])
        .arg(&cert)
        .arg(format!("https://localhost:{tls}/index.jsp"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Selected base");

    let another = root.join("alternate");
    fs::create_dir(&another).unwrap();
    module
        .picked_service_data_directory(&bin, &another)
        .unwrap();
    let alternate = module.read().unwrap();
    let broken = xml.replace(
        "<Server ",
        "<Server className=\"org.flyenv.fixture.MissingServer\" ",
    );
    module.save(&broken, &alternate.revision).unwrap();
    let failure = module
        .control(ServiceAction::Restart, Some(&bin))
        .unwrap_err();
    assert!(failure.message.contains("Restored"), "{failure}");
    assert_eq!(request(http), "Selected base");
    module
        .picked_service_data_directory(&bin, &external)
        .unwrap();
    assert_eq!(module.read().unwrap().text, xml);
    let runtime = fs::read_dir(external.join("temp"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::rename(&runtime, root.join("moved runtime")).unwrap();
    fs::create_dir(&runtime).unwrap();
    let sentinel = runtime.join("not-owned");
    fs::write(&sentinel, "keep").unwrap();
    module.control(ServiceAction::Stop, None).unwrap();
    assert_eq!(fs::read_to_string(sentinel).unwrap(), "keep");
    drop(module);
    let module = open(&root);
    module.scan(&[home]).unwrap();
    assert_eq!(module.read().unwrap().text, xml);
    fs::rename(&external, root.join("previous")).unwrap();
    fs::create_dir(&external).unwrap();
    assert!(module.read().is_err());
    assert_eq!(fs::read_dir(external).unwrap().count(), 0);
}
