#![cfg(target_os = "macos")]
use flyenv_nginx::NginxModule;
use flyenv_shared::{Result, managed::ManagedDirectory};
use std::{fs, os::unix::fs::symlink};

#[test]
fn interrupted_factory_keeps_private_files_and_only_publishes_main_last() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let directory = ManagedDirectory::open(&root, "nginx")?;
    let conf = directory.create_subdirectory("common/conf".as_ref())?;
    drop(directory);
    let main = conf.join("nginx.conf");
    let default = conf.join("nginx.conf.default");
    let mime = conf.join("mime.types");
    let blocked = conf.join("pathinfo.conf");
    let outside = root.join("outside");
    fs::write(&mime, "types { application/custom xyz; }")?;
    fs::write(&outside, "private")?;
    symlink(&outside, &blocked)?;
    assert!(NginxModule::open(root.clone()).is_err());
    assert!(!main.exists() && !default.exists());
    assert!(blocked.is_symlink());
    assert_eq!(fs::read_to_string(&outside)?, "private");
    assert!(conf.join("fastcgi_params").is_file());
    fs::write(conf.join("fastcgi_params"), "# edited")?;
    fs::remove_file(blocked)?;
    drop(NginxModule::open(root.clone())?);
    assert_eq!(fs::read(&main)?, fs::read(&default)?);
    assert_eq!(
        fs::read_to_string(&mime)?,
        "types { application/custom xyz; }"
    );
    assert_eq!(fs::read_to_string(conf.join("fastcgi_params"))?, "# edited");
    for name in [
        "fastcgi.conf",
        "fastcgi.conf.default",
        "fastcgi_params.default",
        "mime.types.default",
        "scgi_params",
        "scgi_params.default",
        "uwsgi_params",
        "uwsgi_params.default",
        "koi-utf",
        "koi-win",
        "win-utf",
        "pathinfo.conf",
    ] {
        let asset = name.strip_suffix(".default").unwrap_or(name);
        let original = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/macos")
            .join(asset);
        assert_eq!(fs::read(conf.join(name))?, fs::read(original)?, "{name}");
    }
    fs::remove_file(&main)?;
    fs::write(&default, "# preserved")?;
    drop(NginxModule::open(root)?);
    assert!(fs::read_to_string(main)?.contains("worker_processes"));
    assert_eq!(fs::read_to_string(&default)?, "# preserved");
    Ok(())
}

#[test]
fn shared_profile_uses_override_and_preserves_unrelated_files() -> Result<()> {
    use flyenv_module_api::module::{ConfigProvider, LogProvider};
    use std::{env, process::Command};
    const CHILD: &str = "FLYENV_NGINX_PROFILE_FIXTURE";
    if env::var_os(CHILD).is_none() {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        fs::create_dir_all(home.join("Library/PhpWebStudy"))?;
        let status = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "shared_profile_uses_override_and_preserves_unrelated_files",
            ])
            .env(CHILD, "1")
            .env("HOME", &home)
            .env_remove("FLYENV_POC_HOME")
            .env("FLYENV_DATA_ROOT", home.join("旧版 with spaces"))
            .status()?;
        assert!(status.success());
        assert_eq!(fs::read_dir(home.join("Library/PhpWebStudy"))?.count(), 0);
        return Ok(());
    }
    let state = flyenv_platform::paths::data_dir().unwrap();
    let run = std::path::PathBuf::from(env::var_os("FLYENV_DATA_ROOT").unwrap());
    let unrelated = run.join("app/.transfer-other-module");
    fs::create_dir_all(&unrelated)?;
    let module = NginxModule::open(state.clone())?;
    let common = run.join("server/nginx/common");
    let config = module.read()?;
    assert_eq!(config.path, common.join("conf/nginx.conf"));
    assert_eq!(module.default_text()?.as_ref(), Some(&config.text));
    assert!(config.text.contains(&format!(
        "include \"{}/server/vhost/nginx/*.conf\";",
        run.display()
    )));
    assert!(config.text.contains(&format!(
        "access_log  \"{}/logs/access.log\";",
        common.display()
    )));
    assert!(!module.read_log("access", None)?.exists);
    let errors = common.join("logs/error.log");
    fs::write(&errors, "legacy error")?;
    let log = module.read_log("error", None)?;
    assert_eq!(log.text, "legacy error");
    module.clear_confirmed("error", &log.cursor.unwrap().id)?;
    assert!(fs::read(errors)?.is_empty());
    module.save("# saved", &config.revision)?;
    assert_eq!(fs::read_to_string(&config.path)?, "# saved");
    drop(module);
    fs::remove_file(&config.path)?;
    let reopened = NginxModule::open(state)?;
    assert_eq!(reopened.read()?.text, config.text);
    assert!(unrelated.exists());
    assert!(!run.join("server/nginx/initialized").exists());
    Ok(())
}
