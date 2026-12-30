//! Best-effort ServerManager.initServerDir after verified maintenance.
//! Unix createBaseDirectories never blocks startup for a failed directory.
//! The desktop already has an AppContext and lazy modules may open on demand.
use std::{fs, path::Path};

pub(super) fn after_ready(profile: &Path) {
    // A completed installation stands even when one directory cannot be
    // prepared. Record only the error class, never the account's path.
    if let Err(error) = fs::create_dir_all(profile) {
        tracing::debug!(kind = ?error.kind(), "Could not prepare the application profile");
    }
    #[cfg(target_os = "macos")]
    match flyenv_platform::paths::ServerPaths::for_profile(profile) {
        Ok(Some(paths)) => prepare_shared_tree(&paths.run),
        Ok(None) => {}
        Err(error) => tracing::debug!(kind = ?error.kind(), "Could not resolve server directories"),
    }
}

#[cfg(target_os = "macos")]
fn prepare_shared_tree(run: &Path) {
    use flyenv_shared::managed::create_subdirectory_in;
    if run.is_symlink() {
        tracing::debug!("Skipping linked server directory");
        return;
    }
    let run = match fs::create_dir_all(run).and_then(|()| run.canonicalize()) {
        Ok(root) => root,
        Err(error) => {
            tracing::debug!(kind = ?error.kind(), "Could not prepare server directory");
            return;
        }
    };
    for name in [
        "server",
        "app",
        "server/nginx",
        "server/php",
        "server/mysql",
        "server/mariadb",
        "server/apache",
        "server/memcached",
        "server/redis",
        "server/mongodb",
        "server/neo4j",
        "server/cache",
        "server/apache/common/conf",
    ] {
        if let Err(error) = create_subdirectory_in(&run, Path::new(name)) {
            tracing::debug!(code = error.code, "Could not prepare a shared directory");
        }
    }
    if let Err(error) = flyenv_nginx::prepare_shared_config(&run) {
        tracing::debug!(
            code = error.code,
            "Could not prepare shared Nginx configuration"
        );
    }
}

#[test]
fn isolated_profile_never_acquires_the_desktop_tree() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("home");
    after_ready(&root);
    assert!(root.is_dir());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    let file = root.join("file");
    fs::write(&file, b"keep").unwrap();
    after_ready(&file);
    assert_eq!(fs::read(file).unwrap(), b"keep");
}

#[cfg(target_os = "macos")]
#[test]
fn shared_desktop_recovers_independent_directories_without_replacing_data() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("desktop");
    let outside = temp.path().join("other");
    fs::create_dir(&outside).unwrap();
    fs::create_dir_all(root.join("server")).unwrap();
    symlink(&outside, root.join("server/apache")).unwrap();
    fs::write(root.join("server/mysql"), b"keep").unwrap();
    prepare_shared_tree(&root);
    for name in [
        "app",
        "server/php",
        "server/mariadb",
        "server/redis",
        "server/cache",
    ] {
        assert!(root.join(name).is_dir());
    }
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    assert_eq!(fs::read(root.join("server/mysql")).unwrap(), b"keep");
    let main = root.join("server/nginx/common/conf/nginx.conf");
    let factory = main.with_file_name("nginx.conf.default");
    assert_eq!(fs::read(&main).unwrap(), fs::read(factory).unwrap());
    fs::write(&main, b"mine").unwrap();
    prepare_shared_tree(&root);
    assert_eq!(fs::read(main).unwrap(), b"mine");
    let other = temp.path().join("linked");
    symlink(&outside, &other).unwrap();
    prepare_shared_tree(&other);
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}
