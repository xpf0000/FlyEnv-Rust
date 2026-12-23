//! Original major.minor layout; a target binds the whole binary identity to revisions and logs.
use super::MongoModule;
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
    preferences::VersionPreferencesProvider,
};
use flyenv_platform::{discovery::version_components, process::version_output};
use flyenv_shared::{Error, Result, lock};
use serde::Serialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
pub struct Target {
    pub series: String,
    pub kind: String,
}

pub(super) struct Documents {
    pub target: Target,
    pub bin: PathBuf,
    pub config: PathBuf,
    pub log: PathBuf,
    pub data: PathBuf,
}
mod options;
use options::Options;

impl Documents {
    pub fn template(&self) -> Result<String> {
        let path = self.data.to_str().ok_or_else(|| {
            Error::new("path", "MongoDB configuration requires a Unicode directory")
        })?;
        let value = serde_json::to_string(path)
            .map_err(|_| Error::new("path", "Invalid MongoDB data directory"))?;
        Ok(include_str!("default.conf").replace("##DB-PATH##", &value))
    }
    pub fn options(&self, text: &str) -> Result<Options> {
        let cfg:Options=serde_yaml_ng::from_str(text).map_err(|e|{
            let line=e.location().map_or(0,|l|l.line());
            Error::new("config",format!("Invalid or unsupported MongoDB configuration at line {line}. Supported sections: storage, net, systemLog, security, replication, operationProfiling"))
        })?;
        if cfg.storage.db_path != self.data
            || cfg
                .system_log
                .destination
                .as_deref()
                .is_some_and(|v| v != "file")
        {
            return Err(Error::new(
                "ownership",
                "MongoDB requires its assigned data and log files",
            ));
        }
        if cfg.net.port == Some(0) {
            return Err(Error::new("config", "MongoDB requires a nonzero TCP port"));
        }
        if let Some(addresses) = &cfg.net.bind_ip {
            let valid = addresses
                .split(',')
                .map(str::trim)
                .all(|a| a == "127.0.0.1" || (a == "::1" && cfg.net.ipv6 == Some(true)));
            if !valid {
                return Err(Error::new(
                    "config",
                    "MongoDB bindIp must contain supported loopback addresses",
                ));
            }
        }
        cfg.validate()?;
        Ok(cfg)
    }
}

impl MongoModule {
    pub(super) fn documents(&self, expected: Option<&str>) -> Result<Documents> {
        self.documents_for(PathBuf::from(self.get_preferences()?.selected), expected)
    }
    pub(super) fn documents_for(&self, bin: PathBuf, expected: Option<&str>) -> Result<Documents> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", "MongoDB root identity changed"));
        }
        let selected = lock(&self.verified)?
            .get(&bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a scanned MongoDB server"))?;
        let version = self.cache.version(
            &bin,
            "mongod/--version/1",
            flyenv_platform::command::check_active,
            |s| version_components(s).is_some(),
            |bin| super::server_version(version_output(bin, "--version")?),
        )?;
        if version != selected {
            return Err(Error::new(
                "selection",
                "MongoDB executable changed; refresh installations",
            ));
        }
        let v = version_components(&version)
            .ok_or_else(|| Error::new("version", "Invalid mongod version"))?;
        let series = format!("{}.{}", v[0], v[1]);
        let kind = format!("server:{version}:{}", bin.display());
        if expected.is_some_and(|v| v != kind) {
            return Err(Error::new(
                "superseded",
                "MongoDB document selection changed",
            ));
        }
        Ok(Documents {
            config: root.join(format!("mongodb-{series}.conf")),
            log: root.join(format!("mongodb-{series}.log")),
            data: root.join(format!("data-{series}")),
            target: Target { kind, series },
            bin,
        })
    }
    pub fn document_target(&self, bin: Option<&Path>) -> Result<Target> {
        let _guard = lock(&self.files)?;
        let doc = self.documents(None)?;
        if bin.is_some_and(|b| b != doc.bin) {
            return Err(Error::new(
                "superseded",
                "MongoDB installation selection changed",
            ));
        }
        Ok(doc.target)
    }
    pub(super) fn prepare(&self, doc: &Documents) -> Result<()> {
        let root = &self.owner.path;
        if doc.config.try_exists()? || doc.config.is_symlink() {
            files::checked_private_file(&doc.config, root)?;
        } else {
            let mut file = tempfile::NamedTempFile::new_in(root)?;
            file.write_all(doc.template()?.as_bytes())?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&doc.config).map_err(|e| e.error)?;
        }
        Ok(())
    }
    fn read_bound(&self, expected: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.documents(expected)?;
        self.prepare(&doc)?;
        let mut file = files::read_config(&doc.config, &self.owner.path)?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
    fn template(&self, expected: Option<&str>) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        self.documents(expected)?.template().map(Some)
    }
}
impl ConfigProvider for MongoModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_bound(Some(target))
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.template(None)
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        self.template(Some(target))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.documents(None)?;
        let digest = revision
            .strip_prefix(&format!("{}:", doc.target.kind))
            .ok_or_else(|| Error::new("conflict", "MongoDB configuration target changed"))?;
        files::checked_private_file(&doc.config, &self.owner.path)?;
        doc.options(text)?;
        let mut file = files::save_config(&doc.config, &self.owner.path, text, digest)?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
}
impl LogProvider for MongoModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if kind.starts_with("dbgate") {
            let path = self.dbgate.log(kind)?;
            return files::read_log(
                &path,
                path.parent()
                    .ok_or_else(|| Error::new("path", "Invalid managed path"))?,
                kind,
                cursor,
            );
        }
        let doc = self.documents(Some(kind))?;
        files::read_log(&doc.log, &self.owner.path, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        self.clear_bound(kind, None)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        self.clear_bound(kind, Some(id))
    }
}

