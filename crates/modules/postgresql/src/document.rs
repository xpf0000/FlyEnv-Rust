use super::*;
use flyenv_core::files;
use flyenv_core::user_config::DirectoryUse;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    service::Phase,
};
use flyenv_platform::command::{check_active, command_output};
use flyenv_shared::{Error, preferences};
use serde::Serialize;
use std::os::unix::fs::MetadataExt;

// Existing private selections remain plain path strings. A user-selected
// external directory must never silently follow a replacement at the same path.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Selection {
    Private(PathBuf),
    NativeDefault {
        #[serde(rename = "useDefault")]
        use_default: bool,
    },
    External {
        path: PathBuf,
        device: u64,
        inode: u64,
    },
}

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
    fn profile_map(&self) -> Result<BTreeMap<PathBuf, Selection>> {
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
        self.resolve_documents(bin, DirectoryUse::Access)
    }

    pub(super) fn display_profile(&self, bin: Option<&Path>) -> Result<Profile> {
        let selected;
        let bin = match bin {
            Some(bin) => bin,
            None => {
                selected = self.get_preferences()?.selected;
                Path::new(&selected)
            }
        };
        Ok(self.resolve_documents(bin, DirectoryUse::Display)?.profile)
    }

    // The display and picker need the old path even for an offline drive.
    // Configuration, logs, initialization and service control all use false.
    fn resolve_documents(&self, bin: &Path, purpose: DirectoryUse) -> Result<Documents> {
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
        let pending = if !map.contains_key(bin) {
            flyenv_core::user_config::desktop_directory(
                root,
                "flyenv-postgresql-storage-dir",
                bin,
                format!("postgresql/postgresql{first}"),
                default_directory.join("PG_VERSION").exists(),
            )?
        } else {
            None
        };
        if pending.is_some() && purpose == DirectoryUse::Access {
            return Err(Error::new(
                "ownership",
                "Choose the desktop PostgreSQL directory before using this installation",
            ));
        }
        let directory = match map.get(bin) {
            Some(Selection::External {
                path,
                device,
                inode,
            }) => {
                let meta = self.external_directory(path, &major)?;
                if (meta.dev(), meta.ino()) != (*device, *inode) {
                    return Err(Error::new(
                        "ownership",
                        "PostgreSQL directory was replaced. Reset the selection.",
                    ));
                }
                path.clone()
            }
            Some(Selection::Private(p)) => {
                self.custom_path(p)?;
                p.clone()
            }
            Some(Selection::NativeDefault { use_default: true }) => default_directory.clone(),
            Some(Selection::NativeDefault { use_default: false }) => {
                return Err(Error::new(
                    "preferences",
                    "Invalid PostgreSQL directory selection",
                ));
            }
            None => pending.clone().unwrap_or_else(|| default_directory.clone()),
        };
        if pending.is_none()
            && (directory.is_symlink()
                || (directory.try_exists()? && directory.canonicalize()? != directory))
        {
            return Err(Error::new(
                "ownership",
                "PostgreSQL profile directory changed",
            ));
        }
        let mut hash = Sha256::new();
        if let Some(Selection::External { device, inode, .. }) = map.get(bin) {
            hash.update(device.to_le_bytes());
            hash.update(inode.to_le_bytes());
        }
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
    fn external_directory(&self, path: &Path, major: &str) -> Result<fs::Metadata> {
        let old = format!("postgresql{}", major.split('.').next().unwrap_or_default());
        let meta = path.symlink_metadata()?;
        if !meta.is_dir()
            || path.canonicalize()? != path
            || (path.starts_with(self.owner.path.parent().unwrap_or(&self.owner.path))
                && !flyenv_core::user_config::desktop_default(&self.owner.path, path, &old)?)
            || self.owner.path.starts_with(path)
            || meta.uid() != self.owner.path.metadata()?.uid()
            || meta.mode() & 0o022 != 0
            || path.to_string_lossy().contains(['\n', '\r'])
        {
            return Err(Error::new(
                "ownership",
                "Choose your own directory outside application data without links or shared write access",
            ));
        }
        Ok(meta)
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
        picked: bool,
    ) -> Result<Profile> {
        let _op = lock(&self.operation)?;
        let _guard = lock(&self.files)?;
        // Permit explicit reset even when an external volume has disappeared.
        let reset = directory.is_none() && expected.is_none();
        if reset
            && (Path::new(&self.get_preferences()?.selected) != bin
                || !lock(&self.verified)?.contains_key(bin))
        {
            return Err(Error::new("superseded", "PostgreSQL selection changed"));
        }
        let doc = if reset {
            None
        } else {
            if Path::new(&self.get_preferences()?.selected) != bin {
                return Err(Error::new("superseded", "PostgreSQL selection changed"));
            }
            let doc = self.resolve_documents(bin, DirectoryUse::Display)?;
            doc.ensure_target(expected)?;
            Some(doc)
        };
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
        if let Some((dir, doc)) = directory
            .zip(doc)
            .filter(|(p, d)| *p != d.profile.default_directory)
        {
            let selection = if !picked || dir.starts_with(&self.owner.path) {
                self.custom_path(dir)?;
                Selection::Private(dir.into())
            } else {
                let meta = self.external_directory(dir, &doc.target.major)?;
                Selection::External {
                    path: dir.into(),
                    device: meta.dev(),
                    inode: meta.ino(),
                }
            };
            if dir.try_exists()? && fs::read_dir(dir)?.next().is_some() {
                self.validate_marker(dir, &doc.target.major)?;
            }
            map.insert(bin.into(), selection);
        } else {
            map.remove(bin);
            if self
                .owner
                .path
                .parent()
                .is_some_and(flyenv_platform::paths::is_desktop_profile)
            {
                // Explicit reset must also supersede an old desktop mapping.
                map.insert(bin.into(), Selection::NativeDefault { use_default: true });
            }
        }
        preferences::write(&self.owner.path, MAP, map).map_err(|e| Error::new("preferences", e))?;
        Ok(self.documents(bin)?.profile)
    }
    fn validate_marker(&self, dir: &Path, major: &str) -> Result<()> {
        if !dir.starts_with(&self.owner.path) {
            let meta = self.external_directory(dir, major)?;
            if meta.mode() & 0o077 != 0 {
                return Err(Error::new(
                    "ownership",
                    "Existing PostgreSQL directory must be private (0700)",
                ));
            }
            for name in [
                "global/pg_control",
                "postgresql.conf",
                "postgresql.auto.conf",
            ] {
                files::checked_private_file(&dir.join(name), dir)?;
            }
        }
        for (name, expected) in [
            (".flyenv-owned", format!("postgresql {major}\n")),
            ("PG_VERSION", format!("{major}\n")),
        ] {
            let file = dir.join(name);
            if name == ".flyenv-owned"
                && !dir.starts_with(&self.owner.path)
                && !file.try_exists()?
                && !file.is_symlink()
            {
                continue;
            }
            if !file.try_exists()? {
                return Err(Error::new(
                    "ownership",
                    "Unrecognized PostgreSQL cluster; its data was preserved",
                ));
            }
            files::checked_private_file(&file, dir)?;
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
        // Preserve the identity of a directory chosen in Finder. initdb
        // rechecks emptiness and must not clean up a user's directory on failure.
        let external = !dir.starts_with(&self.owner.path);
        let temp = (!external)
            .then(|| {
                tempfile::Builder::new()
                    .prefix(".pg-init-")
                    .permissions(fs::Permissions::from_mode(0o700))
                    .tempdir_in(parent)
            })
            .transpose()?;
        let staging = temp.as_ref().map_or(dir.as_path(), |t| t.path());
        let mut command = Command::new(doc.tool("initdb"));
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", staging)
            .env("LC_ALL", "C")
            .arg("-D")
            .arg(staging)
            .args([
                "-U",
                "root",
                "--locale=C",
                "--encoding=UTF8",
                "--auth-local=trust",
                "--auth-host=scram-sha-256",
            ]);
        if external {
            command.arg("--no-clean");
        }
        let out = command_output(&mut command, Duration::from_secs(90))?;
        if !out.status.success() {
            return Err(Error::new(
                "initdb",
                String::from_utf8_lossy(&out.stderr).trim(),
            ));
        }
        fs::copy(
            staging.join("postgresql.conf"),
            staging.join("postgresql.conf.default"),
        )?;
        fs::write(
            staging.join(".flyenv-owned"),
            format!("postgresql {}\n", doc.target.major),
        )?;
        self.validate_marker(staging, &doc.target.major)?;
        if !external {
            fs::rename(staging, dir)?;
        }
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
                    files::checked_private_file(&entry.path(), &doc.profile.directory)?;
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
        files::checked_private_file(&file, &doc.profile.directory)?;
        files::read_config(&file, &doc.profile.directory)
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
        let doc = self.bound(target)?;
        if !doc.path("postgresql.conf.default").try_exists()? {
            return Ok(None);
        }
        Ok(Some(
            self.config_file(&doc, "postgresql.conf.default")?.text,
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
        let mut draft = tempfile::NamedTempFile::new_in(&doc.profile.directory)?;
        std::io::Write::write_all(&mut draft, text.as_bytes())?;
        self.validate_native(&doc, draft.path(), port)?;
        let mut file = files::save_private_config(
            &doc.path("postgresql.conf"),
            &doc.profile.directory,
            text,
            digest,
        )?;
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
        files::read_log(&doc.path("pg.log"), &doc.profile.directory, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if let Some((path, root)) = self.panel.log(kind)? {
            return files::clear_module_log(&path, &root, kind, Some(id));
        }
        let doc = self.bound(Some(kind))?;
        files::clear_module_log(&doc.path("pg.log"), &doc.profile.directory, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        if let Some((path, root)) = self.panel.log(kind)? {
            return files::clear_module_log(&path, &root, kind, None);
        }
        let doc = self.bound(Some(kind))?;
        files::clear_log(&doc.path("pg.log"), &doc.profile.directory, kind)
    }
}
