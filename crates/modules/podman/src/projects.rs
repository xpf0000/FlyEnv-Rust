use super::*;
use flyenv_core::files;
use flyenv_module_api::{files::ConfigFile, module::ConfigProvider};
use flyenv_shared::preferences;
use sha2::{Digest, Sha256};

const FILE: &str = "podman-projects.json";
static EDIT: Mutex<()> = Mutex::new(());
#[derive(Deserialize, Serialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Project {
    pub id: String,
    name: String,
    pub flag: String,
    comment: String,
    pub paths: Vec<String>,
}

#[derive(Serialize, Deserialize, Default)]
// The desktop stored compose projects and mirrors in independent records.
#[serde(default)]
pub(super) struct Library {
    projects: Vec<Project>,
    mirrors: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    project: Project,
    previous: Project,
    selection: inventory::Selection,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Build {
    data: build::BuildRequest,
    token: String,
}

fn storage(e: String) -> Error {
    Error::new("storage", e)
}
impl Project {
    pub fn single(file: &str) -> Self {
        Self {
            id: String::new(),
            name: "container".into(),
            flag: String::new(),
            comment: String::new(),
            paths: vec![file.into()],
        }
    }
    fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty()
            || self.paths.is_empty()
            || (!self.flag.is_empty()
                && (!self.flag.as_bytes()[0].is_ascii_alphanumeric()
                    || !self.flag.bytes().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || b"_-".contains(&c)
                    })))
        {
            return Err(invalid());
        }
        Ok(())
    }
    pub fn check(&self, p: &Profile) -> Result<()> {
        self.validate()?;
        for name in &self.paths {
            Self::check_file(Path::new(name), p)?;
        }
        Ok(())
    }
    fn check_file(path: &Path, p: &Profile) -> Result<()> {
        if !path.is_absolute()
            || (p.fixture && !path.starts_with(&p.home))
            || !matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("yaml" | "yml")
            )
            || path.canonicalize()?.as_os_str() != path.as_os_str()
        {
            return Err(invalid());
        }
        files::checked_private_file(path, path.parent().ok_or_else(invalid)?)?;
        Ok(())
    }
}

impl Podman {
    pub(super) fn library(&self) -> Result<Library> {
        preferences::read(&self.root, FILE).map_err(storage)
    }
    pub(super) fn project(&self, id: &str) -> Result<Project> {
        self.library()?
            .projects
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(invalid)
    }
    pub(super) fn change(&self, r: Change, remove: bool) -> Result<Library> {
        let _guard = lock(&EDIT)?;
        let mut lib = self.library()?;
        let mut row = r.project;
        if !remove {
            if row.flag.is_empty() {
                return Err(invalid());
            }
            row.check(&self.profile(false)?)?;
        }
        if row.id.is_empty() && !remove {
            row.id = uuid::Uuid::new_v4().to_string();
            lib.projects.push(row);
        } else {
            let i = lib
                .projects
                .iter()
                .position(|p| p.id == row.id)
                .ok_or_else(invalid)?;
            let selected = &r.selection;
            if lib.projects[i] != r.previous || selected.id != row.id {
                return Err(invalid());
            }
            if remove {
                if !r.confirmed || lib.projects[i] != row {
                    return Err(invalid());
                }
                lib.projects.remove(i);
            } else {
                let old = &lib.projects[i];
                self.exclusive(&selected.name, |p| {
                    if p.project_command(selected, old, "ps")? {
                        p.project_command(selected, old, "down")?;
                    }
                    Ok(())
                })?;
                lib.projects[i] = row;
            }
        }
        preferences::write(&self.root, FILE, lib).map_err(storage)
    }
    pub(super) fn generate(&self, r: Build) -> Result<Library> {
        let _guard = lock(&EDIT)?;
        let mut lib = self.library()?;
        let d = r.data;
        let row = Project {
            id: uuid::Uuid::new_v4().to_string(),
            name: d.name.clone(),
            flag: d.flag.clone(),
            comment: d.comment.clone(),
            paths: vec![d.dir.clone()],
        };
        row.validate()?;
        if row.flag.is_empty() {
            return Err(invalid());
        }
        let p = self.profile(false)?;
        p.build(&d, &r.token)?;
        row.check(&p)?;
        let mirror = d.mirror.trim();
        if !mirror.is_empty() {
            lib.mirrors.retain(|m| m != mirror);
            lib.mirrors.insert(0, mirror.to_owned());
            lib.mirrors.truncate(10);
        }
        lib.projects.push(row);
        let saved = preferences::write(&self.root, FILE, lib).map_err(storage)?;
        if !p.fixture {
            let _ = tasks::reveal_export(Path::new(&d.dir));
        }
        Ok(saved)
    }
    fn document(&self, target: &str, save: Option<(&str, &str)>) -> Result<ConfigFile> {
        let _guard = lock(&EDIT)?;
        let (id, index) = target.split_once(':').ok_or_else(invalid)?;
        let row = self.project(id)?;
        let path = Path::new(
            row.paths
                .get(index.parse::<usize>().map_err(|_| invalid())?)
                .ok_or_else(invalid)?,
        );
        Project::check_file(path, &self.profile(false)?)?;
        let root = path.parent().ok_or_else(invalid)?;
        let identity = || files::file_id(&files::checked_private_file(path, root)?.metadata()?);
        let bind = |doc: &ConfigFile, ino: &str| {
            format!(
                "{target}:{:x}",
                Sha256::digest(format!("{}\0{ino}\0{}", path.display(), doc.revision))
            )
        };
        let ino = identity()?;
        let mut doc = files::read_config(path, root)?;
        if ino != identity()? {
            return Err(invalid());
        }
        if let Some((text, rev)) = save {
            if bind(&doc, &ino) != rev {
                return Err(Error::new("conflict", "Compose file changed"));
            }
            doc = files::save_private_config_bound(path, root, text, &doc.revision, &ino)?;
        }
        doc.revision = bind(&doc, &identity()?);
        Ok(doc)
    }
}
impl ConfigProvider for Podman {
    fn read(&self) -> Result<ConfigFile> {
        Err(invalid())
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.document(target, None)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        self.document(
            revision.rsplit_once(':').ok_or_else(invalid)?.0,
            Some((text, revision)),
        )
    }
}