impl MongoModule {
    fn clear_bound(&self, kind: &str, id: Option<&str>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if kind.starts_with("dbgate") {
            let path = self.dbgate.log(kind)?;
            return files::clear_module_log(
                &path,
                path.parent()
                    .ok_or_else(|| Error::new("path", "Invalid managed path"))?,
                kind,
                id,
            );
        }
        let doc = self.documents(Some(kind))?;
        files::clear_module_log(&doc.log, &self.owner.path, kind, id)
    }
}

pub(super) fn check_data_owner(root: &Path, data: &Path) -> Result<()> {
    if data.is_symlink() {
        return Err(Error::new("ownership", "MongoDB data directory is a link"));
    }
    let marker = data.join(".flyenv-owned");
    files::checked_private_file(&marker, root)?;
    if fs::read(&marker)? != b"mongodb\n" {
        return Err(Error::new(
            "ownership",
            "Unrecognized MongoDB data directory",
        ));
    }
    Ok(())
}

pub(super) fn prepare_data(root: &Path, data: &Path) -> Result<()> {
    if data.is_symlink() {
        return Err(Error::new("ownership", "MongoDB data directory is a link"));
    }
    if !data.try_exists()? {
        let stage = tempfile::tempdir_in(root)?;
        fs::write(stage.path().join(".flyenv-owned"), b"mongodb\n")?;
        fs::rename(stage.path(), data)?;
    }
    check_data_owner(root, data)?;
    let mut dirs = vec![data.to_owned()];
    while let Some(dir) = dirs.pop() {
        for child in fs::read_dir(dir)? {
            flyenv_platform::command::check_active()?;
            let child = child?;
            let kind = child.file_type()?;
            if kind.is_dir() {
                dirs.push(child.path());
            } else {
                files::checked_private_file(&child.path(), root)?;
            }
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn only_owned_private_data_is_admitted_and_existing_bytes_are_preserved() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let foreign = root.join("foreign");
        fs::create_dir(&foreign).unwrap();
        fs::write(foreign.join("user"), b"keep").unwrap();
        assert!(prepare_data(&root, &foreign).is_err());
        let target = root.join("data-7.0");
        prepare_data(&root, &target).unwrap();
        std::os::unix::fs::symlink(foreign.join("user"), target.join("WiredTiger")).unwrap();
        assert!(prepare_data(&root, &target).is_err());
        fs::remove_file(target.join("WiredTiger")).unwrap();
        fs::hard_link(foreign.join("user"), target.join("WiredTiger")).unwrap();
        assert!(prepare_data(&root, &target).is_err());
        assert_eq!(fs::read(foreign.join("user")).unwrap(), b"keep");
    }
}
