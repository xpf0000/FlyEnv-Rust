//! A complete distribution owns its configuration, certificates and indexes.
//! Do not generate development defaults, transplant a keystore or probe an
//! authenticated endpoint to determine whether the foreground launcher survived.
use super::{document::checked_dir, *};
use flyenv_core::files;
use flyenv_platform::paths::{ServerPaths, check_profile};
use serde_yaml_ng::Value;
use std::os::unix::fs::MetadataExt;

fn entries(text: &str) -> Result<BTreeMap<String, Value>> {
    fn collect(prefix: &str, map: &mut BTreeMap<String, Value>, value: Value) -> Result<()> {
        match value {
            Value::Mapping(children) => {
                for (key, item) in children {
                    let name = key.as_str().ok_or_else(invalid)?;
                    let key = if prefix.is_empty() {
                        name.to_owned()
                    } else {
                        format!("{prefix}.{name}")
                    };
                    collect(&key, map, item)?;
                }
            }
            Value::Null if prefix.is_empty() => {}
            value => {
                if prefix.is_empty() || map.insert(prefix.to_owned(), value).is_some() {
                    return Err(invalid());
                }
            }
        }
        Ok(())
    }
    fn invalid() -> Error {
        Error::new(
            "config",
            "Expected an unambiguous Elasticsearch YAML document",
        )
    }
    let mut map = BTreeMap::new();
    collect(
        "",
        &mut map,
        serde_yaml_ng::from_str(text).map_err(|_| invalid())?,
    )?;
    Ok(map)
}

/// A normal config save must never convert a protected installation into
/// the anonymous development profile, including with nested YAML keys.
pub(super) fn check_edit(current: &str, text: &str) -> Result<()> {
    let before = entries(current)?;
    let after = entries(text)?;
    for (key, default) in [
        ("xpack.security.enabled", true),
        ("xpack.security.http.ssl.enabled", false),
        ("xpack.security.transport.ssl.enabled", false),
    ] {
        let flag = |map: &BTreeMap<String, Value>| {
            map.get(key).map_or(default, |v| {
                v.as_bool().or_else(|| v.as_str()?.parse().ok()) == Some(true)
            })
        };
        if flag(&before) && !flag(&after) {
            return Err(Error::new(
                "securedProfile",
                "Cannot disable Elasticsearch authentication or TLS in a protected profile",
            ));
        }
    }
    Ok(())
}

pub(super) fn validate(root: &Path) -> Result<()> {
    checked_dir(root)?;
    for name in document::CONFIGS {
        files::checked_private_file(&root.join("config").join(name), root)?;
    }
    let yaml = files::read_config(&root.join("config/elasticsearch.yml"), root)?;
    let settings = entries(&yaml.text)?;
    for (key, default) in [("path.data", "data"), ("path.logs", "logs")] {
        if let Some(value) = settings.get(key)
            && value
                .as_str()
                .is_none_or(|v| root.join(v) != root.join(default))
        {
            return Err(Error::new(
                "ownership",
                "The selected Elasticsearch installation references external data or logs",
            ));
        }
    }
    Ok(())
}

fn pid_missing(pid: i32) -> bool {
    // SAFETY: getpgid only looks up a positive process identifier, without signaling it.
    unsafe {
        libc::getpgid(pid) == -1
            && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
    }
}

// Keep the legacy PID location for the desktop. It is not proof of ownership.
// Stop/quit operate exclusively on the supervised group and never signal this PID.
pub(super) fn pid_path(owner: &Path) -> Result<PathBuf> {
    let server = match owner
        .parent()
        .map(ServerPaths::for_profile)
        .transpose()?
        .flatten()
    {
        Some(paths) => paths.server.join("elasticsearch"),
        None => owner.to_owned(),
    };
    check_profile(&server)?;
    fs::create_dir_all(&server)?;
    checked_dir(&server)?;
    let metadata = server.metadata()?;
    if metadata.uid() != owner.metadata()?.uid() || metadata.mode() & 0o022 != 0 {
        return Err(Error::new("ownership", server.display()));
    }
    let pid = server.join("elasticsearch.pid");
    if pid.is_symlink() || pid.try_exists()? {
        files::checked_private_file(&pid, &server)?;
        let value = files::read_config(&pid, &server)?.text;
        if !value
            .trim()
            .parse::<u32>()
            .is_ok_and(|p| p > 0 && p <= i32::MAX as u32 && pid_missing(p as i32))
        {
            return Err(Error::new(
                "ownership",
                "An existing Elasticsearch PID is still in use or unrecognized",
            ));
        }
    }
    Ok(pid)
}

#[test]
fn direct_config_keeps_protection_with_dotted_and_nested_keys() {
    let old = "xpack.security.enabled: true\nxpack.security.http.ssl:\n  enabled: true";
    assert!(check_edit(old, "xpack:\n  security:\n    enabled: false").is_err());
    assert!(check_edit(old, "xpack.security.enabled: true").is_err());
    assert!(check_edit(old, &format!("{old}\ncluster.name: test")).is_ok());
    assert!(check_edit("# defaults\n", "# comments\nnode.name: demo").is_ok());
    assert!(
        check_edit(
            old,
            &format!("{old}\nxpack.security.http.ssl.enabled: false")
        )
        .is_err()
    );
}
