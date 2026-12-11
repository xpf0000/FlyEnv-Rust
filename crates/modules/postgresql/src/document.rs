use super::*;
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    service::Phase,
};
use flyenv_platform::command::{check_active, command_output};
use flyenv_shared::{Error, preferences};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs, os::unix::fs::PermissionsExt, process::Command, time::Duration};

const MAP: &str = "data-profiles.json";
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub major: String,
    pub kind: String,
    pub socket_directory: PathBuf,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Profile {
    pub directory: PathBuf,
    default_directory: PathBuf,
    custom_root: PathBuf,
}
pub(super) struct Documents {
    pub version: String,
    pub bin: PathBuf,
    pub target: Target,
    pub profile: Profile,
}
impl Documents {
    pub fn ensure_target(&self, expected: Option<&str>) -> Result<()> {
        if expected.is_some_and(|s| s != self.target.kind) {
            return Err(Error::new("superseded", "PostgreSQL profile changed"));
        }
        Ok(())
    }
    pub fn path(&self, name: &str) -> PathBuf {
        self.profile.directory.join(name)
    }
    pub fn tool(&self, name: &str) -> PathBuf {
        self.bin.with_file_name(name)
    }
}
impl PostgresModule {
    fn profile_map(&self) -> Result<BTreeMap<PathBuf, PathBuf>> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", "PostgreSQL root changed"));
        }
        let file = root.join(MAP);
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, root)?;
        }
        preferences::read(root, MAP).map_err(|e| Error::new("preferences", e))
    }
    pub(super) fn selected(&self, expected: Option<&Path>) -> Result<Documents> {
        let selected = PathBuf::from(self.get_preferences()?.selected);
        if expected.is_some_and(|p| p != selected) {
            return Err(Error::new("superseded", "PostgreSQL selection changed"));
        }
        self.documents(&selected)
    }
    pub(super) fn document_for_read(&self, bin: Option<&Path>) -> Result<Documents> {
        match bin {
            Some(bin) => self.documents(bin),
            None => self.selected(None),
        }
    }
    pub(super) fn documents(&self, bin: &Path) -> Result<Documents> {
        let map = self.profile_map()?;
        let verified = lock(&self.verified)?;
        let install = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a scanned PostgreSQL installation"))?;
        install.verify()?;
        let mut parts = install.version.split('.');
        let first = parts.next().unwrap_or_default();
        // PostgreSQL prior to 10 identifies its data format by the first two components.
        let major = if first.parse::<u32>().unwrap_or(0) < 10 {
            format!("{first}.{}", parts.next().unwrap_or_default())
        } else {
            first.into()
        };
        let root = &self.owner.path;
        let default_directory = root.join(format!("postgresql{major}"));
        let custom_root = root.join("profiles");
        let directory = match map.get(bin) {
            Some(p) => {
                self.custom_path(p)?;
                p.clone()
            }
            None => default_directory.clone(),
        };
        if directory.is_symlink()
            || (directory.try_exists()? && directory.canonicalize()? != directory)
        {
            return Err(Error::new(
                "ownership",
                "PostgreSQL profile directory changed",
            ));
        }
        let mut hash = Sha256::new();
        for bytes in [
            bin.as_os_str().as_encoded_bytes(),
            install.version.as_bytes(),
            directory.as_os_str().as_encoded_bytes(),
        ] {
            hash.update(bytes);
            hash.update([0]);
        }
        Ok(Documents {
            version: install.version.clone(),
            bin: bin.into(),
            profile: Profile {
                directory,
                default_directory,
                custom_root,
            },
            target: Target {
                major,
                kind: format!("postgresql:{:x}", hash.finalize()),
                socket_directory: self.sockets.path().into(),
            },
        })
    }
    fn custom_path(&self, path: &Path) -> Result<()> {
        let root = self.owner.path.join("profiles");
        if path.parent() != Some(&root)
            || !path.components().all(|s| {
                !matches!(
                    s,
                    std::path::Component::ParentDir | std::path::Component::CurDir
                )
            })
            || root.is_symlink()
            || path.is_symlink()
            || (path.try_exists()? && path.canonicalize()? != path)
        {
            return Err(Error::new(
                "ownership",
                "Choose a direct directory under the private PostgreSQL profiles folder",
            ));
        }
        Ok(())
    }
    pub(super) fn set_directory(
        &self,
        bin: &Path,
        directory: Option<&Path>,
        expected: Option<&str>,
    ) -> Result<Profile> {
        let _op = lock(&self.operation)?;
        let _guard = lock(&self.files)?;
        let doc = self.selected(Some(bin))?;
        doc.ensure_target(expected)?;
        let state = lock(&self.service)?.observe("PostgreSQL")?;
        if matches!(
            state.state,
            Phase::Starting | Phase::Running | Phase::Stopping
        ) {
            return Err(Error::new(
                "running",
                "Stop PostgreSQL before changing its data directory",
            ));
        }
        let mut map = self.profile_map()?;
        if let Some(dir) = directory.filter(|p| *p != doc.profile.default_directory) {
            self.custom_path(dir)?;
            if dir.try_exists()? && fs::read_dir(dir)?.next().is_some() {
                self.validate_marker(dir, &doc.target.major)?;
            }
            map.insert(bin.into(), dir.into());
        } else {
            map.remove(bin);
        }
        preferences::write(&self.owner.path, MAP, map).map_err(|e| Error::new("preferences", e))?;
        Ok(self.documents(bin)?.profile)
    }
    fn validate_marker(&self, dir: &Path, major: &str) -> Result<()> {
        for (name, expected) in [
            (".flyenv-owned", format!("postgresql {major}\n")),
            ("PG_VERSION", format!("{major}\n")),
        ] {
            let file = dir.join(name);
            if !file.try_exists()? {
                return Err(Error::new(
                    "ownership",
                    "Unrecognized PostgreSQL cluster; its data was preserved",
                ));
            }
            files::checked_private_file(&file, &self.owner.path)?;
            if fs::read(&file)? != expected.as_bytes() {
                return Err(Error::new(
                    "incompatible",
                    "PostgreSQL data version or ownership differs",
                ));
            }
        }
        Ok(())
    }
    pub(super) fn prepare(&self, doc: &Documents) -> Result<()> {
        let dir = &doc.profile.directory;
        if dir.try_exists()? && fs::read_dir(dir)?.next().is_some() {
            return self.validate_marker(dir, &doc.target.major);
        }
        let parent = dir
            .parent()
            .ok_or_else(|| Error::new("ownership", dir.display()))?;
        let temp = tempfile::Builder::new()
            .prefix(".pg-init-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(parent)?;
        let mut command = Command::new(doc.tool("initdb"));
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", temp.path())
            .env("LC_ALL", "C")
            .arg("-D")
            .arg(temp.path())
            .args([
                "-U",
                "root",
                "--locale=C",
                "--encoding=UTF8",
                "--auth-local=trust",
                "--auth-host=scram-sha-256",
            ]);
        let out = command_output(&mut command, Duration::from_secs(90))?;
        if !out.status.success() {
            return Err(Error::new(
                "initdb",
                String::from_utf8_lossy(&out.stderr).trim(),
            ));
        }
        fs::copy(
            temp.path().join("postgresql.conf"),
            temp.path().join("postgresql.conf.default"),
        )?;
        fs::write(
            temp.path().join(".flyenv-owned"),
            format!("postgresql {}\n", doc.target.major),
        )?;
        self.validate_marker(temp.path(), &doc.target.major)?;
        fs::rename(temp.path(), dir)?;
        Ok(())
    }
    pub(super) fn validate_tree(&self, doc: &Documents) -> Result<()> {
        self.validate_marker(&doc.profile.directory, &doc.target.major)?;
        let mut dirs = vec![doc.profile.directory.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir)? {
                check_active()?;
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    dirs.push(entry.path());
                } else {
                    files::checked_private_file(&entry.path(), &self.owner.path)?;
                }
            }
        }
        Ok(())
    }
    fn bound(&self, expected: Option<&str>) -> Result<Documents> {
        let doc = self.selected(None)?;
        doc.ensure_target(expected)?;
        Ok(doc)
    }
    pub(super) fn config_file(&self, doc: &Documents, name: &str) -> Result<ConfigFile> {
        if !doc.profile.directory.try_exists()? {
            return Err(Error::new(
                "uninitialized",
                "Initialize or start the PostgreSQL profile first",
            ));
        }
        self.validate_marker(&doc.profile.directory, &doc.target.major)?;
        let file = doc.path(name);
        files::checked_private_file(&file, &self.owner.path)?;
        files::read_config(&file, &self.owner.path)
    }
    fn read_bound(&self, target: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.bound(target)?;
        let mut cfg = self.config_file(&doc, "postgresql.conf")?;
        cfg.revision = format!("{}:{}", doc.target.kind, cfg.revision);
        Ok(cfg)
    }
    fn default_bound(&self, target: Option<&str>) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        Ok(Some(
            self.config_file(&self.bound(target)?, "postgresql.conf.default")?
                .text,
        ))
    }
}
impl ConfigProvider for PostgresModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_bound(Some(target))
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_bound(None)
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        self.default_bound(Some(target))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.bound(None)?;
        let digest = revision
            .strip_prefix(&format!("{}:", doc.target.kind))
            .ok_or_else(|| Error::new("conflict", "PostgreSQL configuration target changed"))?;
        self.config_file(&doc, "postgresql.conf")?;
        if text.len() > 8 * 1024 * 1024 {
            return Err(Error::new(
                "tooLarge",
                "PostgreSQL configuration exceeds 8 MiB",
            ));
        }
        let port = super::service::settings(text)?.port;
        let mut draft = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        std::io::Write::write_all(&mut draft, text.as_bytes())?;
        self.validate_native(&doc, draft.path(), port)?;
        let mut file =
            files::save_config(&doc.path("postgresql.conf"), &self.owner.path, text, digest)?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
}
impl LogProvider for PostgresModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if let Some((path, root)) = self.panel.log(kind)? {
            return files::read_log(&path, &root, kind, cursor);
        }
        let doc = self.bound(Some(kind))?;
        files::read_log(&doc.path("pg.log"), &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if let Some((path, root)) = self.panel.log(kind)? {
            return files::clear_module_log(&path, &root, kind, Some(id));
        }
        let doc = self.bound(Some(kind))?;
        files::clear_module_log(&doc.path("pg.log"), &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if let Some((path, root)) = self.panel.log(kind)? {
            return files::clear_module_log(&path, &root, kind, None);
        }
        let doc = self.bound(Some(kind))?;
        files::clear_log(&doc.path("pg.log"), &self.owner.path, kind)
    }
}
