//! Ordinary Homebrew mutations can change any dependent in this Cellar.
use super::{PackageSource, Reader, locate};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, Program, display_command_argument};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(crate) struct Installation {
    pub(crate) prefix: PathBuf,
    pub(crate) cellar: PathBuf,
    pub(crate) racks: Option<Vec<PathBuf>>,
    // Only separately installed siblings attested by a provider can opt out
    // of the whole-Cellar guard. Never exempt an alias or unknown dependency.
    pub(crate) independent: Vec<PathBuf>,
}

impl Installation {
    /// A target symlink could resolve into a sibling. In that case retain the
    /// conservative default, just as for missing or aliased sibling racks.
    pub(super) fn allow_siblings<'a>(
        &mut self,
        target: &str,
        siblings: impl Iterator<Item = &'a str>,
    ) {
        let target_rack = self.cellar.join(target);
        match target_rack.symlink_metadata() {
            Ok(metadata) if metadata.is_dir() => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return,
        }
        self.independent = siblings
            .filter(|name| *name != target)
            .map(|name| self.cellar.join(name))
            .filter(|rack| rack.is_dir() && rack.canonicalize().is_ok_and(|path| path == *rack))
            .collect();
    }

    pub(crate) fn contains(&self, bin: Option<&Path>) -> bool {
        let Some(bin) = bin.filter(|path| path.is_absolute()) else {
            return true;
        };
        let affected = |path: &Path| {
            self.racks.as_ref().map_or_else(
                || {
                    path.starts_with(&self.cellar)
                        && !self.independent.iter().any(|rack| path.starts_with(rack))
                },
                |racks| racks.iter().any(|rack| path.starts_with(rack)),
            )
        };
        match bin.canonicalize() {
            Ok(path) => affected(&path),
            Err(_)
                if bin.starts_with(&self.cellar)
                    && !bin
                        .components()
                        .any(|p| p == std::path::Component::ParentDir) =>
            {
                self.racks.is_none() || affected(bin)
            }
            // A missing opt/bin alias under this prefix cannot prove independence.
            Err(_) => {
                bin.starts_with(&self.cellar)
                    || bin.starts_with(&self.prefix)
                    || bin
                        .components()
                        .any(|p| p == std::path::Component::ParentDir)
            }
        }
    }
}

pub(crate) fn identify(path: &Path) -> Result<Installation> {
    let directory = |query| -> Result<PathBuf> {
        let reader = Reader {
            bin: path,
            deadline: Instant::now() + Duration::from_secs(120),
            notices: Default::default(),
        };
        let raw = reader.read(&[query])?;
        let dir = Path::new(raw.trim());
        if !dir.is_absolute() || !dir.is_dir() {
            return Err(Error::new(
                "managerFailed",
                "Cannot verify the Homebrew installation",
            ));
        }
        Ok(dir.canonicalize()?)
    };
    let cancel = flyenv_platform::command::Cancellation::current().unwrap_or_default();
    let network = crate::download::NetworkProfile::current();
    std::thread::scope(|scope| -> Result<Installation> {
        let prefix = scope.spawn(|| network.run(|| cancel.run(|| directory("--prefix"))));
        let cellar = directory("--cellar");
        let prefix = prefix
            .join()
            .map_err(|_| Error::new("managerFailed", "Homebrew prefix query failed"))??;
        Ok(Installation {
            prefix,
            cellar: cellar?,
            racks: None,
            independent: vec![],
        })
    })
}

