//! The folder comes only from the selected row's companion php-config.
//! Listing the loaded modules is a separate request and needs no php-config.
use super::*;
use flyenv_platform::{command::command_output, version_cache::Fingerprint};
use flyenv_shared::Error;
use std::{process::Command, time::Duration};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FolderQuery {
    bin: PathBuf,
    open: bool,
}

pub(super) fn config_for(cli: &Path) -> Result<PathBuf> {
    let suffix = cli
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("php"))
        .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
        .ok_or_else(|| Error::new("phpConfig", "Invalid PHP CLI filename"))?;
    Ok(cli.with_file_name(format!("php-config{suffix}")))
}

#[derive(serde::Serialize)]
pub(super) struct Files {
    pub path: PathBuf,
    pub files: Vec<String>,
    pub revision: String,
}

impl PhpModule {
    pub(super) fn extension_files(&self, bin: &Path) -> Result<Files> {
        let path = self.extension_directory(bin)?;
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&path)? {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str()
                && name.ends_with(".so")
                && entry.path().is_file()
            {
                files.push(name.to_owned());
            }
        }
        files.sort_unstable();
        use sha2::{Digest, Sha256};
        use std::os::unix::fs::MetadataExt;
        let directory = path.symlink_metadata()?;
        let mut digest = Sha256::new();
        digest.update(path.as_os_str().as_encoded_bytes());
        digest.update(directory.dev().to_le_bytes());
        digest.update(directory.ino().to_le_bytes());
        for name in &files {
            let meta = path.join(name).symlink_metadata()?;
            digest.update(name.as_bytes());
            digest.update(meta.dev().to_le_bytes());
            digest.update(meta.ino().to_le_bytes());
            digest.update(meta.ctime().to_le_bytes());
            digest.update(meta.ctime_nsec().to_le_bytes());
        }
        Ok(Files {
            path,
            files,
            revision: format!("{:x}", digest.finalize()),
        })
    }

    pub(super) fn extension_folder(&self, request: FolderQuery) -> Result<PathBuf> {
        let directory = self.extension_directory(&request.bin)?;
        if request.open {
            let result = command_output(
                Command::new("/usr/bin/open")
                    .args(["-a", "Finder"])
                    .arg(&directory),
                Duration::from_secs(10),
            )?;
            if !result.status.success() {
                return Err(Error::new(
                    "open",
                    "Finder could not open the extension directory",
                ));
            }
        }
        Ok(directory)
    }

    pub(super) fn configured_directory(&self, bin: &Path) -> Result<PathBuf> {
        let config = config_for(&self.paths(bin)?.cli)?;
        let identity = Fingerprint::read(&config).map_err(|_| {
            Error::new(
                "phpConfig",
                format!("php-config not found: {}", config.display()),
            )
        })?;
        let output = command_output(
            Command::new(&config).arg("--extension-dir"),
            Duration::from_secs(30),
        )?;
        let text = std::str::from_utf8(&output.stdout)
            .map_err(|e| Error::new("phpConfig", e))?
            .trim();
        let path = Path::new(text);
        if !output.status.success() || text.contains(['\r', '\n']) || !path.is_absolute() {
            return Err(Error::new(
                "phpConfig",
                "php-config did not report an extension directory",
            ));
        }
        if config_for(&self.paths(bin)?.cli)? != config || Fingerprint::read(&config)? != identity {
            return Err(Error::new(
                "superseded",
                "PHP changed during the extension directory query",
            ));
        }
        Ok(path.to_owned())
    }

    pub(super) fn extension_directory(&self, bin: &Path) -> Result<PathBuf> {
        let directory = self.configured_directory(bin)?.canonicalize()?;
        if !directory.is_dir() {
            return Err(Error::new("phpConfig", "Invalid PHP extension directory"));
        }
        Ok(directory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macports_and_standard_config_names_follow_the_cli() {
        for suffix in ["", "84"] {
            let root = Path::new("/test prefix/bin");
            assert_eq!(
                config_for(&root.join(format!("php{suffix}"))).unwrap(),
                root.join(format!("php-config{suffix}"))
            );
        }
        assert!(config_for(Path::new("/test/php-fpm")).is_err());
    }
}
