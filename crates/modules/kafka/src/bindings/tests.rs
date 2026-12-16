use super::*;
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Arc,
};

fn row(home: &Path, version: &str) -> Installation {
    Installation {
        bin: home.join("bin/java"),
        version: version.into(),
        install_dir: home.into(),
        in_path: false,
        in_environment: false,
        source: "Custom".into(),
        components: Default::default(),
        aliases: vec![],
        paths: Default::default(),
    }
}

fn module(root: &Path, java: Vec<Installation>) -> Result<KafkaModule> {
    KafkaModule::new(
        root,
        Arc::new(VersionCache::new(root.to_owned())),
        Default::default(),
        Arc::new(move |_| Ok(java.clone())),
    )
}

fn java(home: &Path, version: &str) -> Result<()> {
    fs::create_dir_all(home.join("bin"))?;
    let launcher = home.join("bin/java");
    fs::write(
        &launcher,
        format!(
            "#!/bin/sh\n[ \"$#:$1\" = '1:-version' ] && [ \"$PWD\" = \"$JAVA_HOME/bin\" ] || exit 7\necho 'openjdk version \"{version}\"' >&2\n"
        ),
    )?;
    fs::set_permissions(launcher, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

fn fixture(kafka: &KafkaModule, dir: &Path) -> Result<PathBuf> {
    let bin = dir.join(crate::packages::BIN);
    fs::create_dir_all(dir.join("bin"))?;
    fs::create_dir_all(dir.join("libs"))?;
    fs::write(dir.join("libs/kafka-clients-4.3.1.jar"), "")?;
    fs::write(&bin, "#!/bin/sh\nexit 1\n")?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    crate::discovery::remember(kafka, &bin)?;
    Ok(bin)
}

#[test]
fn candidate_policy_filters_legacy_and_orders_by_major_release_and_path() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let mut fallback = row(Path::new("/legacy"), "unknown");
    fallback.components.insert("num".into(), "190".into());
    let kafka = module(
        &root,
        vec![
            row(Path::new("/old"), "1.8.0_292"),
            row(Path::new("/old16"), "16.0.2"),
            row(Path::new("/a"), "17.0.11"),
            row(Path::new("/c"), "17_0_9"),
            row(Path::new("/b"), "17.0.11+4"),
            row(Path::new("/new"), "21-ea"),
            fallback,
        ],
    )?;
    let data = kafka.java_bindings(JavaQuery::Refresh)?;
    let paths: Vec<_> = data
        .candidates
        .iter()
        .map(|c| c.home.to_str().unwrap())
        .collect();
    assert_eq!(paths, ["/new", "/legacy", "/a", "/b", "/c"]);
    assert!(!kafka.owner.path.join(FILE).exists());
    assert_eq!(
        key(Path::new(r"  /volume//kafka\bin/server/  ")),
        "/volume/kafka/bin/server"
    );
    Ok(())
}

#[test]
fn one_binding_per_bin_preserves_manual_and_missing_choices_until_complete_scan() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let first = root.join("jdk 17");
    let last = root.join("jdk 21");
    java(&first, "17.0.9")?;
    java(&last, "21.0.1")?;
    let kafka = module(&root, vec![row(&first, "17.0.9"), row(&last, "21.0.1")])?;
    let a = fixture(&kafka, &root.join("one"))?;
    let b = fixture(&kafka, &root.join("two"))?;
    let default = kafka.java_bindings(JavaQuery::Load)?;
    assert_eq!(default.bindings.len(), 2);
    assert_eq!(default.bindings[&key(&a)].java_major, 21);
    assert!(kafka.select_java(&a, Path::new("/arbitrary")).is_err());
    {
        let _busy = lock(&kafka.operation)?;
        assert!(matches!(kafka.select_java(&a, &first), Err(e) if e.code == "busy"));
    }
    kafka.select_java(&a, &first)?;
    assert_eq!(kafka.java_for_launch(&a)?, first);
    assert_eq!(kafka.java_for_launch(&b)?, last);
    let path = kafka.owner.path.join(FILE);
    let before = flyenv_platform::version_cache::Fingerprint::read(&path)?;
    kafka.java_bindings(JavaQuery::Load)?;
    assert!(flyenv_platform::version_cache::Fingerprint::read(&path)? == before);
    drop(kafka);
    let kafka = module(&root, vec![row(&last, "21.0.1")])?;
    fs::remove_file(first.join("bin/java"))?;
    let prior = kafka.java_bindings(JavaQuery::Load)?;
    assert_eq!(prior.bindings[&key(&a)].java_home, first);
    assert_eq!(prior.bindings.len(), 2);
    crate::discovery::remember(&kafka, &a)?;
    assert_eq!(kafka.java_bindings(JavaQuery::Refresh)?.bindings.len(), 2);
    kafka.bindings_ready.store(true, Ordering::Release);
    let reconciled = kafka.java_bindings(JavaQuery::Refresh)?;
    assert_eq!(reconciled.bindings.len(), 1);
    assert_eq!(reconciled.bindings[&key(&a)].java_major, 17);
    assert!(kafka.java_for_launch(&a).is_err());
    java(&first, "1.8.0_292")?;
    assert!(kafka.java_for_launch(&a).is_err());
    java(&first, "17.0.10")?;
    assert_eq!(kafka.java_for_launch(&a)?, first);
    Ok(())
}

#[test]
fn invalid_entries_do_not_hide_good_bindings_and_storage_failures_are_retryable() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let kafka = module(&root, vec![])?;
    let path = kafka.owner.path.join(FILE);
    let target = root.join("unrelated");
    fs::write(&target, "{}")?;
    symlink(&target, &path)?;
    assert!(kafka.java_bindings(JavaQuery::Load).is_err());
    fs::remove_file(&path)?;
    fs::write(&path, "{")?;
    assert!(kafka.java_bindings(JavaQuery::Load).is_err());
    fs::write(
        &path,
        serde_json::json!({
            "  /old//kafka\\bin/ ": {"javaHome": "/jdk", "javaMajor":"17"},
            "bad": {"javaHome": "  ", "javaMajor":17},
            "wrong": {"javaHome": "/jdk", "javaMajor":-1},
            "missing": {}
        })
        .to_string(),
    )?;
    let data = kafka.java_bindings(JavaQuery::Load)?;
    assert_eq!(data.bindings.len(), 1);
    assert_eq!(data.bindings["/old/kafka/bin"].java_major, 17);
    assert_eq!(fs::read_to_string(target)?, "{}");
    Ok(())
}
