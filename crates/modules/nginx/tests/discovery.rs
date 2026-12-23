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

#[cfg(target_os = "macos")]
#[test]
fn nginx_discovery_merges_path_and_custom_candidates_with_diagnostics() {
    use std::{env, path::PathBuf, process::Command};
    const CHILD: &str = "FLYENV_NGINX_SCAN_FIXTURE";
    let Some(dir) = env::var_os(CHILD) else {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for (name, version) in [
            ("first", "9.9.0"),
            ("second", "9.10.0"),
            ("other", "8.1.0"),
            ("bad", "invalid"),
        ] {
            let bin = root.join("custom").join(name).join("sbin/nginx");
            fs::create_dir_all(bin.parent().unwrap()).unwrap();
            fs::write(
                &bin,
                format!(
                    r#"#!/bin/sh
[ "$#" = 1 ] && [ "$1" = "-v" ] || exit 64
echo {name} >> "$HOME/probes"
echo "nginx version: nginx/{version}" >&2
"#
                ),
            )
            .unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        }
        symlink(root.join("custom/first"), root.join("alias")).unwrap();
        let result = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "nginx_discovery_merges_path_and_custom_candidates_with_diagnostics",
                "--nocapture",
            ])
            .env_clear()
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env(
                "PATH",
                env::join_paths([
                    root.join("custom/first/sbin"),
                    root.join("custom/second/sbin"),
                    PathBuf::from("/usr/bin"),
                    PathBuf::from("/bin"),
                ])
                .unwrap(),
            )
            .status()
            .unwrap();
        assert!(result.success());
        return;
    };
    let root = PathBuf::from(dir);
    let module = NginxModule::open(root.join("data")).unwrap();
    let scan = module
        .scan_report_in_batch(
            &[root.join("custom"), root.join("alias")],
            &Default::default(),
        )
        .unwrap();
    let rows: Vec<_> = scan
        .items
        .iter()
        .filter(|item| item.bin.starts_with(&root))
        .collect();
    assert_eq!(rows.len(), 3);
    for (item, expected) in rows.iter().zip([
        ("9.10.0", "PATH", false, true),
        ("9.9.0", "PATH", true, true),
        ("8.1.0", "Custom", false, false),
    ]) {
        assert_eq!(
            (
                item.version.as_str(),
                item.source.as_str(),
                item.in_path,
                item.in_environment
            ),
            expected
        );
    }
    let issue = scan
        .issues
        .iter()
        .find(|i| i.bin == root.join("custom/bad/sbin/nginx"))
        .unwrap();
    assert_eq!(issue.error.code, "version");
    assert!(issue.error.message.contains("nginx/invalid"));
    let probes = fs::read_to_string(root.join("probes")).unwrap();
    let mut observed = probes.lines().collect::<Vec<_>>();
    observed.sort_unstable();
    assert_eq!(observed, ["bad", "first", "other", "second"]);
}
