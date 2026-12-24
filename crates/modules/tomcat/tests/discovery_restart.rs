//! Count version probes in fresh processes without replacing the JDK.
#![cfg(target_os = "macos")]
use flyenv_module_api::module::InstallationProvider;
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_tomcat::TomcatModule;
use std::{env, fs, path::PathBuf, process::Command, sync::Arc, time::Instant};

#[test]
#[ignore = "requires Tomcat 9 and 10 in FLYENV_TEST_TOMCAT and an actual JDK"]
fn persisted_cache_reprobes_only_the_changed_distribution() {
    if let Some(profile) = env::var_os("TOMCAT_RESTART_ROOT") {
        let root = PathBuf::from(profile);
        assert_eq!(
            root.parent().unwrap(),
            env::temp_dir().canonicalize().unwrap()
        );
        assert!(
            root.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("flyenv-tomcat-cache-")
        );
        let cache = Arc::new(VersionCache::new(root.clone()));
        let module = TomcatModule::new(
            &root,
            cache.clone(),
            Arc::new(DiscoveryEnvironment::default()),
        )
        .unwrap();
        let dirs = [root.join("one"), root.join("two")];
        let start = Instant::now();
        let report = module
            .scan_report_in_batch(&dirs, &Default::default())
            .unwrap();
        let rows: Vec<_> = report
            .items
            .iter()
            .filter(|v| dirs.contains(&v.install_dir))
            .collect();
        let versions = rows.iter().map(|v| v.version.as_str()).collect::<Vec<_>>();
        assert_eq!(
            versions.join(","),
            env::var("TOMCAT_RESTART_EXPECT").unwrap()
        );
        assert!(report.issues.iter().all(|v| !dirs.contains(&v.install_dir)));
        println!(
            "{versions:?} {:?} total={}",
            start.elapsed(),
            report.items.len()
        );
        cache.flush().unwrap();
        return;
    }
    let tmp = tempfile::Builder::new()
        .prefix("flyenv-tomcat-cache-")
        .tempdir()
        .unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let sources = env::split_paths(&env::var_os("FLYENV_TEST_TOMCAT").unwrap()).collect::<Vec<_>>();
    for (target, source) in ["one", "two"].into_iter().zip(&sources) {
        let target = root.join(target);
        for file in [
            "bin/catalina.sh",
            "bin/setclasspath.sh",
            "bin/version.sh",
            "bin/bootstrap.jar",
            "lib/catalina.jar",
        ] {
            let path = target.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::copy(source.join(file), path).unwrap();
        }
    }
    let run = |label: &str, versions: &str| {
        let out = Command::new(env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "persisted_cache_reprobes_only_the_changed_distribution",
                "--nocapture",
            ])
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("PATH", "/usr/bin:/bin")
            .env("TOMCAT_RESTART_ROOT", &root)
            .env("TOMCAT_RESTART_EXPECT", versions)
            .env("FLYENV_VERSION_CACHE_METRICS", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{log}");
        let counts = ["hit", "miss", "invalidated"]
            .map(|name| log.matches(&format!("version-cache {name}")).count());
        println!(
            "{label} {counts:?} {}",
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.contains("total="))
                .unwrap()
        );
        counts
    };
    let versions = "10.1.63,9.0.120";
    let [hits, total, invalidated] = run("first", versions);
    assert!(total >= 3);
    assert_eq!((hits, invalidated), (0, 0));
    assert_eq!(run("restart", versions), [total, 0, 0]);
    fs::copy(
        sources[0].join("lib/catalina.jar"),
        root.join("two/lib/catalina.jar"),
    )
    .unwrap();
    let changed = "9.0.120,9.0.120";
    assert_eq!(run("new jar", changed), [total - 1, 1, 1]);
    assert_eq!(run("after repair", changed), [total, 0, 0]);
}
