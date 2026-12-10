#![cfg(unix)]
use flyenv_module_api::module::InstallationProvider;
use flyenv_nginx::NginxModule;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

#[test]
fn custom_nginx_release_is_found_once_and_uses_the_private_config() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let custom = root.path().join("custom");
    let installed = custom.join("openresty").join("sbin");
    fs::create_dir_all(&installed).unwrap();
    let binary = installed.join("nginx");
    fs::write(
        &binary,
        "#!/bin/sh\n[ \"$1\" = -v ] || exit 1\necho 'nginx version: openresty/1.25.3.2' >&2\n",
    )
    .unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
    symlink(&installed, custom.join("link")).unwrap();
    let module = NginxModule::open(data.clone()).unwrap();
    let scan = || module.scan(std::slice::from_ref(&custom)).unwrap();
    let binary = binary.canonicalize().unwrap();
    let rows = scan();
    let matches: Vec<_> = rows.iter().filter(|r| r.bin == binary).collect();
    assert_eq!(matches.len(), 1);
    let row = matches[0];
    assert_eq!(row.version, "1.25.3.2");
    assert_eq!(row.source, "Custom");
    assert_eq!(
        row.paths["configPath"],
        data.canonicalize()
            .unwrap()
            .join("nginx/common/conf/nginx.conf")
    );
    fs::write(&binary, "#!/bin/sh\necho 'unrelated/99.99'\n").unwrap();
    assert!(scan().iter().all(|row| row.bin != binary));
    fs::remove_file(binary).unwrap();
    assert!(scan().iter().all(|row| !row.bin.starts_with(&custom)));
}
