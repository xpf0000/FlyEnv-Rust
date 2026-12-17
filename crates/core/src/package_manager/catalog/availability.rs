//! CheckBrew.ts selects the PATH entry before consulting the recorded Cellar.
//! A broken installation must never be presented as a new install opportunity.
use super::*;
use flyenv_platform::{discovery_env::DiscoveryEnvironment, macos_login};

fn unavailable(bin: &Path, reason: impl std::fmt::Display) -> Error {
    Error::new("brewUnavailable", format!("{}\n{reason}", bin.display()))
}

fn from_path(bin: &Path, dirs: &[PathBuf]) -> bool {
    dirs.iter().any(|dir| dir.join("brew") == bin)
}

pub(super) fn usable(environment: &DiscoveryEnvironment, bin: &Path) -> Result<bool> {
    Ok(from_path(bin, &macos_login::homebrew_path()) && environment.brew_has_cellar(bin)?)
}

pub fn check_brew(environment: &DiscoveryEnvironment) -> Result<()> {
    let Some(bin) = locate(PackageSource::Brew, true)? else {
        return Err(Error::new(
            "managerMissing",
            "Package manager is not installed",
        ));
    };
    if !from_path(&bin, &macos_login::homebrew_path()) {
        return Err(unavailable(
            &bin,
            "Cannot find the Homebrew executable on PATH",
        ));
    }
    if environment.brew_has_cellar(&bin)? {
        return Ok(());
    }
    // Recheck just the selected executable after a failed background probe.
    // Never turn an unrelated manager failure into a missing Homebrew error.
    probe(&bin)
}

#[test]
fn finder_and_custom_path_use_the_same_effective_brew_directories() {
    let dirs = macos_login::path_list(
        &[
            ("HOME".into(), "/Users/with space".into()),
            ("PATH".into(), "$HOME/bin:/usr/bin:/bin".into()),
        ]
        .into(),
    );
    assert_eq!(dirs[0], Path::new("/Users/with space/bin"));
    for bin in [
        "/Users/with space/bin/brew",
        "/opt/homebrew/bin/brew",
        "/usr/local/Homebrew/bin/brew",
        "/usr/local/bin/brew",
    ] {
        assert!(from_path(Path::new(bin), &dirs));
    }
    assert!(!from_path(Path::new("/custom-prefix/bin/brew"), &dirs));
}

fn probe(bin: &Path) -> Result<()> {
    let reader = Reader {
        bin,
        deadline: Instant::now() + Duration::from_secs(6),
        notices: Default::default(),
    };
    match reader.read(&["--cellar"]) {
        Ok(path) if Path::new(path.trim()).is_absolute() => Ok(()),
        Ok(_) => Err(unavailable(bin, "Homebrew returned an invalid Cellar path")),
        Err(error) if error.code == "closing" => Err(error),
        Err(error) => Err(unavailable(bin, error.message)),
    }
}

#[test]
fn probe_distinguishes_a_failure_from_an_independent_catalog_error() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir()?;
    let bin = root.path().join("brew with space");
    for (result, valid) in [
        ("echo '/Cellar with spaces'", true),
        ("echo broken >&2; exit 1", false),
        ("echo relative", false),
    ] {
        std::fs::write(
            &bin,
            format!("#!/bin/sh\n[ \"$1\" = --cellar ] || exit 56\n{result}\n"),
        )?;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700))?;
        let outcome = probe(&bin);
        if valid {
            outcome?;
        } else {
            let error = outcome.unwrap_err();
            assert_eq!(error.code, "brewUnavailable");
            assert!(error.message.starts_with(bin.to_str().unwrap()));
        }
    }
    Ok(())
}
