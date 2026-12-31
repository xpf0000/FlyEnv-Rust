//! The server can bootstrap with an installed CLI even if its page is hidden.
//! Discovery here never changes the CLI selection or starts a dev server.
use super::{Cli, Distribution, releases};
use flyenv_core::download::managed_zip::{Packages, Publisher, RECEIPT};
use flyenv_platform::{
    command::command_output,
    discovery::version_components,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) struct Helper {
    pub bin: PathBuf,
    fingerprint: Fingerprint,
    version: String,
    desktop: bool,
}

impl Helper {
    pub fn find(profile: &Path, home: &Path, cache: &VersionCache) -> Result<Option<Self>> {
        if let Some(paths) = Cli::desktop_paths(profile)?
            && let Some(helper) =
                Self::from_directory(&paths.app.join("temporal-cli"), true, home, cache)?
        {
            return Ok(Some(helper));
        }
        Self::from_directory(
            &profile.join("temporal-cli").join(Cli::DIRECTORY),
            false,
            home,
            cache,
        )
    }

    fn from_directory(
        root: &Path,
        desktop: bool,
        home: &Path,
        cache: &VersionCache,
    ) -> Result<Option<Self>> {
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err.into()),
        };
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", root.display()));
        }
        let mut names: Vec<_> = entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect();
        // Match readdirSync(...).sort().reverse(), including 1.9 before 1.10.
        newest_first(&mut names);
        for name in names {
            let version = if desktop {
                name.as_str()
            } else if let Some(v) = name.strip_prefix("temporal-") {
                v
            } else {
                continue;
            };
            let dir = root.join(&name);
            let bin = dir.join(Cli::EXECUTABLE);
            if version_components(version).is_none() || !bin.is_file() {
                continue;
            }
            let helper = Self {
                fingerprint: Fingerprint::read(&bin)?,
                bin,
                version: version.into(),
                desktop,
            };
            if !helper.matches(home) {
                return Err(Error::new("ownership", dir.display()));
            }
            if desktop && !dir.join(RECEIPT).try_exists()? {
                // Pre-receipt desktop binaries need the same bounded probe as
                // a regular CLI scan. Share the fingerprint result with that scan.
                let (reported, fingerprint) = cache.probe_with_fingerprint(
                    &helper.bin,
                    Cli::VERSION_CACHE_KEY,
                    || Ok(()),
                    |v: &String| version_components(v).is_some(),
                    |bin| {
                        releases::parse_version::<Cli>(&command_output(
                            &mut releases::probe(bin, home),
                            Duration::from_secs(4),
                        )?)
                    },
                )?;
                if fingerprint != helper.fingerprint || helper.version != reported {
                    return Err(Error::new("version", "Temporal CLI installation changed"));
                }
            }
            return Ok(Some(helper));
        }
        Ok(None)
    }

    pub fn matches(&self, home: &Path) -> bool {
        let Some(dir) = self.bin.parent() else {
            return false;
        };
        let valid = if self.desktop {
            releases::desktop_helper::<Cli>(home, dir, &self.version).is_ok()
        } else {
            dir.parent()
                .is_some_and(|root| Packages::<Cli>::owned_bin(root, &self.bin))
        };
        valid && Fingerprint::read(&self.bin).is_ok_and(|fp| fp == self.fingerprint)
    }
}

fn newest_first(names: &mut [String]) {
    names.sort_unstable_by(|a, b| b.cmp(a));
}

#[test]
fn reverse_directory_name_order_is_independent_of_the_version_table() {
    let mut names = ["1.10.0", "1.7.3", "1.9.0"].map(String::from);
    newest_first(&mut names);
    assert_eq!(names, ["1.9.0", "1.7.3", "1.10.0"]);
}