pub(crate) fn formula_command(
    bin: Option<&Path>,
    verb: &str,
    name: &str,
    cwd: Option<PathBuf>,
) -> Result<(CommandSpec, Option<Installation>)> {
    // Invoke bin/brew itself. Resolving its symlink can change which prefix it manages.
    let path = if let Some(path) = bin {
        path.to_path_buf()
    } else {
        locate(PackageSource::Brew, false)?
            .ok_or_else(|| Error::new("managerMissing", "Homebrew executable not found"))?
    };
    let installation = identify(&path)?;
    let formula = if name.contains('/') {
        name.to_owned()
    } else {
        format!("homebrew/core/{name}")
    };
    let args = vec![verb.into(), "--formula".into(), "--verbose".into(), formula];
    let mut spec = CommandSpec {
        program: Program::EchoExecutable { path, args },
        cwd,
        env: [
            "HOMEBREW_NO_AUTO_UPDATE",
            "HOMEBREW_NO_INSTALL_CLEANUP",
            "HOMEBREW_NO_ANALYTICS",
        ]
        .map(|name| (name.into(), "1".into()))
        .into(),
    };
    spec.env
        .extend(crate::download::package_environment(PackageSource::Brew));
    Ok((spec, Some(installation)))
}

pub(crate) fn trust_before_install(spec: &mut CommandSpec, tap: &str) -> Result<()> {
    let Program::EchoExecutable { path, args } = &spec.program else {
        return Err(Error::new("command", "Expected a Homebrew executable"));
    };
    let bin = path
        .to_str()
        .ok_or_else(|| Error::new("command", "Invalid Homebrew path"))?;
    let display = display_command_argument(bin);
    let install = args
        .iter()
        .map(|arg| display_command_argument(arg))
        .collect::<Vec<_>>()
        .join(" ");
    let line = format!(
        "{display} trust {} && {display} {install}",
        display_command_argument(tap)
    );
    // Keep the display string and all executable arguments out of the shell source.
    let mut argv = vec![
        "-c".into(),
        r#"printf '%s\n' "$1"
brew=$2
tap=$3
shift 3
"$brew" trust "$tap" && exec "$brew" "$@""#
            .into(),
        "brew-install".into(),
        line,
        bin.into(),
        tap.into(),
    ];
    argv.extend_from_slice(args);
    spec.program = Program::Executable {
        path: "/bin/sh".into(),
        args: argv,
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn independent_versions_only_exempt_resolved_siblings() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().canonicalize().unwrap();
        let cellar = prefix.join("Cellar");
        for name in ["server", "server@8", "server@80", "dependency"] {
            std::fs::create_dir_all(cellar.join(name)).unwrap();
            std::fs::write(cellar.join(name).join("bin"), "").unwrap();
        }
        symlink(cellar.join("server@8"), prefix.join("opt")).unwrap();
        symlink(cellar.join("server"), cellar.join("server@9")).unwrap();
        let mut scope = Installation {
            prefix: prefix.clone(),
            cellar: cellar.clone(),
            racks: None,
            independent: vec![],
        };
        scope.allow_siblings("server@8", ["server", "server@8", "server@9"].into_iter());
        assert!(!scope.contains(Some(&cellar.join("server/bin"))));
        for bin in [
            "opt/bin",
            "Cellar/server@8/bin",
            "Cellar/dependency/bin",
            "Cellar/server@80/bin",
            "Cellar/server/missing",
        ] {
            assert!(scope.contains(Some(&prefix.join(bin))), "{bin}");
        }
        scope.independent.clear();
        scope.allow_siblings("server@9", ["server"].into_iter());
        assert!(scope.contains(Some(&cellar.join("server/bin"))));
    }

    #[test]
    fn same_cellar_missing_alias_and_independent_symlink() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let prefix = root.join("brew");
        let cellar = prefix.join("Cellar");
        std::fs::create_dir_all(&cellar).unwrap();
        let installed = cellar.join("redis");
        let other = root.join("outside");
        std::fs::write(&installed, "").unwrap();
        std::fs::write(&other, "").unwrap();
        symlink(&other, prefix.join("outside")).unwrap();
        symlink(&installed, root.join("alias")).unwrap();
        let installation = Installation {
            prefix,
            cellar,
            racks: None,
            independent: vec![],
        };
        assert!(installation.contains(None));
        assert!(installation.contains(Some(Path::new("relative"))));
        for path in ["brew/opt/unknown", "brew/Cellar/missing", "alias"] {
            assert!(installation.contains(Some(&root.join(path))));
        }
        for path in ["brew/outside", "brew-copy/Cellar/redis", "other"] {
            assert!(!installation.contains(Some(&root.join(path))));
        }
    }
}
