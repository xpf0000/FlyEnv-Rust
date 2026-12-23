use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use sha2::{Digest, Sha256};

fn token(path: &Path, revision: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(path.as_os_str().as_encoded_bytes());
    hash.update(revision);
    format!("{:x}", hash.finalize())
}
fn bound(mut file: ConfigFile) -> Result<ConfigFile> {
    let id = files::file_id(&file.path.metadata()?)?;
    file.revision = format!(
        "{}.{}.{}",
        file.revision,
        id,
        token(&file.path, &format!("{}.{}", file.revision, id))
    );
    Ok(file)
}
impl<const CLIENT: bool> FrpModule<CLIENT> {
    fn profiles(&self) -> profiles::Profiles<'_> {
        profiles::Profiles::new(&self.owner.path, (self.chinese)())
    }
    pub(super) fn config_path(&self, target: &str) -> Result<PathBuf> {
        self.check_root()?;
        if CLIENT {
            if target.is_empty() {
                self.profiles().active()
            } else {
                Ok(self.profiles().get(Some(target))?.path)
            }
        } else if target.is_empty() || target == "frps.toml" {
            server::prepare(&self.owner.path)
        } else {
            Err(Error::new("argument", "Unknown frps document"))
        }
    }
    pub(super) fn log_names(&self) -> [&'static str; 2] {
        if CLIENT {
            ["frpc.log", "frpc-start-error.log"]
        } else {
            ["frps.log", "frps-start-error.log"]
        }
    }
    pub(super) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        self.check_root()?;
        if !self.log_names().contains(&kind) {
            return Err(Error::new("argument", "Unknown FRP log"));
        }
        let path = self.owner.path.join(kind);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
    pub(super) fn documents(&self, logs: bool) -> Result<Vec<(String, PathBuf)>> {
        let _file = lock(&self.files)?;
        self.check_root()?;
        if logs {
            return self
                .log_names()
                .into_iter()
                .map(|name| Ok((name.to_owned(), self.log_path(name)?)))
                .collect();
        }
        let file = self.config_path("")?;
        Ok(vec![(
            file.file_name()
                .ok_or_else(|| Error::new("path", "Invalid managed path"))?
                .to_string_lossy()
                .into(),
            file,
        )])
    }
}
impl<const CLIENT: bool> ConfigProvider for FrpModule<CLIENT> {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _file = lock(&self.files)?;
        let path = self.config_path(target)?;
        files::checked_private_file(&path, &self.owner.path)?;
        bound(files::read_config(&path, &self.owner.path)?)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _file = lock(&self.files)?;
        self.check_root()?;
        // Resolve the editor's original profile by its bound revision, never
        // by the active profile. A broken backup must not block other saves.
        let conflict = || {
            Error::new(
                "conflict",
                "FRP configuration changed. Reload before saving.",
            )
        };
        let (stamp, proof) = revision.rsplit_once('.').ok_or_else(conflict)?;
        let (raw, id) = stamp.split_once('.').ok_or_else(conflict)?;
        if raw.len() != 64 || proof.len() != 64 || id.len() > 48 {
            return Err(conflict());
        }
        let path = if CLIENT {
            self.profiles()
                .list()?
                .into_iter()
                .map(|r| r.path)
                .find(|path| token(path, stamp) == proof)
                .ok_or_else(conflict)?
        } else {
            let path = self.owner.path.join("frps.toml");
            if token(&path, stamp) != proof {
                return Err(conflict());
            }
            path
        };
        files::checked_private_file(&path, &self.owner.path)?;
        bound(files::save_confidential_config_bound(
            &path,
            &self.owner.path,
            text,
            raw,
            id,
        )?)
    }
}
impl<const CLIENT: bool> LogProvider for FrpModule<CLIENT> {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}

#[test]
fn saving_a_backup_never_redirects_or_reads_unrelated_private_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let client = FrpModule::<true>::new(temp.path())?;
    let original = client.read()?;
    let profiles = client.profiles();
    profiles.create("office", "")?;
    profiles.create("second", "")?;
    let doc = client.read_target("office.toml")?;
    assert_eq!(doc.text, original.text);
    assert_ne!(doc.revision, original.revision);
    profiles.activate("second.toml")?;
    fs::write(client.owner.path.join("broken.toml"), [255u8, 254])?;
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&doc.path, fs::Permissions::from_mode(0o644))?;
    let saved = client.save("# updated", &doc.revision)?;
    assert_eq!(saved.path, doc.path);
    assert_eq!(saved.path.metadata()?.permissions().mode() & 0o777, 0o600);
    assert_eq!(client.read()?.text, original.text);
    assert_eq!(client.read_target("office.toml")?.text, "# updated");
    assert!(client.save("# stale", &doc.revision).is_err());
    fs::rename(&saved.path, client.owner.path.join("previous"))?;
    fs::write(&saved.path, &saved.text)?;
    assert!(client.save("# wrong generation", &saved.revision).is_err());
    assert!(client.read_target("../frps/frps.toml").is_err());
    let server = FrpModule::<false>::new(temp.path())?;
    assert!(server.save("bad", &saved.revision).is_err());
    assert_eq!(server.documents(true)?.len(), 2);
    assert!(server.log_path("frpc.log").is_err());
    Ok(())
}
