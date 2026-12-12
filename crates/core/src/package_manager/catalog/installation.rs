//! Ordinary Homebrew mutations can change any dependent in this Cellar.
use super::{PackageSource, Reader, locate};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, Program};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(crate) struct Installation {
    pub(crate) prefix: PathBuf,
    pub(crate) cellar: PathBuf,
    pub(crate) racks: Option<Vec<PathBuf>>,
}

impl Installation {
    pub(crate) fn contains(&self, bin: Option<&Path>) -> bool {
        let Some(bin) = bin.filter(|path| path.is_absolute()) else {
            return true;
        };
        let affected = |path: &Path| {
            self.racks.as_ref().map_or_else(
                || path.starts_with(&self.cellar),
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
                affected(bin)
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
    std::thread::scope(|scope| -> Result<Installation> {
        let prefix = scope.spawn(|| cancel.run(|| directory("--prefix")));
        let cellar = directory("--cellar");
        let prefix = prefix
            .join()
            .map_err(|_| Error::new("managerFailed", "Homebrew prefix query failed"))??;
        Ok(Installation {
            prefix,
            cellar: cellar?,
            racks: None,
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
    let spec = CommandSpec {
        program: Program::Executable { path, args },
        cwd,
        env: [
            "HOMEBREW_NO_AUTO_UPDATE",
            "HOMEBREW_NO_INSTALL_CLEANUP",
            "HOMEBREW_NO_ANALYTICS",
        ]
        .map(|name| (name.into(), "1".into()))
        .into(),
    };
    Ok((spec, Some(installation)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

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
