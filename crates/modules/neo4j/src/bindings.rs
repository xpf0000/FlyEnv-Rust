//! Persistent JDK choices and validation shared by the Neo4j table and launch.
use super::{JavaQuery, Neo4jModule, policy};
use flyenv_core::files::checked_private_file;
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Installation, Phase},
};
use flyenv_platform::{command::command_output, java};
use flyenv_shared::{Error, Result, lock, preferences};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

const FILE: &str = "java-bindings.json";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Binding {
    pub java_home: PathBuf,
    pub java_major: u32,
}

#[derive(Serialize)]
pub(super) struct Candidate {
    pub home: PathBuf,
    pub major: u32,
    pub version: String,
}

#[derive(Serialize)]
pub(super) struct Bindings {
    candidates: Vec<Candidate>,
    bindings: BTreeMap<PathBuf, Binding>,
}

impl Neo4jModule {
    pub(super) fn java_bindings(&self, query: JavaQuery) -> Result<Bindings> {
        let candidates = self.java_candidates(query)?;
        let _files = lock(&self.files)?;
        let mut bindings = self.read_bindings()?;
        let installed = lock(&self.verified)?;
        let mut changed = false;
        for (bin, row) in installed.iter() {
            if bindings.contains_key(bin) || !row.matches(bin) {
                continue;
            }
            if let Some(candidate) = recommended(&candidates, &row.version) {
                bindings.insert(bin.clone(), candidate.binding());
                changed = true;
            }
        }
        if changed {
            self.store_bindings(&bindings)?;
        }
        Ok(Bindings {
            candidates,
            bindings,
        })
    }

    pub(super) fn select_java(&self, bin: &Path, home: &Path) -> Result<Binding> {
        let candidate = self
            .java_candidates(JavaQuery::Load)?
            .into_iter()
            .find(|row| row.home == home)
            .ok_or_else(|| Error::new("java", "Select an installed Java runtime"))?;
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Neo4j service operation in progress"))?;
        let active = self.status()?;
        if active.bin.as_deref() == Some(bin)
            && matches!(
                active.state,
                Phase::Starting | Phase::Running | Phase::Stopping
            )
        {
            return Err(Error::new(
                "running",
                "Stop this Neo4j version before changing Java",
            ));
        }
        let row = self.verified_installation(bin)?;
        let binding = candidate.binding();
        self.validate_java(&row.version, &binding)?;
        let _files = lock(&self.files)?;
        let mut bindings = self.read_bindings()?;
        bindings.insert(bin.into(), binding.clone());
        self.store_bindings(&bindings)?;
        Ok(binding)
    }

    pub(super) fn java_for_launch(&self, bin: &Path, version: &str) -> Result<PathBuf> {
        let saved = lock(&self.files).and_then(|_files| self.read_bindings())?;
        if let Some(binding) = saved.get(bin) {
            return self.validate_java(version, binding);
        }
        let available = self.java_bindings(JavaQuery::Load)?;
        let binding = available.bindings.get(bin).ok_or_else(|| {
            Error::new(
                "java",
                "Select a compatible Java runtime before starting Neo4j",
            )
        })?;
        self.validate_java(version, binding)
    }

    fn validate_java(&self, version: &str, binding: &Binding) -> Result<PathBuf> {
        let allowed = policy::java_majors(version);
        let home = binding
            .java_home
            .canonicalize()
            .map_err(|err| Error::new("java", err))?;
        let bin = home.join("bin/java");
        if home != binding.java_home || !bin.is_file() {
            return Err(Error::new(
                "java",
                "The selected Neo4j Java runtime changed or was removed",
            ));
        }
        let release = java::version(command_output(
            &mut java::probe(&bin, &home),
            Duration::from_secs(8),
        )?)?;
        let major = java::major(&release);
        if !major.is_some_and(|major| allowed.contains(&major)) {
            return Err(Error::new(
                "java",
                format!("Java {release} is not compatible with Neo4j {version}"),
            ));
        }
        if major != Some(binding.java_major) {
            return Err(Error::new(
                "java",
                format!(
                    "The selected Neo4j Java runtime now reports Java {release}; select it again"
                ),
            ));
        }
        Ok(home)
    }

    pub(super) fn forget_managed_bindings(&self, directory: &Path) -> Result<()> {
        let _files = lock(&self.files)?;
        if directory.try_exists()? {
            return Ok(());
        }
        let mut bindings = self.read_bindings()?;
        let count = bindings.len();
        bindings.retain(|bin, _| !bin.starts_with(directory));
        if count != bindings.len() {
            self.store_bindings(&bindings)?;
        }
        Ok(())
    }

    fn java_candidates(&self, query: JavaQuery) -> Result<Vec<Candidate>> {
        let mut candidates: Vec<_> = (self.java_installations)(query)?
            .into_iter()
            .filter_map(Candidate::from_installation)
            .collect();
        candidates.sort_by_cached_key(|candidate| {
            (
                std::cmp::Reverse(java::release_order(&candidate.version)),
                candidate.home.clone(),
            )
        });
        Ok(candidates)
    }

    fn read_bindings(&self) -> Result<BTreeMap<PathBuf, Binding>> {
        let file = self.owner.path.join(FILE);
        if file.try_exists()? || file.is_symlink() {
            checked_private_file(&file, &self.owner.path)?;
        }
        preferences::read(&self.owner.path, FILE).map_err(|err| Error::new("preferences", err))
    }

    fn store_bindings(&self, value: &BTreeMap<PathBuf, Binding>) -> Result<()> {
        preferences::write(&self.owner.path, FILE, value)
            .map(|_| ())
            .map_err(|err| Error::new("preferences", err))
    }
}

fn recommended<'a>(candidates: &'a [Candidate], version: &str) -> Option<&'a Candidate> {
    let allowed = policy::java_majors(version);
    candidates
        .iter()
        .filter(|candidate| allowed.contains(&candidate.major))
        .max_by_key(|candidate| {
            (
                candidate.major == policy::RECOMMENDED_JAVA,
                java::release_order(&candidate.version),
            )
        })
}

impl Candidate {
    fn from_installation(install: Installation) -> Option<Self> {
        let major = java::major(&install.version)?;
        Some(Self {
            home: install.install_dir,
            major,
            version: install.version,
        })
    }

    fn binding(&self) -> Binding {
        Binding {
            java_home: self.home.clone(),
            java_major: self.major,
        }
    }
}
