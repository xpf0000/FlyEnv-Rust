use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::{ErrorKind, Write};

pub(super) const CONFIG: &str = "config.json";
pub(super) const LOGS: [&str; 2] = ["ntp.log", "ntp-start-error.log"];
// Generated with c39c72d plugins/ntp-server/config.ts updateConfig({}, defaultSettings()).
const DEFAULT: &str = include_str!("config.json");

impl NtpModule {
    pub(super) fn config_path(&self, initialize: bool) -> Result<PathBuf> {
        self.check_root()?;
        let root = &self.owner.path;
        let path = root.join(CONFIG);
        if initialize && !path.try_exists()? && !path.is_symlink() {
            let mut draft = tempfile::NamedTempFile::new_in(root)?;
            draft.write_all(DEFAULT.as_bytes())?;
            draft.as_file().sync_all()?;
            if let Err(e) = draft.persist_noclobber(&path)
                && e.error.kind() != ErrorKind::AlreadyExists
            {
                return Err(e.error.into());
            }
        }
        files::checked_private_file(&path, root)
    }
    pub(super) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        self.check_root()?;
        if !LOGS.contains(&kind) {
            return Err(Error::new("argument", "Unknown NTP log"));
        }
        let path = self.owner.path.join(kind);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for NtpModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let init = match target {
            "" | CONFIG => true,
            "getSettings" => false,
            _ => return Err(Error::new("argument", "Unknown NTP document")),
        };
        files::read_config(&self.config_path(init)?, &self.owner.path)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        files::save_private_config(&self.config_path(false)?, &self.owner.path, text, revision)
    }
}
impl LogProvider for NtpModule {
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
fn usage_never_initializes_or_overrides_the_edited_document() -> Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = tempfile::tempdir()?;
    let ntp = NtpModule::new(root.path())?;
    let path = ntp.owner.path.join(CONFIG);
    assert!(ntp.read_target("getSettings").is_err());
    assert!(!path.exists());
    let first = ntp.read()?;
    assert_eq!(first.text, DEFAULT);
    assert_eq!(path.metadata()?.permissions().mode() & 0o777, 0o600);
    let edited = r#"{"custom":true}"#;
    ntp.save(edited, &first.revision)?;
    assert!(ntp.save(DEFAULT, &first.revision).is_err());
    assert_eq!(ntp.read_target("getSettings")?.text, edited);
    assert!(ntp.log_path("../ntp.log").is_err());
    fs::remove_file(&path)?;
    symlink("missing", &path)?;
    assert!(ntp.read().is_err());
    assert!(path.is_symlink());
    Ok(())
}

#[test]
fn swapped_root_or_lease_cannot_receive_new_files() -> Result<()> {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir()?;
    let ntp = NtpModule::new(root.path())?;
    let original = &ntp.owner.path;
    let saved = root.path().join("old");
    let other = root.path().join("other");
    fs::create_dir(&other)?;
    fs::rename(original, &saved)?;
    symlink(&other, original)?;
    for link in [true, false] {
        assert!(ntp.read().is_err());
        assert!(ntp.log_path(LOGS[0]).is_err());
        assert!(ntp.catalog().is_err());
        assert!(ntp.scan(&[]).is_err());
        assert!(fs::read_dir(original)?.next().is_none());
        if link {
            fs::remove_file(original)?;
            fs::create_dir(original)?;
        }
    }
    fs::remove_dir(original)?;
    fs::rename(saved, original)?;
    fs::rename(original.join("instance.lock"), original.join("old.lock"))?;
    fs::File::create_new(original.join("instance.lock"))?;
    assert!(ntp.read().is_err());
    assert!(!original.join(CONFIG).exists());
    Ok(())
}
