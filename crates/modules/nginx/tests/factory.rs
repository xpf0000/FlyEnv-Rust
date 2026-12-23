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
    assert!(!main.exists());
    assert_eq!(fs::read_to_string(&default)?, "# preserved");
    Ok(())
}
