//! Read-only package catalogs. The registered module owns the package name and
//! the allowed version family. Query output never supplies an executable or shell command.
#[cfg(target_os = "macos")]
pub mod availability;
mod brew;
#[cfg(target_os = "macos")]
pub(crate) mod installation;
pub mod operation;
mod port;
#[cfg(target_os = "macos")]
pub mod related;
#[cfg(target_os = "macos")]
pub mod upgrade;
use flyenv_module_api::package_catalog::{
    CatalogPart, CatalogSpec, PackageCatalog, PackageManagers, PackageSource,
};
use flyenv_shared::{Error, Result};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

pub fn locate(source: PackageSource, include_broken: bool) -> Result<Option<PathBuf>> {
    let (name, defaults): (&str, &[&str]) = match source {
        PackageSource::Brew if cfg!(target_os = "macos") => ("brew", &[]),
        PackageSource::Brew if cfg!(target_os = "linux") => {
            ("brew", &["/home/linuxbrew/.linuxbrew/bin"])
        }
        PackageSource::Port if cfg!(target_os = "macos") => ("port", &["/opt/local/bin"]),
        _ => {
            return Err(Error::new(
                "unsupported_platform",
                "This package source is unavailable on this platform",
            ));
        }
    };
    let mut dirs = match source {
        #[cfg(target_os = "macos")]
        PackageSource::Brew => flyenv_platform::macos_login::homebrew_path().to_vec(),
        _ => env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>(),
    };
    if matches!(source, PackageSource::Brew) {
        if let Some(prefix) = env::var_os("HOMEBREW_PREFIX") {
            dirs.push(PathBuf::from(prefix).join("bin"));
        }
        if cfg!(target_os = "linux")
            && let Some(home) = env::var_os("HOME")
        {
            dirs.push(PathBuf::from(home).join(".linuxbrew/bin"));
        }
    }
    dirs.extend(defaults.iter().map(PathBuf::from));
    let mut broken = None;
    for dir in dirs.into_iter().filter(|p| p.is_absolute()) {
        let path = dir.join(name);
        if path.symlink_metadata().is_err() {
            continue;
        }
        if let Ok(meta) = path.metadata()
            && meta.is_file()
        {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 != 0 {
                    return Ok(Some(path));
                }
            }
        }
        broken.get_or_insert(path);
    }
    // An unusable installation still has a diagnostic page.
    Ok(broken.filter(|_| include_broken))
}

pub fn managers(
    environment: &flyenv_platform::discovery_env::DiscoveryEnvironment,
) -> Result<PackageManagers> {
    // The renderer originally uses BrewCellar, and executable discovery for MacPorts.
    let brew = match locate(PackageSource::Brew, false).ok().flatten() {
        #[cfg(target_os = "macos")]
        Some(bin) => availability::usable(environment, &bin)?,
        #[cfg(not(target_os = "macos"))]
        Some(bin) => environment.brew_has_cellar(&bin)?,
        None => false,
    };
    Ok(PackageManagers {
        brew,
        port: locate(PackageSource::Port, false).ok().flatten().is_some(),
    })
}

struct Reader<'a> {
    bin: &'a Path,
    deadline: Instant,
    notices: std::cell::RefCell<Vec<String>>,
}

