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
    // The default Valve buffers requests. Inspect the flushed log after stop.
    for profile in &profiles {
        let access = fs::read_dir(profile.join("logs"))
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("localhost_access_log")
            })
            .map(|entry| fs::read_to_string(entry.path()).unwrap())
            .collect::<String>();
        assert!(access.contains("GET /index.jsp"), "{access}");
        assert!(!access.contains("HEAD / "), "{access}");
    }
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

#[test]
#[ignore = "two official Tomcat installations and a JDK"]
fn selected_documents_reject_stale_edits_and_rotated_cursors() {
    use flyenv_module_api::module::LogProvider;
    use std::io::Write;
    let dirs: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(dirs.len(), 2);
    let tmp = tempfile::tempdir().unwrap();
    let module = open(&tmp.path().canonicalize().unwrap());
    module.scan(&dirs).unwrap();
    let bin = dirs[0].join("bin/catalina.sh");
    select(&module, &bin);
    let server = module.read().unwrap();
    let prefix = server.revision.split(':').next().unwrap();
    let web_key = format!("{prefix}:web.xml");
    let kind = format!("{prefix}:console");
    let web = module.read_target(&web_key).unwrap();
    let external = format!("{}\n<!-- outside -->", web.text);
    fs::write(&web.path, &external).unwrap();
    assert!(module.save(&web.text, &web.revision).is_err());
    assert_eq!(fs::read_to_string(&web.path).unwrap(), external);
    let latest = module.read_target(&web_key).unwrap();
    module.save(&web.text, &latest.revision).unwrap();
    assert_eq!(module.read().unwrap().revision, server.revision);
    let missing = module.read_log(&kind, None).unwrap();
    assert!(!missing.exists && missing.cursor.is_none());
    let file = missing.path;
    assert!(file.ends_with("logs/catalina.out"));
    let untouched = file.with_file_name("localhost_access_log.2026-12-24.txt");
    fs::write(&untouched, b"access").unwrap();
    fs::write(&file, format!("{}\nfirst\n", "z".repeat(2 * 1024 * 1024))).unwrap();
    let first = module.read_log(&kind, None).unwrap();
    assert!(first.text.ends_with("first\n") && first.text.len() < 2 * 1024 * 1024);
    fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .unwrap()
        .write_all(b"second\n")
        .unwrap();
    let appended = module.read_log(&kind, first.cursor.as_ref()).unwrap();
    assert!(!appended.reset);
    assert_eq!(appended.text, "second\n");
    let previous = appended.cursor.unwrap();
    fs::rename(&file, file.with_extension("old")).unwrap();
    fs::write(&file, b"rotated").unwrap();
    let rotated = module.read_log(&kind, Some(&previous)).unwrap();
    assert!(rotated.reset && rotated.text == "rotated");
    assert!(module.clear_confirmed(&kind, &previous.id).is_err());
    let current = rotated.cursor.unwrap();
    select(&module, &dirs[1].join("bin/catalina.sh"));
    assert!(module.clear_confirmed(&kind, &current.id).is_err());
    assert!(module.read_target(&web_key).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"rotated");
    select(&module, &bin);
    assert_eq!(
        module
            .clear_confirmed(&kind, &current.id)
            .unwrap()
            .cursor
            .unwrap()
            .offset,
        0
    );
    assert!(fs::read(&file).unwrap().is_empty());
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&untouched, &file).unwrap();
    assert!(module.read_log(&kind, None).is_err());
    assert!(module.clear_confirmed(&kind, &current.id).is_err());
    assert_eq!(fs::read(&untouched).unwrap(), b"access");
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires Tomcat 9 and 10 in FLYENV_TEST_TOMCAT and a JDK"]
fn discovery_rechecks_changed_jar_and_deduplicates_path() {
    use std::{os::unix::fs::symlink, time::Instant};
    let dirs: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    let bin = dirs[0].join("bin/catalina.sh");
    if env::var_os("TOMCAT_PROBE_CHILD").is_none() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let alias = root.join("alias");
        fs::create_dir(&alias).unwrap();
        symlink(dirs[0].join("bin"), root.join("first")).unwrap();
        fs::write(alias.join("tc9"), format!("\"{}\" $@\n", bin.display())).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "discovery_rechecks_changed_jar_and_deduplicates_path",
                "--nocapture",
            ])
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", &root)
            .env("TOMCAT_PROBE_CHILD", "1")
            .env(
                "PATH",
                format!(
                    "{}/first:{}/bin:/usr/bin:/bin",
                    root.display(),
                    dirs[1].display()
                ),
            )
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let copy = root.join("test copy");
    for file in [
        "bin/catalina.sh",
        "bin/setclasspath.sh",
        "bin/version.sh",
        "bin/bootstrap.jar",
        "lib/catalina.jar",
    ] {
        fs::create_dir_all(copy.join(file).parent().unwrap()).unwrap();
        fs::copy(dirs[1].join(file), copy.join(file)).unwrap();
    }
    let module = open(&root);
    let mut input = dirs.clone();
    input.push(copy.clone());
    let probe = |name: &str| {
        let start = Instant::now();
        let report = module
            .scan_report_in_batch(&input, &Default::default())
            .unwrap();
        println!(
            "{name} {:?} verified={} failures={}",
            start.elapsed(),
            report.items.len(),
            report.issues.len()
        );
        let rows: Vec<_> = report.items.iter().filter(|row| row.bin == bin).collect();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].in_path);
        assert_eq!(rows[0].aliases, ["tc9"]);
        assert!(
            report
                .items
                .iter()
                .position(|r| r.install_dir == dirs[1])
                .unwrap()
                < report.items.iter().position(|r| r.bin == bin).unwrap()
        );
        report
    };
    for name in ["cold", "warm"] {
        assert!(
            probe(name)
                .items
                .iter()
                .any(|row| row.install_dir == copy && row.version.starts_with("10."))
        );
    }
    let jar = copy.join("lib/catalina.jar");
    fs::write(&jar, b"bad jar").unwrap();
    let broken = probe("corrupt");
    assert!(!broken.items.iter().any(|row| row.install_dir == copy));
    assert!(
        broken
            .issues
            .iter()
            .any(|row| row.install_dir == copy && row.error.code == "version")
    );
    fs::copy(dirs[0].join("lib/catalina.jar"), jar).unwrap();
    assert!(
        probe("repair")
            .items
            .iter()
            .any(|row| row.install_dir == copy && row.version.starts_with("9."))
    );
}

