//! The Windows FlyEnv list is narrower than general installation discovery.
//! Only direct v*/node.exe children of app/nodejs are candidates. A click
//! must still match a verified binary in the application registry.
use super::local::{Installed, Local};
use flyenv_platform::{command::check_active, discovery::version_components};
use flyenv_shared::Result;
use std::{cmp::Reverse, fs, path::Path};

#[cfg(windows)]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Empty {}

#[cfg(windows)]
pub(super) fn list(data: &Path) -> Result<Installed> {
    use flyenv_platform::command::command_output;
    use std::time::Duration;
    read(data, |exe| {
        let mut command = flyenv_platform::discovery::windows::probe(exe);
        let result = command_output(command.arg("-v"), Duration::from_secs(6))?;
        super::parse_version((
            result.status.success(),
            String::from_utf8_lossy(&result.stdout).into_owned(),
        ))
    })
}

fn read(data: &Path, probe: impl FnOnce(&Path) -> Result<String>) -> Result<Installed> {
    let root = data.join("app/nodejs");
    let binding = data.join("env/node");
    let mut result = Installed {
        root,
        versions: vec![],
        legacy_current: None,
        legacy_binding: false,
        warnings: vec![],
        arm: cfg!(target_arch = "aarch64"),
    };
    if !result.root.try_exists()? {
        return Ok(result);
    }
    for entry in fs::read_dir(&result.root)? {
        check_active()?;
        let entry = entry?;
        let name = entry.file_name();
        let Some(version) = name
            .to_str()
            .and_then(|name| name.strip_prefix('v'))
            .map(str::trim)
        else {
            continue;
        };
        let exe = entry.path().join("node.exe");
        if version.is_empty() || !exe.is_file() {
            continue;
        }
        result.versions.push(Local {
            version: version.to_owned(),
            bin: exe.canonicalize()?,
            removal_identity: None,
        });
    }
    result
        .versions
        .sort_by_cached_key(|row| Reverse(version_components(&row.version)));
    result.legacy_binding = binding.try_exists()?;
    let selected = binding.join("node.exe");
    if selected.is_file() {
        let version = probe(&selected.canonicalize()?)?;
        result.legacy_current = result
            .versions
            .iter()
            .find(|row| row.version == version)
            .map(|row| row.bin.clone());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_version_directories_only_and_current_uses_the_bound_executable() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path();
        assert!(read(data, |_| panic!()).unwrap().versions.is_empty());
        for dir in [
            "env/node",
            "app/nodejs/v9.1.0",
            "app/nodejs/v19.0.0",
            "app/nodejs/misc",
            "app/nodejs/v8.1.0/child",
            "app/v21.0.0",
        ] {
            let path = data.join(dir);
            fs::create_dir_all(&path).unwrap();
            if !dir.starts_with("env") {
                fs::write(path.join("node.exe"), b"").unwrap();
            }
        }
        let row = read(data, |_| panic!()).unwrap();
        assert!(row.legacy_binding && row.legacy_current.is_none());
        assert_eq!(
            row.versions
                .iter()
                .map(|v| v.version.as_str())
                .collect::<Vec<_>>(),
            ["19.0.0", "9.1.0"]
        );
        let selected = data.join("env/node/node.exe");
        fs::write(&selected, b"").unwrap();
        let list = read(data, |p| {
            assert_eq!(p, selected.canonicalize().unwrap());
            Ok("9.1.0".into())
        })
        .unwrap();
        assert_eq!(list.legacy_current.as_ref(), Some(&list.versions[1].bin));
        assert!(
            list.versions
                .iter()
                .all(|row| row.removal_identity.is_none())
        );
    }
}