impl Reader<'_> {
    fn read(&self, args: &[&str]) -> Result<String> {
        if Instant::now() >= self.deadline {
            return Err(Error::new(
                "managerTimeout",
                "Package catalog query timed out",
            ));
        }
        let mut command = Command::new(self.bin);
        let source = if self.bin.file_name().is_some_and(|name| name == "brew") {
            PackageSource::Brew
        } else {
            PackageSource::Port
        };
        command.envs(crate::download::package_environment(source));
        command
            .args(args)
            .env("LC_ALL", "C")
            .env("HOMEBREW_NO_AUTO_UPDATE", "1")
            .env("HOMEBREW_NO_ANALYTICS", "1")
            .env("HOMEBREW_NO_ENV_HINTS", "1");
        let read = flyenv_platform::command::command_output;
        #[cfg(target_os = "macos")]
        let read: fn(&mut Command, Duration) -> _ = if args.contains(&"--json=v2")
            || matches!(args.first(), Some(&"--cellar" | &"--prefix"))
        {
            command
                .env("HOMEBREW_NO_ASK", "1")
                .env("HOMEBREW_NO_INSTALL_CLEANUP", "1");
            flyenv_platform::command::catalog_output
        } else {
            read
        };
        let output = read(
            &mut command,
            self.deadline.saturating_duration_since(Instant::now()),
        )
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::Interrupted => Error::new("closing", e),
            std::io::ErrorKind::TimedOut => Error::new("managerTimeout", e),
            _ => Error::new("managerFailed", format!("{}: {e}", self.bin.display())),
        })?;
        // Only outdated uses exit 1 for a valid JSON result. The caller still
        // checks the formulae schema. Timeouts and signals never reach this case.
        let outdated = args.starts_with(&["outdated", "--json=v2"])
            && output.status.code() == Some(1)
            && serde_json::from_slice::<serde_json::Value>(&output.stdout)
                .is_ok_and(|v| v.is_object());
        if !output.status.success() && !outdated {
            let diagnostic = String::from_utf8_lossy(&output.stderr);
            let detail: String = diagnostic.trim().chars().take(512).collect();
            return Err(Error::new(
                "managerFailed",
                format!(
                    "{} {} ({}): {detail}",
                    self.bin.display(),
                    args[0],
                    output.status
                ),
            ));
        }
        let mut notices = self.notices.borrow_mut();
        for line in String::from_utf8_lossy(&output.stderr)
            .lines()
            .filter(|s| s.starts_with("Warning:"))
        {
            let line: String = line.chars().take(512).collect();
            if notices.len() < 8 && !notices.contains(&line) {
                notices.push(line);
            }
        }
        String::from_utf8(output.stdout).map_err(|e| Error::new("catalogFormat", e))
    }
}

pub fn query(spec: &CatalogSpec, source: PackageSource) -> Result<PackageCatalog> {
    query_part(spec, source, None)
}

// Separate read-only requests give each original task its own lifetime and
// deadline. Old clients still receive the combined tap and formula catalog.
pub fn query_part(
    spec: &CatalogSpec,
    source: PackageSource,
    part: Option<CatalogPart>,
) -> Result<PackageCatalog> {
    spec.validate_part(source, part)?;
    if !spec.supports(source) {
        return Err(Error::new(
            "unsupported_capability",
            "This module does not support the package source",
        ));
    }
    let bin = locate(source, true)?
        .ok_or_else(|| Error::new("managerMissing", "Package manager is not installed"))?;
    let reader = Reader {
        bin: &bin,
        deadline: Instant::now() + Duration::from_secs(25),
        notices: Default::default(),
    };
    let mut result = match source {
        PackageSource::Brew => match part {
            None => brew::catalog(spec, &reader),
            Some(CatalogPart::Tap) => brew::tap(spec, &reader),
            Some(CatalogPart::Formulae) => brew::formulae(spec, &reader, PackageCatalog::default()),
        },
        PackageSource::Port => port::catalog(spec, &reader),
    }?;
    if spec.row_actions {
        result.program = Some(operation::program(source, &bin)?);
    }
    result.warnings.extend(reader.notices.into_inner());
    Ok(result)
}

fn partial(error: Error, result: &mut PackageCatalog) -> Result<()> {
    if error.code == "closing" || (error.code == "managerTimeout" && result.rows.is_empty()) {
        return Err(error);
    }
    let message = error.to_string();
    if !result.warnings.contains(&message) {
        result.warnings.push(message);
    }
    Ok(())
}

fn malformed(detail: &str) -> Error {
    Error::new("catalogFormat", detail)
}

#[cfg(test)]
mod tests;