#[test]
#[ignore = "requires official Tomcat 10.1.63 and a JDK"]
fn interrupted_base_keeps_previous_choice_until_retry() {
    let home = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .last()
        .unwrap()
        .canonicalize()
        .unwrap();
    let bin = home.join("bin/catalina.sh");
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let previous = root.join("old base");
    let next = root.join("new base");
    let conf = next.join("conf");
    let blocked = conf.join("web.xml");
    let server = conf.join("server.xml");
    let context = conf.join("context.xml");
    fs::create_dir(&previous).unwrap();
    fs::create_dir_all(&blocked).unwrap();
    fs::write(&context, "<Context><!--existing--></Context>").unwrap();
    let module = open(&root);
    module.scan(std::slice::from_ref(&home)).unwrap();
    select(&module, &bin);
    module
        .picked_service_data_directory(&bin, &previous)
        .unwrap();
    let old = module.read().unwrap();
    assert_eq!(old.path, previous.join("conf/server.xml"));
    let receipt = root.join("tomcat/bases.json");
    let saved = fs::read(&receipt).unwrap();
    assert!(module.picked_service_data_directory(&bin, &next).is_err());
    assert_eq!(fs::read(&receipt).unwrap(), saved);
    assert!(!server.exists());
    assert_eq!(module.read().unwrap().revision, old.revision);
    let partial = conf.join("catalina.properties");
    let stamp = fs::metadata(&partial).unwrap().modified().unwrap();
    drop(module);
    let reopened = open(&root);
    reopened.scan(std::slice::from_ref(&home)).unwrap();
    assert_eq!(reopened.read().unwrap().path, old.path);
    fs::remove_dir(&blocked).unwrap();
    reopened.picked_service_data_directory(&bin, &next).unwrap();
    assert_eq!(reopened.read().unwrap().path, server);
    assert_eq!(
        fs::read_to_string(&context).unwrap(),
        "<Context><!--existing--></Context>"
    );
    assert_eq!(fs::metadata(&partial).unwrap().modified().unwrap(), stamp);
    assert_eq!(
        fs::read(&blocked).unwrap(),
        fs::read(home.join("conf/web.xml")).unwrap()
    );
    assert_eq!(fs::read_to_string(&old.path).unwrap(), old.text);
    assert!(reopened.save(&old.text, &old.revision).is_err());
    // An existing server.xml is the original completion marker. Do not refill
    // the rest of a user's hand-maintained tree when the directory is picked again.
    fs::remove_file(&blocked).unwrap();
    reopened.picked_service_data_directory(&bin, &next).unwrap();
    assert!(!blocked.exists());
    assert_eq!(reopened.read().unwrap().path, server);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Checked 10.1.63 FLYENV_TOMCAT_ARCHIVE and JAVA_HOME"]
fn removal_only_stops_the_original_running_distribution() {
    use flyenv_core::download::{TransferState, github_release::CACHE};
    use flyenv_module_api::module::VersionProvider;
    use std::time::{Duration, Instant};

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let version = "10.1.63";
    let install = |app: &Path| {
        fs::create_dir(app).unwrap();
        let module = open(app);
        let cache = app.join("tomcat/cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join(CACHE), r#"["10.1.63"]"#).unwrap();
        fs::copy(
            env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap(),
            cache.join("tomcat-10.1.63.tar.gz"),
        )
        .unwrap();
        assert!(!module.catalog().unwrap()[0].installed);
        module.install(version).unwrap();
        let limit = Instant::now() + Duration::from_secs(30);
        loop {
            let state = module.progress().unwrap();
            assert_eq!(state.bytes, 0);
            match state.state {
                TransferState::Installed => break,
                TransferState::Installing
                | TransferState::Downloading
                | TransferState::Verifying
                    if Instant::now() < limit =>
                {
                    std::thread::sleep(Duration::from_millis(20))
                }
                _ => panic!("{state:?}"),
            }
        }
        (module, app.join("tomcat/packages/tomcat-10.1.63"))
    };
    let (module, a) = install(&root.join("a"));
    let (peer, b) = install(&root.join("b"));
    drop(peer);
    let token = || {
        module
            .catalog()
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap()
    };
    let original = token();
    let bin = a.join("bin/catalina.sh");
    module.scan(&[]).unwrap();
    select(&module, &bin);
    let initial = module.read().unwrap();
    let port = private_port().local_addr().unwrap().port();
    let xml = initial
        .text
        .replace("port=\"8080\"", &format!("port=\"{port}\""));
    module.save(&xml, &initial.revision).unwrap();
    let base = module.service_data_directory(&bin).unwrap();
    let jsp = base.join("webapps/ROOT/index.jsp");
    fs::create_dir_all(jsp.parent().unwrap()).unwrap();
    fs::write(&jsp, "Owned JSP").unwrap();
    let pid = module
        .control(ServiceAction::Start, Some(&bin))
        .unwrap()
        .pid
        .unwrap();
    assert_eq!(request(port), "Owned JSP");
    let moved = root.join("moved");
    fs::rename(&a, &moved).unwrap();
    fs::rename(&b, &a).unwrap();
    let replacement = token();
    assert_ne!(original, replacement);
    module.scan(&[]).unwrap();
    assert!(
        module
            .uninstall_confirmed(version, Some(&replacement))
            .is_err()
    );
    assert_eq!(module.status().unwrap().pid, Some(pid));
    assert!(bin.is_file());
    fs::rename(&a, &b).unwrap();
    fs::rename(&moved, &a).unwrap();
    assert_eq!(request(port), "Owned JSP");
    module.uninstall_confirmed(version, Some(&token())).unwrap();
    assert!(module.status().unwrap().pid.is_none());
    assert!(!a.exists() && b.join("bin/catalina.sh").is_file());
    assert_eq!(
        fs::read_to_string(base.join("conf/server.xml")).unwrap(),
        xml
    );
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
    println!("Preserved PID {pid} on replacement and released {port} after original removal");
}
