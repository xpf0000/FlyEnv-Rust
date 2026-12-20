//! Homebrew can relink a shared dependency while an older MySQL keg remains installed.
//! Only that keg's own, still installed dependencies may provide missing dylibs.
use std::{ffi::OsString, path::Path, process::Command};

#[cfg(target_os = "macos")]
fn fallback(bin: &Path) -> Option<OsString> {
    let keg = bin.parent()?.parent()?;
    let rack = keg.parent()?;
    let cellar = rack.parent()?;
    if !matches!(
        cellar.to_str()?,
        "/opt/homebrew/Cellar" | "/usr/local/Cellar"
    ) || !matches!(rack.file_name()?.to_str()?, "mysql")
        && !rack
            .file_name()?
            .to_str()?
            .strip_prefix("mysql@")
            .is_some_and(|series| {
                series
                    .split('.')
                    .all(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit()))
            })
    {
        return None;
    }
    libraries(cellar, keg).map(|dirs| {
        let mut arg = OsString::from("DYLD_FALLBACK_LIBRARY_PATH=");
        arg.push(dirs);
        arg
    })
}

#[cfg(not(target_os = "macos"))]
fn fallback(_: &Path) -> Option<OsString> {
    None
}

#[cfg(target_os = "macos")]
fn libraries(cellar: &Path, keg: &Path) -> Option<OsString> {
    use std::{fs, io::Read, os::unix::fs::OpenOptionsExt};
    let file = fs::File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(keg.join("INSTALL_RECEIPT.json"))
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let receipt: serde_json::Value = serde_json::from_reader(file.take(1024 * 1024)).ok()?;
    if receipt["source"]["tap"] != "homebrew/core" {
        return None;
    }
    let component = |value: &str| {
        !value.is_empty()
            && !value.starts_with('.')
            && value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"@+_.-".contains(&c))
    };
    let paths = receipt["runtime_dependencies"]
        .as_array()?
        .iter()
        .take(128)
        .filter_map(|dep| {
            let name = dep["full_name"].as_str()?;
            let version = dep["pkg_version"].as_str()?;
            if !component(name) || !component(version) {
                return None;
            }
            let dir = cellar.join(name).join(version).join("lib");
            (dir.is_dir() && dir.canonicalize().ok()? == dir).then_some(dir)
        });
    let dirs = std::env::join_paths(paths).ok()?;
    (!dirs.is_empty()).then_some(dirs)
}

// Darwin strips DYLD_* when starting the system shell used by the supervisor.
// Supply it as an argument to env immediately before the private executable.
pub(super) fn command(bin: &Path) -> Command {
    if let Some(arg) = fallback(bin) {
        let mut cmd = Command::new("/usr/bin/env");
        cmd.arg(arg).arg(bin);
        cmd
    } else {
        Command::new(bin)
    }
}

pub(super) fn launch_args(bin: &Path) -> impl Iterator<Item = OsString> {
    fallback(bin)
        .into_iter()
        .chain(std::iter::once(bin.as_os_str().to_owned()))
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn receipt_rejects_escapes_links_and_missing_dependencies() {
    use std::{fs, os::unix::fs::symlink};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let cellar = root.join("Cellar");
    let keg = cellar.join("mysql@8.4/8.4.13.1_1");
    let library = cellar.join("protobuf/33.4_1/lib");
    fs::create_dir_all(&keg).unwrap();
    fs::create_dir_all(&library).unwrap();
    fs::create_dir_all(root.join("outside/1/lib")).unwrap();
    symlink(root.join("outside"), cellar.join("link")).unwrap();
    let receipt = keg.join("INSTALL_RECEIPT.json");
    fs::write(
        &receipt,
        r#"{"source":{"tap":"homebrew/core"},"runtime_dependencies":[
        {"full_name":"protobuf","pkg_version":"33.4_1"},
        {"full_name":"link","pkg_version":"1"},
        {"full_name":"../outside","pkg_version":"1"},
        {"full_name":"missing","pkg_version":"1"}]}"#,
    )
    .unwrap();
    assert_eq!(libraries(&cellar, &keg), Some(library.into_os_string()));
    fs::rename(&receipt, root.join("copy")).unwrap();
    symlink(root.join("copy"), receipt).unwrap();
    assert_eq!(libraries(&cellar, &keg), None);
}
