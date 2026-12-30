use super::*;
use flyenv_platform::version_cache::Fingerprint;
use std::{env, fs, os::unix::fs::PermissionsExt, process::Command};

fn executable(path: &Path, body: &str) -> Result<()> {
    fs::write(path, format!("#!/bin/sh\n{body}\n"))?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[test]
fn macports_uses_the_selected_fpm_series_and_companion_config() -> Result<()> {
    const CHILD: &str = "FLYENV_TEST_PHP_EXTENSION_PORT";
    if let Some(manager) = env::var_os(CHILD) {
        return query_fixture(Path::new(&manager));
    }
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let port = root.join("port");
    executable(
        &port,
        r#"
[ "$#" = 4 ] && [ "$1" = search ] && [ "$2" = --name ] &&
    [ "$3" = --line ] && [ "$4" = php84- ] || exit 42
echo search >> "$0.calls"
printf 'php84-fpm\t8.4\tlang www\nphp84-xdebug\t3.4\tphp\nphp84-mysql\t8.4\tphp\nphp83-intl\t8.3\tphp\n'
"#,
    )?;
    let status = Command::new(env::current_exe()?)
        .args([
            "--exact",
            "extension_catalog::tests::macports_uses_the_selected_fpm_series_and_companion_config",
            "--nocapture",
        ])
        .env(CHILD, &port)
        .env("HOME", &root)
        .env("PATH", &root)
        .status()?;
    assert!(status.success());
    assert_eq!(
        fs::read_to_string(root.join("port.calls"))?,
        "search\nsearch\n"
    );
    Ok(())
}

fn query_fixture(manager: &Path) -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let module = PhpModule::new(
        &root,
        VersionCache::new(root.clone()).into(),
        Default::default(),
    )?;
    let prefix = root.join("MacPorts fixture");
    let bin = prefix.join("sbin/php-fpm84");
    let config = prefix.join("bin/php-config84");
    let extensions = prefix.join("lib/extensions");
    fs::create_dir_all(prefix.join("sbin"))?;
    fs::create_dir_all(prefix.join("bin"))?;
    fs::create_dir_all(&extensions)?;
    executable(&bin, "echo 'PHP 8.4.23 (fpm-fcgi)'")?;
    executable(
        &config,
        r#"[ "$#" = 1 ] && [ "$1" = --extension-dir ] || exit 43
printf '%s\n' "${0%/*}/../lib/extensions""#,
    )?;
    fs::write(extensions.join("mysqli.so"), "")?;
    fs::write(extensions.join("xdebug.so.old"), "")?;
    lock(&module.verified)?.insert(
        bin.clone(),
        discovery::Install {
            version: "8.4.23".into(),
            prefix,
            source: "MacPorts",
            fingerprint: Fingerprint::read(&bin)?,
            #[cfg(target_os = "macos")]
            cli_fingerprint: None,
        },
    );
    let fetch = |list| {
        module.extension_catalog(Query {
            bin: bin.clone(),
            list,
        })
    };
    let initial = fetch(false)?;
    assert!(matches!(initial.source, Source::Port));
    assert!(initial.rows.is_empty());
    assert!(!manager.with_extension("calls").exists());

    let result = fetch(true)?;
    assert_eq!(Path::new(&result.manager_path), manager);
    assert!(!result.elevated);
    assert!(result.missing_tap.is_empty());
    assert_eq!(result.rows.len(), 2);
    assert_eq!(result.rows[1].lib_name, "php84-mysql");
    assert!(result.rows[0].zend);
    assert_eq!(module.extension_files(&bin)?.files, ["mysqli.so"]);
    fs::rename(extensions.join("mysqli.so"), extensions.join("xdebug.so"))?;
    assert_eq!(module.extension_files(&bin)?.files, ["xdebug.so"]);
    assert_eq!(
        fs::read_to_string(manager.with_extension("calls"))?,
        "search\n"
    );
    fs::remove_file(config)?;
    assert_eq!(fetch(true)?.rows.len(), 2);
    assert!(module.extension_files(&bin).is_err());
    Ok(())
}

#[test]
#[ignore = "read-only PHP 8.4 query requires brew on PATH and shivammathur/extensions already tapped"]
fn local_brew_search_php84() -> Result<()> {
    // Verify the real catalog query only. No PHP installation in the Cellar is required.
    let output = Command::new("brew")
        .arg("--cellar")
        .env("HOMEBREW_NO_AUTO_UPDATE", "1")
        .env("HOMEBREW_NO_ANALYTICS", "1")
        .output()?;
    assert!(output.status.success());
    let cellar = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()).canonicalize()?;
    let found = related::search(Search::Formula {
        tap: TAP,
        pattern: r"/shivammathur\/extensions\/[\s\S]+8.4$/",
        installation: &cellar,
    })?;
    assert!(
        found.missing_tap.is_none(),
        "requires an existing {TAP} tap"
    );
    let rows = parse(PackageSource::Brew, "8.4", &found.output);
    assert!(
        rows.iter()
            .any(|r| r.lib_name == "shivammathur/extensions/xdebug@8.4" && r.zend)
    );
    assert!(
        rows.iter()
            .any(|r| r.name == "pecl_http" && r.soname == "http.so")
    );
    eprintln!(
        "Homebrew PHP 8.4: {} rows from {} lines",
        rows.len(),
        found.output.lines().count()
    );
    Ok(())
}

#[test]
#[ignore = "read-only PHP 8.4 query requires MacPorts and a local ports index"]
fn local_port_search_php84() -> Result<()> {
    let found = related::search(Search::Port { prefix: "php84-" })?;
    let rows = parse(PackageSource::Port, "8.4", &found.output);
    assert!(
        rows.iter()
            .any(|r| r.lib_name == "php84-mysql" && r.soname == "mysqli.so")
    );
    assert!(
        rows.iter()
            .any(|r| r.name == "postgresql" && r.soname == "pgsql.so")
    );
    assert!(!rows.iter().any(|r| r.name == "fpm"));
    eprintln!(
        "MacPorts PHP 8.4: {} rows from {} lines",
        rows.len(),
        found.output.lines().count()
    );
    Ok(())
}

#[test]
fn redis_loaders_follow_installed_formula_and_php_series() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let opt = temp.path().join("opt");
    for name in ["igbinary", "msgpack", "phpredis"] {
        let dir = opt.join(format!("{name}@8.7"));
        fs::create_dir_all(&dir)?;
        fs::write(dir.join(format!("{name}.so")), "")?;
    }
    assert!(redis_dependencies(temp.path(), "8.7").is_empty());
    fs::write(
        opt.join("phpredis@8.7/INSTALL_RECEIPT.json"),
        r#"{"runtime_dependencies":[
        {"full_name":"shivammathur/extensions/igbinary@8.7"},
        {"full_name":"shivammathur/extensions/msgpack@8.6"},
        {"full_name":"another/tap/msgpack@8.7"}
    ]}"#,
    )?;
    assert_eq!(
        redis_dependencies(temp.path(), "8.7"),
        [opt.join("igbinary@8.7/igbinary.so").to_str().unwrap()]
    );
    Ok(())
}
