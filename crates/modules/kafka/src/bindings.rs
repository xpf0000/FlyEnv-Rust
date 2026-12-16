//! Kafka binds a JDK to each launcher, independent of the Kafka version.
use super::{JavaQuery, KafkaModule};
use flyenv_core::files::checked_private_file;
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Installation, Phase},
};
use flyenv_platform::{command::command_output, java};
use flyenv_shared::{Error, Result, lock, preferences};
use serde::Serialize;
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::Duration,
};

const FILE: &str = "flyenv-kafka-java-bindings.json";
const MINIMUM: u32 = 17;
type Choices = BTreeMap<String, Binding>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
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
    pub candidates: Vec<Candidate>,
    pub bindings: Choices,
}

fn key(bin: &Path) -> String {
    let value = bin.to_string_lossy();
    let mut result = String::with_capacity(value.len());
    for ch in value.trim().chars() {
        if matches!(ch, '/' | '\\') {
            if !result.ends_with('/') {
                result.push('/');
            }
        } else {
            result.push(ch);
        }
    }
    if result.ends_with('/') {
        result.pop();
    }
    result
}

fn numeric(version: &str) -> Vec<u32> {
    let prefix = version
        .trim()
        .split(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | '_'))
        .next()
        .unwrap_or_default();
    let mut parts: Vec<_> = prefix
        .split(['.', '_'])
        .map_while(|s| s.parse().ok())
        .collect();
    while parts.last() == Some(&0) {
        parts.pop();
    }
    parts
}

impl Candidate {
    fn from_installation(row: Installation) -> Option<Self> {
        let parts = numeric(&row.version);
        let major = match parts.as_slice() {
            [1, second, ..] => *second,
            [first, ..] => *first,
            [] => row.components.get("num")?.get(..2)?.parse().ok()?,
        };
        (major >= MINIMUM).then_some(Self {
            home: row.install_dir,
            major,
            version: row.version,
        })
    }

    fn binding(&self) -> Binding {
        Binding {
            java_home: self.home.clone(),
            java_major: self.major,
        }
    }
}

impl KafkaModule {
    fn java_candidates(&self, query: JavaQuery) -> Result<Vec<Candidate>> {
        let mut rows: Vec<_> = (self.java_installations)(query)?
            .into_iter()
            .filter_map(Candidate::from_installation)
            .collect();
        rows.sort_by_cached_key(|row| {
            (
                Reverse(row.major),
                Reverse(numeric(&row.version)),
                row.home.clone(),
            )
        });
        Ok(rows)
    }

    pub(super) fn java_bindings(&self, query: JavaQuery) -> Result<Bindings> {
        let candidates = self.java_candidates(query)?;
        // Query the shared Java provider outside the file lock. Re-read the
        // latest choices under the same lock used by explicit selections.
        let _files = lock(&self.files)?;
        let mut bindings = self.read_bindings()?;
        let installed = lock(&self.verified)?;
        let previous = bindings.len();
        if self.bindings_ready.load(Ordering::Acquire) {
            bindings.retain(|bin, _| installed.contains_key(Path::new(bin)));
        }
        let mut changed = previous != bindings.len();
        if let Some(candidate) = candidates.first() {
            for (bin, row) in installed.iter() {
                let id = key(bin);
                if !bindings.contains_key(&id) && row.matches(bin) {
                    bindings.insert(id, candidate.binding());
                    changed = true;
                }
            }
        }
        drop(installed);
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
            .ok_or_else(|| {
                Error::new(
                    "javaRuntimeRequired",
                    "Select an installed Java 17+ runtime",
                )
            })?;
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Kafka service operation in progress"))?;
        let active = self.status()?;
        if active.bin.as_deref() == Some(bin)
            && matches!(
                active.state,
                Phase::Starting | Phase::Running | Phase::Stopping
            )
        {
            return Err(Error::new(
                "running",
                "Stop this Kafka version before changing Java",
            ));
        }
        let _files = lock(&self.files)?;
        self.verified_version(bin)?;
        let mut bindings = self.read_bindings()?;
        let selection = candidate.binding();
        let id = key(bin);
        if bindings.get(&id) != Some(&selection) {
            bindings.insert(id, selection.clone());
            self.store_bindings(&bindings)?;
        }
        Ok(selection)
    }

    pub(super) fn java_for_launch(&self, bin: &Path) -> Result<PathBuf> {
        let id = key(bin);
        let saved = lock(&self.files).and_then(|_files| self.read_bindings())?;
        if let Some(binding) = saved.get(&id) {
            return validate(binding);
        }
        let choices = self.java_bindings(JavaQuery::Load)?;
        validate(choices.bindings.get(&id).ok_or_else(|| {
            Error::new(
                "javaBindRequired",
                "Bind a Java 17+ runtime for Kafka first",
            )
        })?)
    }

    fn read_bindings(&self) -> Result<Choices> {
        self.check_root()?;
        let file = self.owner.path.join(FILE);
        if file.try_exists()? || file.is_symlink() {
            checked_private_file(&file, &self.owner.path)?;
        }
        let raw: BTreeMap<String, serde_json::Value> = preferences::read(&self.owner.path, FILE)
            .map_err(|err| Error::new("preferences", err))?;
        Ok(raw
            .into_iter()
            .filter_map(|(bin, value)| {
                let home = value.get("javaHome")?.as_str()?;
                let number = value.get("javaMajor")?;
                let major = number
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .or_else(|| number.as_str()?.trim().parse().ok())?;
                let id = key(Path::new(&bin));
                (!id.is_empty() && !home.trim().is_empty() && major > 0).then(|| {
                    (
                        id,
                        Binding {
                            java_home: home.into(),
                            java_major: major,
                        },
                    )
                })
            })
            .collect())
    }

    fn store_bindings(&self, bindings: &Choices) -> Result<()> {
        self.check_root()?;
        preferences::write(&self.owner.path, FILE, bindings)
            .map(drop)
            .map_err(|err| Error::new("preferences", err))
    }
}

fn validate(binding: &Binding) -> Result<PathBuf> {
    if binding.java_major < MINIMUM {
        return Err(Error::new("javaMajorUnsupported", binding.java_major));
    }
    let home = &binding.java_home;
    let dir = home.join("bin");
    let bin = dir.join("java");
    if !bin.is_file() || bin.canonicalize().ok().as_ref() != Some(&bin) {
        return Err(Error::new("javaBinNotFound", bin.display()));
    }
    let output = command_output(
        java::probe(&bin, home).current_dir(dir),
        Duration::from_secs(8),
    )?;
    let release = java::version(output)?;
    if !java::major(&release).is_some_and(|major| major >= MINIMUM) {
        return Err(Error::new("javaVersionTooOld", release));
    }
    Ok(home.clone())
}

#[cfg(test)]
mod tests;
