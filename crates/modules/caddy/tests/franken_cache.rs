#![cfg(target_os = "macos")]

use flyenv_caddy::frankenphp;
use flyenv_core::download::{Progress, TransferState, github_release};
use flyenv_module_api::module::{InstallationProvider, SoftwareModule, VersionProvider};
use flyenv_platform::version_cache::VersionCache;
use flyenv_shared::Result;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

fn install(provider: &dyn VersionProvider) -> Result<Progress> {
    provider.install("1.10.1")?;
    let start = Instant::now();
    loop {
        let p = provider.progress()?;
        if matches!(p.state, TransferState::Error | TransferState::Installed) {
            return Ok(p);
        }
        assert!(start.elapsed() < Duration::from_secs(30), "{p:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn attributes(file: &Path) -> Result<String> {
    let output = Command::new("/usr/bin/xattr").arg(file).output()?;
    assert!(output.status.success(), "{output:?}");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn linked_cache_fails_before_publish_then_retries_without_inheriting_quarantine() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = frankenphp::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let provider = module.versions().expect("FrankenPHP static versions");
    let cache = root.join("frankenphp/cache");
    fs::create_dir_all(&cache)?;
    fs::write(cache.join(github_release::CACHE), r#"["1.10.1"]"#)?;
    let source = cache.join("frankenphp-1.10.1");
    if let Some(bin) = std::env::var_os("FLYENV_TEST_FRANKENPHP_1101") {
        fs::copy(bin, &source)?;
    } else {
        fs::write(&source, b"#!/bin/sh\nexit 0\n")?;
    }
    let attr = "com.apple.quarantine";
    assert!(
        Command::new("/usr/bin/xattr")
            .args(["-w", attr, "0081;6652c900;FlyEnvTest;"])
            .arg(&source)
            .status()?
            .success()
    );
    assert!(attributes(&source)?.contains(attr));
    let alias = root.join("second-link");
    fs::hard_link(&source, &alias)?;
    let packages = root.join("frankenphp/packages");
    assert!(!provider.catalog()?[0].installed);
    let before = module.installation_revision();
    let failed = install(provider)?;
    assert_eq!(failed.state, TransferState::Error);
    assert!(
        failed
            .error
            .as_deref()
            .is_some_and(|e| e.contains("multiply linked")),
        "{failed:?}"
    );
    assert_eq!(failed.bytes, 0);
    assert_eq!(before, module.installation_revision());
    assert_eq!(fs::read_dir(&packages)?.count(), 0);
    assert!(attributes(&alias)?.contains(attr));
    fs::remove_file(alias)?;
    let retried = install(provider)?;
    assert_eq!(retried.state, TransferState::Installed);
    assert_eq!(retried.bytes, 0);
    assert!(retried.error.is_none());
    assert!(module.installation_revision() > before);
    let bin = packages.join("frankenphp-1.10.1/frankenphp");
    assert_eq!(bin.metadata()?.len(), source.metadata()?.len());
    assert_eq!(bin.metadata()?.permissions().mode() & 0o777, 0o755);
    assert!(attributes(&source)?.contains(attr));
    assert!(!attributes(&bin)?.contains(attr));
    assert!(provider.catalog()?[0].installed);
    eprintln!(
        "{} bytes: linked cache refused, offline retry installed 0755, quarantine retained only on cache",
        bin.metadata()?.len()
    );
    Ok(())
}

#[test]
fn split_output_replaces_truncated_component_cache() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let cache = Arc::new(VersionCache::new(root.clone()));
    let module = frankenphp::new(&root, cache.clone(), Arc::default())?;
    let dir = root.join("split streams");
    fs::create_dir(&dir)?;
    let bin = dir.join("frankenphp");
    fs::write(
        &bin,
        r#"#!/bin/sh
test "$1" = --version || exit 1
echo probe >> calls
printf 'FrankenPHP v1.10.1 (Homebrew) PHP 8.4.16 Caddy v2.10'
printf '.2 h1:fixture\n' >&2
"#,
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    cache.probe::<String, std::io::Error>(
        &bin,
        "frankenphp/components/1",
        || Ok(()),
        |_| true,
        |_| Ok("1.10.1 8.4.16 2.10".into()),
    )?;
    for _ in 0..2 {
        let rows = module.scan(std::slice::from_ref(&dir))?;
        let row = rows
            .iter()
            .find(|item| item.bin == bin)
            .expect("split banner");
        assert_eq!(row.version, "1.10.1");
        assert_eq!(row.components["php"], "8.4.16");
        assert_eq!(row.components["caddy"], "2.10.2");
    }
    assert_eq!(fs::read_to_string(dir.join("calls"))?, "probe\n");
    Ok(())
}

#[test]
fn copyable_bad_cache_is_published_but_not_selectable() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = frankenphp::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let provider = module.versions().unwrap();
    let cache = root.join("frankenphp/cache");
    fs::create_dir_all(&cache)?;
    fs::write(cache.join(github_release::CACHE), r#"["1.10.1"]"#)?;
    let bad = b"#!/bin/sh\necho 'FrankenPHP v1.10.1 PHP 8.4.16'\n";
    fs::write(cache.join("frankenphp-1.10.1"), bad)?;
    assert!(!provider.catalog()?[0].installed);
    let done = install(provider)?;
    assert_eq!(done.state, TransferState::Installed);
    assert_eq!(done.bytes, 0);
    let bin = root.join("frankenphp/packages/frankenphp-1.10.1/frankenphp");
    assert_eq!(fs::read(&bin)?, bad);
    let report = module.scan_report_in_batch(&[], &Default::default())?;
    assert!(!report.items.iter().any(|r| r.bin == bin));
    assert!(
        report
            .issues
            .iter()
            .any(|r| r.bin == bin && r.error.code == "version")
    );
    assert!(module.check_command_target(&bin).is_err());
    let row = provider.catalog()?.remove(0);
    assert!(row.installed);
    provider.uninstall_confirmed(&row.version, row.removal_identity.as_deref())?;
    assert!(!bin.exists());
    assert_eq!(fs::read(cache.join("frankenphp-1.10.1"))?, bad);
    Ok(())
}

#[test]
fn log_cursor_handles_split_utf8_truncate_rotation_and_wrong_selection() -> Result<()> {
    use flyenv_module_api::{module::LogProvider, preferences::VersionPreferences};
    use std::io::Write;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = frankenphp::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let bin = root.join("frankenphp-bin/frankenphp");
    fs::create_dir(bin.parent().unwrap())?;
    fs::write(
        &bin,
        b"#!/bin/sh\necho 'FrankenPHP v1.10.1 PHP 8.4.16 Caddy v2.10.2 h1:fixture'\n",
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let dirs = vec![bin.parent().unwrap().to_owned()];
    assert!(module.scan(&dirs)?.iter().any(|row| row.bin == bin));
    let kind = "out:1.10.1";
    let dir = root.join("frankenphp");
    let out = dir.join("frankenphp-1.10.1-start-out.log");
    let error = dir.join("frankenphp-1.10.1-start-error.log");
    let unrelated = dir.join("frankenphp-1.12.2-start-out.log");
    fs::write(&unrelated, "other version")?;
    fs::write(&error, "stderr")?;
    assert!(module.read_log(kind, None).is_err());
    module
        .preferences()
        .unwrap()
        .save_preferences(VersionPreferences {
            dirs,
            selected: bin.to_str().unwrap().into(),
            ..Default::default()
        })?;
    assert!(!module.read_log(kind, None)?.exists);
    assert!(module.read_log("out:1.12.2", None).is_err());
    fs::write(&out, "日志".repeat(100_000))?;
    let first = module.read_log(kind, None)?;
    assert!(first.text.ends_with("日志") && !first.text.contains('�'));
    let mut file = fs::OpenOptions::new().append(true).open(&out)?;
    let suffix = "尾".as_bytes();
    file.write_all(&suffix[..2])?;
    let pending = module.read_log(kind, first.cursor.as_ref())?;
    assert!(pending.text.is_empty() && !pending.reset);
    file.write_all(&suffix[2..])?;
    let complete = module.read_log(kind, pending.cursor.as_ref())?;
    assert_eq!(complete.text, "尾");
    fs::write(&out, "truncated")?;
    let changed = module.read_log(kind, complete.cursor.as_ref())?;
    assert!(changed.reset && changed.text == "truncated");
    let old = dir.join("rotated");
    fs::rename(&out, &old)?;
    fs::write(&out, "new file")?;
    assert!(
        module
            .clear_confirmed(kind, &changed.cursor.unwrap().id)
            .is_err()
    );
    let current = module.read_log(kind, None)?;
    assert_eq!(current.text, "new file");
    module.clear_confirmed(kind, &current.cursor.unwrap().id)?;
    assert!(fs::read(out)?.is_empty());
    assert_eq!(fs::read(old)?, b"truncated");
    assert_eq!(fs::read(error)?, b"stderr");
    assert_eq!(fs::read(unrelated)?, b"other version");
    Ok(())
}

#[test]
fn process_cache_reprobes_only_the_replaced_executable() -> Result<()> {
    const CHILD: &str = "FLYENV_FRANKENPHP_CACHE_CHILD";
    if let Some(tmp) = std::env::var_os(CHILD) {
        let root = Path::new(&tmp);
        assert!(root.join("test-fixture").is_file());
        let cache = Arc::new(VersionCache::new(root.join("data")));
        let module = frankenphp::new(&root.join("data"), cache.clone(), Arc::default())?;
        let dirs = [root.join("fixed"), root.join("changing")];
        let scan = module.scan(&dirs)?;
        for dir in &dirs {
            let version = fs::read_to_string(dir.join("expected"))?;
            assert_eq!(
                scan.iter()
                    .filter(|row| row.bin == dir.join("frankenphp") && row.version == version)
                    .count(),
                1
            );
        }
        cache.flush()?;
        return Ok(());
    }
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    fs::write(root.join("test-fixture"), "")?;
    let replace = |name: &str, version: &str| -> Result<()> {
        let dir = root.join(name);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("expected"), version)?;
        let staged = dir.join("next");
        fs::write(
            &staged,
            format!(
                "#!/bin/sh\ntest \"$1\" = --version || exit 1\necho probe >> count\necho 'FrankenPHP v{version} PHP 8.4.16 Caddy v2.10.2 h1:fixture'\n"
            ),
        )?;
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))?;
        fs::rename(staged, dir.join("frankenphp"))?;
        Ok(())
    };
    replace("fixed", "1.10.1")?;
    replace("changing", "1.10.2")?;
    for step in 0..3 {
        if step == 2 {
            replace("changing", "1.10.3")?;
        }
        let mut child = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "process_cache_reprobes_only_the_replaced_executable",
            ])
            .env(CHILD, &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("HOME", &root)
            .env("PATH", "/usr/bin:/bin")
            .spawn()?;
        assert!(child.wait()?.success());
        let counts = [
            fs::read_to_string(root.join("fixed/count"))?
                .lines()
                .count(),
            fs::read_to_string(root.join("changing/count"))?
                .lines()
                .count(),
        ];
        eprintln!("pid {} counts {counts:?}", child.id());
        assert_eq!(counts, [1, if step == 2 { 2 } else { 1 }]);
    }
    Ok(())
}
