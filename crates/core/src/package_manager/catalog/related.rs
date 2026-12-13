//! Read-only, version-specific catalog searches supplied by a registered provider.
//! The provider parses manager output and owns all package-family policy.
use super::{PackageSource, Reader, brew, locate, operation};
use flyenv_module_api::package_catalog::CatalogProgram;
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub enum Search<'a> {
    Formula {
        tap: &'static str,
        pattern: &'a str,
        installation: &'a Path,
    },
    Port {
        prefix: &'a str,
    },
}

pub struct Matches {
    pub program: CatalogProgram,
    pub missing_tap: Option<&'static str>,
    pub output: String,
}

fn reader(bin: &Path) -> Reader<'_> {
    Reader {
        bin,
        deadline: Instant::now() + Duration::from_secs(25),
        notices: Default::default(),
    }
}

pub fn homebrew_prefix(manager: &Path) -> Result<std::path::PathBuf> {
    if locate(PackageSource::Brew, false)?.as_deref() != Some(manager) {
        return Err(Error::new("catalogChanged", "Homebrew path changed"));
    }
    Ok(super::installation::identify(manager)?.prefix)
}

pub fn in_active_cellar(installation: &Path) -> Result<bool> {
    let Some(bin) = locate(PackageSource::Brew, false)? else {
        return Ok(false);
    };
    Ok(brew::sources::active_cellar(&reader(&bin))?
        .is_some_and(|root| installation.starts_with(root)))
}

pub fn search(query: Search<'_>) -> Result<Matches> {
    let source = match query {
        Search::Formula { .. } => PackageSource::Brew,
        Search::Port { .. } => PackageSource::Port,
    };
    let bin = locate(source, false)?
        .ok_or_else(|| Error::new("managerMissing", "Package manager is not installed"))?;
    let reader = reader(&bin);
    let mut found = Matches {
        program: operation::program(source, &bin)?,
        missing_tap: None,
        output: String::new(),
    };
    match query {
        Search::Formula {
            tap,
            pattern,
            installation,
        } => {
            if !brew::sources::active_cellar(&reader)?
                .is_some_and(|root| installation.starts_with(root))
            {
                return Err(Error::new(
                    "catalogChanged",
                    "The installation is outside the active Cellar",
                ));
            }
            if reader.read(&["tap"])?.lines().any(|s| s.trim() == tap) {
                found.output = reader.read(&["search", "--formula", pattern])?;
            } else {
                found.missing_tap = Some(tap);
            }
        }
        Search::Port { prefix } => {
            found.output = reader.read(&["search", "--name", "--line", prefix])?;
        }
    }
    Ok(found)
}
