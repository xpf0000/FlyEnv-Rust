use super::reset::target;
use super::*;
use flyenv_platform::command::check_active;
use std::{fs, os::unix::fs::MetadataExt};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reset {
    target: String,
    confirmed: bool,
}

impl Profile {
    pub(super) fn validate(&self, path: &Path) -> Result<()> {
        if !path.is_absolute()
            || path.parent().is_none()
            || path
                .components()
                .any(|p| matches!(p, std::path::Component::ParentDir))
            || (self.fixture && !path.starts_with(&self.home))
        {
            return Err(invalid());
        }
        let existing = path
            .ancestors()
            .find(|p| p.symlink_metadata().is_ok())
            .ok_or_else(invalid)?;
        if existing.canonicalize()? != existing || !existing.is_dir() {
            return Err(invalid());
        }
        Ok(())
    }
    fn dir(&self, text: &str) -> Result<PathBuf> {
        let path = env::first(text, "N8N_USER_FOLDER")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.join(".n8n"));
        self.validate(&path)?;
        Ok(path)
    }
    fn scan(&self, text: &str) -> Result<Vec<PathBuf>> {
        let mut paths = vec![self.home.join(".n8n")];
        if !self.fixture
            && let Some(external) = std::env::var_os("N8N_USER_FOLDER")
        {
            paths.push(external.into());
        }
        if let Some(value) = env::first(text, "N8N_USER_FOLDER") {
            paths.push(value.into());
        }
        if !self.fixture {
            paths.push("/private/var/lib/n8n".into());
        }
        paths.push(self.home.join("n8n"));
        if !self.fixture
            && let Ok(entries) = fs::read_dir("/home")
        {
            for entry in entries.flatten() {
                check_active()?;
                paths.push(entry.path().join(".n8n"));
            }
        }
        let mut result = Vec::new();
        for path in paths {
            check_active()?;
            if !result.contains(&path)
                && self.validate(&path).is_ok()
                && path
                    .join("database.sqlite")
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && m.nlink() == 1)
            {
                result.push(path);
            }
        }
        Ok(result)
    }
}

impl N8n {
    fn data_dir(&self) -> Result<PathBuf> {
        self.profile(false)?.dir(&self.document()?.text)
    }
    pub(super) fn choose(&self, path: &Path, scanned: bool) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        let profile = self.profile(false)?;
        let file = self.document()?;
        profile.validate(path)?;
        if scanned && !profile.scan(&file.text)?.iter().any(|p| p == path) {
            return Err(conflict());
        }
        if !path.is_dir() {
            return Err(invalid());
        }
        let next = env::set(
            &file.text,
            "N8N_USER_FOLDER",
            path.to_str().ok_or_else(invalid)?,
        )?;
        self.write_document(&next, &file.revision)?;
        Ok(path.to_owned())
    }
    fn change(&self, req: db::Change) -> Result<bool> {
        let _files = lock(&self.files)?;
        let file = self.document()?;
        let dir = self.profile(false)?.dir(&file.text)?;
        if req.action != "ownerPassword" {
            return db::mutate(&dir, req, None);
        }
        let settings = env::settings(&file.text)?;
        let next = env::set(&file.text, "N8N_OWNER_PASSWORD", &req.password)?;
        db::mutate(
            &dir,
            req,
            settings.get("N8N_OWNER_EMAIL").map(String::as_str),
        )?;
        self.write_document(&next, &file.revision).map_err(|_| {
            Error::new(
                "ownerSync",
                "The database changed, but the environment file was not saved.",
            )
        })?;
        Ok(true)
    }
    fn reset(&self, request: Reset) -> Result<bool> {
        if !request.confirmed {
            return Err(invalid());
        }
        let _operation = lock(&self.operation)?;
        if lock(&self.service)?.has_child() {
            return Err(Error::new("busy", "Stop n8n first"));
        }
        let _files = lock(&self.files)?;
        let file = self.document()?;
        let dir = self.profile(false)?.dir(&file.text)?;
        reset::remove(&dir, &file.revision, &request.target)
    }
    pub(super) fn user_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("getDataDir", |_: Empty| {
                let _files = lock(&self.files)?;
                self.data_dir()
            }),
            ModuleOperation::new("scanDataDir", |_: Empty| {
                let _files = lock(&self.files)?;
                self.profile(false)?.scan(&self.document()?.text)
            }),
            ModuleOperation::new("setDataDir", |req: Selection| {
                self.choose(&req.path, true).map(|_| true)
            }),
            ModuleOperation::new("userList", |_: Empty| {
                let _files = lock(&self.files)?;
                db::list(&self.data_dir()?)
            }),
            ModuleOperation::new("userChange", |req: db::Change| self.change(req)),
            ModuleOperation::new("resetOwnerTarget", |_: Empty| {
                let _files = lock(&self.files)?;
                let file = self.document()?;
                target(&self.profile(false)?.dir(&file.text)?, &file.revision)
            }),
            ModuleOperation::new("resetOwnerDB", |req: Reset| self.reset(req)),
        ]
    }
}
