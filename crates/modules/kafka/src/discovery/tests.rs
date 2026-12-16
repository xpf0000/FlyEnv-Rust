use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Arc,
};

fn executable(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn fixture(path: &Path, release: Option<&str>) -> Result<PathBuf> {
    fs::create_dir_all(path.join("bin"))?;
    let bin = path.join(packages::BIN);
    executable(&bin, "#!/bin/sh\nexit 1\n")?;
    if let Some(v) = release {
        let libs = path.join("libs");
        fs::create_dir(&libs)?;
        for prefix in ["kafka_2.13", "kafka-clients"] {
            fs::write(libs.join(format!("{prefix}-{v}.jar")), "")?;
        }
    }
    Ok(bin)
}

#[test]
fn only_original_kafka_release_jars_match() {
    for (name, expected) in [
        ("kafka_2.11-3.4.jar", Some("3.4")),
        ("kafka-clients-3.7.0.1.jar", Some("3.7.0.1")),
        ("kafka_2.13-4.3.0-SNAPSHOT.jar", None),
        ("kafka_3.1-4.0.0.jar", None),
        ("kafka-clients-4.0.0-test.jar", None),
        ("kafka-clients-4.1.2.3.4.jar", None),
        ("kafka_2.-4.1.0.jar", None),
        ("kafka-clients-4.jar", None),
    ] {
        assert_eq!(jar_version(Path::new(name)), expected, "{name}");
    }
}

#[test]
fn both_app_layouts_hot_install_and_one_broken_row() -> Result<()> {
    // Keep the platform discovery environment independent of a developer's
    // FlyEnv data directory. The child also exercises shared DirectoryBatch.
    let Some(root) = std::env::var_os("FLYENV_TEST_KAFKA_DISCOVERY") else {
        let temp = tempfile::tempdir()?;
        let path = temp.path().canonicalize()?;
        let status = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "discovery::tests::both_app_layouts_hot_install_and_one_broken_row",
            ])
            .env("HOME", &path)
            .env("FLYENV_TEST_KAFKA_DISCOVERY", &path)
            .env_remove("FLYENV_DATA_ROOT")
            .env("PATH", "/usr/bin:/bin")
            .status()?;
        assert!(status.success() && path.join("verified").exists());
        return Ok(());
    };
    let root = PathBuf::from(root);
    let kafka = KafkaModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
        Arc::new(|_| Ok(Vec::new())),
    )?;
    let outside = root.join("outside");
    let foreign = fixture(&outside, None)?;
    executable(
        &foreign.with_file_name("kafka-topics.sh"),
        "#!/bin/sh\ntouch invoked\necho 9.9.9\n",
    )?;
    let packages = kafka.owner.create_subdirectory(Path::new("packages"))?;
    symlink(&outside, packages.join("9.9.9"))?;
    let first = kafka.scan_report_in_batch(&[], &Default::default())?;
    assert!(!first.items.iter().any(|row| row.bin == foreign));
    assert!(!outside.join("bin/invoked").exists());
    let app = root.join("app");
    let legacy = fixture(&app.join("static-kafka-4.3.1"), Some("4.3.1"))?;
    let batch = DirectoryBatch::default();
    let first = kafka.scan_report_in_batch(&[], &batch)?;
    assert!(first.items.iter().any(|row| row.bin == legacy));
    let current = fixture(&app.join("kafka/4.2.1"), Some("4.2.1"))?;
    let alias = root.join("alias");
    symlink(app.join("kafka/4.2.1"), &alias)?;
    let rows = kafka.scan_report_in_batch(&[alias], &batch)?;
    let versions: Vec<_> = rows
        .items
        .iter()
        .filter(|row| row.bin.starts_with(&app))
        .map(|row| (row.version.as_str(), row.components["num"].as_str()))
        .collect();
    assert_eq!(versions, [("4.3.1", "43"), ("4.2.1", "42")]);
    assert!(rows.issues.iter().all(|row| !row.bin.starts_with(&app)));
    assert_eq!(kafka.verified_version(&current)?, "4.2.1");
    assert!(kafka.external_installed("4.3.1"));
    assert!(!packages::owned_bin(&kafka.owner, &legacy));
    let broken = fixture(&app.join("static-kafka-broken"), None)?;
    let partial = kafka.scan_report_in_batch(&[], &batch)?;
    assert!(partial.issues.iter().any(|row| row.bin == broken));
    assert!(partial.items.iter().any(|row| row.bin == legacy));
    assert!(!kafka.bindings_ready.load(Ordering::Acquire));
    let jar = app.join("kafka/4.2.1/libs/kafka-clients-4.2.1.jar");
    fs::write(jar, "replaced")?;
    assert!(kafka.verified_version(&current).is_err());
    assert!(!kafka.external_installed("4.2.1"));
    assert!(batch.stats().hits > 0);
    fs::write(root.join("verified"), "")?;
    Ok(())
}

#[test]
fn cli_cache_survives_restart_but_launcher_and_jars_invalidate_it() -> Result<()> {
    if let Some(root) = std::env::var_os("FLYENV_TEST_KAFKA_CLI") {
        let root = PathBuf::from(root);
        let cache = VersionCache::new(root.clone());
        let control = scan::ScanControl::default();
        let permit = control.start()?;
        let entry = identify(
            &root.join(packages::BIN),
            false,
            &cache,
            &DirectoryBatch::default(),
            &permit,
        )?;
        fs::write(root.join("found"), entry.version)?;
        cache.flush()?;
        return Ok(());
    }
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let bin = fixture(&root, None)?;
    let topics = bin.with_file_name("kafka-topics.sh");
    let script = |version: &str| {
        format!(
            "#!/bin/sh\n[ \"$#:$1\" = '1:--version' ] || exit 9\necho run >> count\necho 'Kafka {version} (commit:fixture)'\n"
        )
    };
    executable(&topics, &script("3.9.1"))?;
    let run = |expected: &str, count: usize| -> Result<()> {
        let status = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "discovery::tests::cli_cache_survives_restart_but_launcher_and_jars_invalidate_it",
            ])
            .env("FLYENV_TEST_KAFKA_CLI", &root)
            .status()?;
        assert!(status.success());
        assert_eq!(fs::read_to_string(root.join("found"))?, expected);
        assert_eq!(
            fs::read_to_string(root.join("bin/count"))?.lines().count(),
            count
        );
        Ok(())
    };
    run("3.9.1", 1)?;
    run("3.9.1", 1)?;
    fs::write(&bin, "replaced launcher")?;
    run("3.9.1", 2)?;
    executable(&topics, &script("4.0.1"))?;
    run("4.0.1", 3)?;
    fs::create_dir(root.join("libs"))?;
    fs::write(root.join("libs/kafka_2.13-4.1.0.jar"), "")?;
    run("4.1.0", 3)
}
