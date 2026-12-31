use super::discovery;
use flyenv_module_api::package_catalog::{CatalogSpec, OfficialBrew};
use flyenv_platform::command::command_output;
use flyenv_shared::{Error, Result};
use std::{path::Path, time::Duration};

pub(super) const SPEC: CatalogSpec = CatalogSpec {
    package: "consul",
    port_package: None,
    brew_lookup: flyenv_module_api::package_catalog::BrewLookup::DirectWithTap,
    row_actions: true,
    official_brew: Some(OfficialBrew {
        tap: "hashicorp/tap",
        families: &["consul"],
    }),
    port_description: "Consul is a distributed service mesh to connect, secure, and configure services across any runtime platform and public or private cloud",
    port_version: Some(|name, timeout| installed(Path::new("/opt/local/bin"), name, timeout)),
    port_companions: None,
};

fn installed(directory: &Path, name: &str, timeout: Duration) -> Result<Option<String>> {
    if !name
        .strip_prefix(SPEC.package)
        .is_some_and(|suffix| suffix.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::new("catalogFormat", "Unexpected Consul port name"));
    }
    let bin = directory.join(name);
    if !bin.try_exists()? {
        return Ok(None);
    }
    let home = tempfile::tempdir()?;
    let mut probe = discovery::probe(&bin, home.path());
    let out =
        command_output(&mut probe, timeout.min(Duration::from_secs(8))).map_err(
            |error| match error.kind() {
                std::io::ErrorKind::Interrupted => Error::new("closing", error),
                std::io::ErrorKind::TimedOut => Error::new("managerTimeout", error),
                _ => Error::new("managerFailed", error),
            },
        )?;
    discovery::parse(&out).map(Some)
}

pub(super) fn brew_initiated(module: &Path, state: super::TapState) -> Result<bool> {
    use flyenv_core::user_config;
    let attempted = state.attempted;
    if let Some(root) = module.parent().filter(|p| user_config::supports(p)) {
        let key = "consulBrewInitiated";
        if attempted {
            user_config::edit(root, |data| {
                user_config::set(data, &["setup", key], true.into())
            })?;
            return Ok(true);
        }
        return Ok(
            user_config::read(root)?.is_some_and(|data| data["setup"][key].as_bool() == Some(true))
        );
    }
    let file = "brew-initiated.json";
    if attempted {
        flyenv_shared::preferences::write(module, file, true)
    } else {
        flyenv_shared::preferences::read(module, file)
    }
    .map_err(|e| Error::new("preferences", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn live_port_probe_only_runs_consul_and_never_reuses_old_results() {
        let dir = tempfile::tempdir().unwrap();
        let read = |name| installed(dir.path(), name, Duration::from_secs(2));
        let bin = dir.path().join("consul12");
        assert!(read("consul12").unwrap().is_none());
        assert!(read("consul/../consul12").is_err());
        for version in ["1.22.7", "2.1.1"] {
            fs::write(
                &bin,
                format!("#!/bin/sh\ntest \"$*\" = version || exit 2\necho 'Consul v{version}'\n"),
            )
            .unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
            assert_eq!(read("consul12").unwrap().as_deref(), Some(version));
        }
        fs::write(&bin, "#!/bin/sh\nexit 3\n").unwrap();
        assert!(read("consul12").is_err());
    }
}
