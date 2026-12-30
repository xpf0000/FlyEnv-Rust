//! MeiliSearch/setup.ts keys the working directory by the complete binary
//! path. A renderer preference alone cannot authorize a writable directory.
use super::*;
use flyenv_core::files;
use flyenv_shared::preferences;
use serde::{Deserialize, Serialize};
use std::os::unix::fs::MetadataExt;

const FILE: &str = "storage.json";
type Choices = BTreeMap<PathBuf, Choice>;
#[derive(Serialize, Deserialize)]
struct Choice {
    path: PathBuf,
    device: u64,
    inode: u64,
}

pub(super) fn minor_version(version: &str) -> Result<&str> {
    let mut dots = version.match_indices('.');
    dots.next().ok_or_else(changed)?;
    Ok(dots.next().map_or(version, |(end, _)| &version[..end]))
}

fn changed() -> Error {
    Error::new(
        "ownership",
        "Choose the original Meilisearch working directory for this installation",
    )
}

impl MeilisearchModule {
    fn choices(&self) -> Result<Choices> {
        let file = self.owner.path.join(FILE);
        if !file.is_symlink() && !file.try_exists()? {
            return Ok(Choices::new());
        }
        files::checked_private_file(&file, &self.owner.path)?;
        serde_json::from_str(&files::read_config(&file, &self.owner.path)?.text)
            .map_err(|_| changed())
    }

    fn identity(&self, bin: &Path, path: &Path, minor: &str) -> Result<(u64, u64)> {
        let meta = path.symlink_metadata()?;
        let profile = self.owner.path.parent().ok_or_else(changed)?;
        if !meta.is_dir()
            || !path.is_absolute()
            || path.canonicalize()? != path
            || meta.uid() != profile.metadata()?.uid()
            || meta.mode() & 0o022 != 0
            || (path.starts_with(profile)
                && path != self.owner.path.join(minor)
                && !flyenv_core::user_config::desktop_default(&self.owner.path, path, minor)?)
            || profile.starts_with(path)
            || bin.starts_with(path)
            || bin.parent().is_some_and(|dir| path.starts_with(dir))
        {
            return Err(changed());
        }
        Ok((meta.dev(), meta.ino()))
    }

    pub(super) fn directory_for(
        &self,
        bin: &Path,
        version: &str,
        purpose: DirectoryUse,
    ) -> Result<PathBuf> {
        let minor = minor_version(version)?;
        if let Some(choice) = self.choices()?.remove(bin) {
            if purpose == DirectoryUse::Access
                && self.identity(bin, &choice.path, minor)? != (choice.device, choice.inode)
            {
                return Err(changed());
            }
            return Ok(choice.path);
        }
        let private = self.owner.path.join(minor);
        let private_index = private.join("data.ms/VERSION").exists();
        if let Some(path) = flyenv_core::user_config::desktop_directory(
            &self.owner.path,
            "flyenv-meilisearch-storage-dir",
            bin,
            format!("meilisearch/{minor}"),
            private_index,
        )? {
            if purpose == DirectoryUse::Display {
                return Ok(path);
            }
            // Only the exact original default is eligible without an explicit
            // picker receipt. Other renderer preferences are display-only.
            if self.files_root()?.join(minor) == path
                && flyenv_core::user_config::desktop_default(&self.owner.path, &path, minor)?
            {
                self.identity(bin, &path, minor)?;
                return Ok(path);
            }
            return Err(changed());
        }
        // Displaying the toolbar or reading a launch log must not create
        // the working directory. A pre-existing native index stays put.
        if private_index {
            if purpose == DirectoryUse::Access {
                self.identity(bin, &private, minor)?;
            }
            return Ok(private);
        }
        if purpose == DirectoryUse::Display {
            return Ok(self.files_root()?.join(minor));
        }
        self.working_dir(version)
    }

    pub(super) fn choose_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        let _operation = lock(&self.operation)?;
        let _guard = lock(&self.files)?;
        let version = self.verified_version(bin)?;
        let minor = minor_version(&version)?;
        let (device, inode) = self.identity(bin, path, minor)?;
        let live =
            flyenv_core::user_config::server_config_path(&self.owner.path, "meilisearch.toml")?;
        // Choosing a working directory does not initialize the user's config.
        let doc = if live.try_exists()? || live.is_symlink() {
            let file =
                flyenv_core::user_config::read_server_config(&self.owner.path, "meilisearch.toml")?;
            settings::document(&file.text)?
        } else {
            settings::document(settings::DEFAULT)?
        };
        settings::Settings::parse_in(&doc, Some(path))?.check_paths(path, &version)?;
        let mut choices = self.choices()?;
        if self.identity(bin, path, minor)? != (device, inode) {
            return Err(changed());
        }
        choices.insert(
            bin.into(),
            Choice {
                path: path.into(),
                device,
                inode,
            },
        );
        preferences::write(&self.owner.path, FILE, choices)
            .map_err(|e| Error::new("storage", e))?;
        Ok(path.into())
    }
}
