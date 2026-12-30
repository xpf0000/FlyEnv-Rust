use super::*;
use std::fs;
pub(in crate::plugins) fn publish(
    c: &Catalog,
    id: &str,
    version: &str,
    flag: &str,
    content: &str,
) -> Result<bool> {
    let tmp = c.root.stage_install()?;
    assert_eq!(tmp.path().parent(), Some(c.root.path()));
    let base = tmp.path().join("new");
    fs::create_dir(&base)?;
    fs::write(base.join("plugin.json"),json!({"id":id,"name":id,"version":version,"apiVersion":1,"module":{"typeFlag":flag},"entry":{"render":"index.js"}}).to_string())?;
    fs::write(base.join("index.js"), content)?;
    let path = relative(&tmp)?.join("new");
    let item = MarketItem {
        id: id.into(),
        name: id.into(),
        version: version.into(),
        api_version: 1,
        description_en: String::new(),
        description_zh: String::new(),
        author: String::new(),
        artifact_url: String::new(),
        sha256: String::new(),
        official: true,
        source: "official".into(),
        installed: String::new(),
        compatible: true,
        enabled: true,
    };
    c.commit_package(&ModuleRegistry::default(), tmp, &path, &item)
}

#[test]
fn first_desktop_install_stages_and_publishes_only_in_the_missing_run_path() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let profile = home.join("user");
    fs::create_dir(&profile)?;
    let run = home.join("library/FlyEnv");
    let catalog = Catalog::test_desktop(&profile, &run);
    let registry = ModuleRegistry::default();
    assert!(catalog.read(&registry)?.items.is_empty());
    assert!(!run.exists());
    assert!(publish(&catalog, "example", "1.0.0", "demo", "entry")?);
    assert_eq!(
        fs::read(run.join("plugins/example/1.0.0/index.js"))?,
        b"entry"
    );
    assert!(run.join(".plugin-install-secret").is_file());
    assert!(run.join("plugins.json").is_file());
    assert_eq!(fs::read_dir(&profile)?.count(), 0);
    assert!(!fs::read_dir(&run)?.flatten().any(|item| {
        item.file_name()
            .to_string_lossy()
            .starts_with(".plugin-stage-")
    }));
    let reopened = Catalog::test_desktop(&profile, &run);
    assert_eq!(reopened.installed(&registry)?.len(), 1);
    Ok(())
}

#[test]
fn rejected_first_install_and_unknown_directory_do_not_break_the_catalog() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let c = Catalog::new(tmp.path());
    assert!(publish(&c, "example", "1.0.0", "application", "bad").is_err());
    assert!(c.sources()?.is_empty());
    assert!(!tmp.path().join("plugins/example").exists());
    c.change_source(
        parse(r#"{"url":"https://example.invalid/registry"}"#)?,
        true,
    )?;
    let unrelated = tmp.path().join("plugins/example");
    fs::create_dir(&unrelated)?;
    fs::write(unrelated.join("notes"), "user")?;
    assert!(publish(&c, "example", "1.0.0", "demo", "bad").is_err());
    assert_eq!(fs::read_to_string(unrelated.join("notes"))?, "user");
    Ok(())
}

#[test]
fn reinstall_rollback_update_and_uninstall_preserve_unowned_siblings() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let c = Catalog::new(root);
    let registry = ModuleRegistry::default();
    publish(&c, "example", "1.0.0", "demo", "old")?;
    c.edit(&registry, "example", Some(false))?;
    let prior = fs::read(root.join("plugins.json"))?;
    assert!(publish(&c, "example", "1.0.0", "application", "bad").is_err());
    assert_eq!(fs::read(root.join("plugins.json"))?, prior);
    let dir = root.join("plugins/example");
    assert_eq!(fs::read_to_string(dir.join("1.0.0/index.js"))?, "old");
    publish(&c, "example", "1.0.0", "demo", "new")?;
    assert_eq!(fs::read_to_string(dir.join("1.0.0/index.js"))?, "new");
    publish(&c, "example", "2.0.0", "next", "updated")?;
    assert_eq!(fs::read_to_string(dir.join("1.0.0/index.js"))?, "new");
    publish(&c, "example", "3.0.0", "next", "third")?;
    assert!(!dir.join("1.0.0").exists());
    assert_eq!(fs::read_to_string(dir.join("2.0.0/index.js"))?, "updated");
    let rows = Catalog::new(root).installed(&registry)?;
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].enabled);
    assert_eq!(rows[0].installed, "3.0.0");
    fs::write(dir.join("notes"), "preserved")?;
    c.edit(&registry, "example", None)?;
    assert_eq!(fs::read_to_string(dir.join("notes"))?, "preserved");
    assert!(!dir.join("2.0.0").exists());
    assert!(c.installed(&registry)?.is_empty());
    let saved = root.join("retained");
    fs::rename(&dir, &saved)?;
    fs::create_dir(&dir)?;
    assert!(publish(&c, "example", "3.0.0", "next", "bad").is_err());
    fs::remove_dir(&dir)?;
    fs::rename(&saved, &dir)?;
    fs::create_dir(dir.join("3.0.0"))?;
    assert!(publish(&c, "example", "3.0.0", "next", "bad").is_err());
    fs::remove_dir(dir.join("3.0.0"))?;
    publish(&Catalog::new(root), "example", "3.0.0", "next", "again")?;
    assert_eq!(fs::read_to_string(dir.join("notes"))?, "preserved");
    Ok(())
}

#[test]
fn identical_inflight_requests_share_failure_and_allow_retry() -> Result<()> {
    let operations = Operations::default();
    std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel();
        let operations = &operations;
        let task = scope.spawn(move || {
            operations.run("install".into(), move || {
                tx.send(()).unwrap();
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                while lock(&operations.flights)?["install"].strong_count() < 2 {
                    assert!(std::time::Instant::now() < deadline);
                    std::thread::yield_now();
                }
                Err(conflict())
            })
        });
        rx.recv().unwrap();
        assert!(
            operations
                .run("install".into(), || panic!("duplicate"))
                .is_err()
        );
        assert!(task.join().unwrap().is_err());
    });
    assert!(operations.run("install".into(), || Ok(true))?);
    Ok(())
}
