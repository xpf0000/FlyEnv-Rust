use super::*;
use std::os::unix::fs::symlink;

fn fixture(root: &Path) -> Result<(OpenSearchModule, Install)> {
    let dist = root.join("cellar/搜索 服务");
    let home = dist.join("libexec");
    let bin = dist.join("bin/opensearch");
    for path in [&home, &dist] {
        fs::create_dir_all(path.join("bin"))?;
        fs::write(path.join("bin/opensearch"), b"original")?;
    }
    fs::create_dir(root.join("etc"))?;
    symlink(root.join("etc"), home.join("config"))?;
    let mut install = Install::identify(&bin, &dist)?;
    install.version = "3.9.0".into();
    let module = OpenSearchModule::new(
        root,
        Arc::new(VersionCache::new(root.join("cache"))),
        Default::default(),
    )?;
    lock(&module.verified)?.insert(bin.clone(), install.clone());
    module.save_preferences(VersionPreferences {
        selected: bin.to_string_lossy().into_owned(),
        ..Default::default()
    })?;
    Ok((module, install))
}

#[test]
fn desktop_tls_defaults_follow_server_not_the_application_profile() -> Result<()> {
    use std::env;
    // Desktop path selection is process-wide. Keep the real profile and
    // authority completely outside this test, including the missing-CA case.
    const CHILD: &str = "FLYENV_OPENSEARCH_CA_FIXTURE";
    if env::var_os(CHILD).is_none() {
        let test = tempfile::Builder::new()
            .prefix("flyenv-opensearch-ca-")
            .tempdir()?;
        let base = test.path().canonicalize()?;
        let status = Command::new(env::current_exe()?)
            .args([
                "desktop_tls_defaults_follow_server_not_the_application_profile",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("HOME", &base)
            .env("ZDOTDIR", &base)
            .env("FLYENV_DATA_ROOT", base.join("Data"))
            .env_remove("FLYENV_POC_HOME")
            .env_remove("PORTABLE_EXECUTABLE_DIR")
            .current_dir(&base)
            .status()?;
        assert!(status.success() && base.join("passed").is_file());
        return Ok(());
    }
    let base = env::current_dir()?;
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-opensearch-ca-")
    );
    assert_eq!(env::var_os("HOME").unwrap(), base.as_os_str());
    let root = flyenv_platform::paths::macos_default_root(&base);
    let (module, install) = fixture(&root)?;
    let ca = base.join("Data/server/CA");
    let check = || -> Result<()> {
        let target = serde_json::to_value(module.target(&install.bin)?).unwrap();
        assert_eq!(
            target["caCert"],
            serde_json::json!(ca.join("FlyEnv-Root-CA.crt"))
        );
        assert_eq!(
            target["caKey"],
            serde_json::json!(ca.join("FlyEnv-Root-CA.key"))
        );
        Ok(())
    };
    check()?;
    assert!(!ca.exists());
    for dir in [&ca, &root.join("CA")] {
        fs::create_dir_all(dir)?;
        fs::write(dir.join("FlyEnv-Root-CA.crt"), "path check only")?;
    }
    check()?;
    fs::write(base.join("passed"), "")?;
    Ok(())
}

#[test]
fn linked_config_rejects_retarget_and_engine_replacement() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let (module, install) = fixture(&root)?;
    assert!(!module.development(&install.bin, None)?);
    {
        let _guard = lock(&module.files)?;
        assert!(module.development(&install.bin, Some(true)).is_err());
    }
    module.development(&install.bin, Some(true))?;
    assert!(module.development(&install.bin, None)?);
    let doc = module.read()?;
    let root_config = install.home.parent().unwrap().join("config");
    fs::create_dir(&root_config)?;
    fs::write(root_config.join("jvm.options"), "-Xms512m")?;
    let jvm = format!("{}:jvm.options", doc.revision.split(':').next().unwrap());
    let fallback = module.read_target(&jvm)?;
    assert_eq!(fallback.text, "-Xms512m");
    fs::write(install.config.join("jvm.options"), "-Xms512m")?;
    assert!(module.save("-Xms1g", &fallback.revision).is_err());
    let link = install.home.join("config");
    fs::remove_file(&link)?;
    assert!(module.development(&install.bin, Some(false)).is_err());
    assert!(!link.exists());
    fs::create_dir(root.join("other"))?;
    symlink(root.join("other"), &link)?;
    assert!(module.save("", &doc.revision).is_err());
    assert!(module.development(&install.bin, Some(false)).is_err());
    assert!(!link.join("opensearch.yml").exists());
    fs::remove_file(&link)?;
    symlink(root.join("etc"), &link)?;
    assert_eq!(module.read()?.text, doc.text);
    fs::write(install.home.join("bin/opensearch"), b"replacement")?;
    assert!(module.read().is_err());
    Ok(())
}

#[test]
fn log_rotation_and_selection_guard_destructive_actions() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let (module, install) = fixture(&temp.path().canonicalize()?)?;
    fs::write(
        install.config.join("opensearch.yml"),
        "cluster.name: 'local'\npath.logs: test logs\n",
    )?;
    let logs = install.home.join("test logs");
    fs::create_dir(&logs)?;
    let file = logs.join("local.log");
    let names = install.log_files()?;
    assert_eq!(names[0].1, file);
    assert_eq!(names.len(), 4);
    fs::write(&file, "first")?;
    let key = format!(
        "{}:local.log",
        module.read()?.revision.split(':').next().unwrap()
    );
    let chunk = module.read_log(&key, None)?;
    assert_eq!(chunk.text, "first");
    let cursor = chunk.cursor.unwrap();
    fs::rename(&file, logs.join("old.log"))?;
    fs::write(&file, "second")?;
    assert!(module.clear_confirmed(&key, &cursor.id).is_err());
    let next = module.read_log(&key, Some(&cursor))?;
    assert!(next.reset);
    assert_eq!(next.text, "second");
    let doc = module.read()?;
    module.save_preferences(Default::default())?;
    assert!(module.save("changed", &doc.revision).is_err());
    assert!(module.clear(&key).is_err());
    assert_eq!(fs::read_to_string(file)?, "second");
    Ok(())
}
