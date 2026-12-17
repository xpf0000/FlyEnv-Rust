use super::*;
use flyenv_core::files::checked_private_file;
use flyenv_shared::preferences;
use std::io::{ErrorKind, Write};

const JOURNAL: &str = "legacy-import.pending.json";
const MARKER: &str = ".legacy-import-owner";
const PREFERENCES: &str = "preferences.json";
pub(super) const STAGE_PREFIX: &str = ".legacy-plan-";

fn is_stage(name: &str) -> bool {
    name.strip_prefix(STAGE_PREFIX).is_some_and(|suffix| {
        suffix.len() == 6 && suffix.bytes().all(|ch| ch.is_ascii_alphanumeric())
    })
}

#[derive(Serialize, Deserialize)]
struct Journal {
    id: String,
    stage: String,
    models: bool,
    runtimes: Vec<String>,
    runtime_parent_existed: bool,
    preferences_existed: bool,
    previous_selection: VersionPreferences,
    selected: Option<PathBuf>,
}

impl Journal {
    fn validate(&self) -> Result<()> {
        if self.id.len() != 64
            || !self.id.bytes().all(|ch| ch.is_ascii_hexdigit())
            || !is_stage(&self.stage)
            || self.runtimes.len() > 128
        {
            return Err(invalid());
        }
        Ok(())
    }

    fn directories(&self, root: &Path) -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        if self.models {
            paths.push(root.join("models"));
        }
        for tag in &self.runtimes {
            paths.push(runtime::target(root, tag)?);
        }
        Ok(paths)
    }
}

fn exists(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn sync_directory(path: &Path) -> Result<()> {
    fs::File::open(path)?.sync_all()?;
    Ok(())
}

fn sync_staged_tree(path: &Path) -> Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            sync_staged_tree(&entry.path())?;
        }
    }
    sync_directory(path)
}

fn owned_marker(directory: &Path, id: &str) -> Result<Option<PathBuf>> {
    let marker = directory.join(MARKER);
    if !exists(&marker)? {
        return Ok(None);
    }
    if directory.canonicalize()? != directory {
        return Err(conflict("The import directory identity changed"));
    }
    let path = checked_private_file(&marker, directory)?;
    let mut stored = String::new();
    fs::File::open(&path)?
        .take(65)
        .read_to_string(&mut stored)?;
    if stored != id {
        return Err(conflict(
            "The import directory is owned by another operation",
        ));
    }
    Ok(Some(path))
}

fn mark(dir: &Path, id: &str) -> Result<()> {
    let mut file = fs::File::create_new(dir.join(MARKER))?;
    file.write_all(id.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

fn restore_preferences(root: &Path, journal: &Journal) -> Result<()> {
    let Some(imported) = &journal.selected else {
        return Ok(());
    };
    let current = version_preferences::read(root)?;
    if current.selected != imported.to_string_lossy() {
        return Ok(());
    }
    let path = root.join(PREFERENCES);
    if journal.preferences_existed {
        preferences::write(root, PREFERENCES, &journal.previous_selection)
            .map_err(|e| Error::new("importRollback", e))?;
    } else {
        checked_private_file(&path, root)?;
        fs::remove_file(path)?;
    }
    Ok(())
}

pub(crate) fn recover(root: &Path, profiles: &profiles::Profiles) -> Result<()> {
    let path = root.join(JOURNAL);
    if !exists(&path)? {
        return Ok(());
    }
    let path = checked_private_file(&path, root)?;
    let file = fs::File::open(&path)?;
    if file.metadata()?.len() > 1024 * 1024 {
        return Err(invalid());
    }
    let journal: Journal = serde_json::from_reader(file).map_err(|_| invalid())?;
    journal.validate()?;
    let committed = profiles.legacy_commit_present(&journal.id)?;
    sync_directory(root)?;
    if !committed {
        restore_preferences(root, &journal)?;
    }
    for dir in journal.directories(root)? {
        if let Some(marker) = owned_marker(&dir, &journal.id)? {
            if committed {
                fs::remove_file(marker)?;
            } else {
                fs::remove_dir_all(&dir)?;
            }
            if committed {
                sync_directory(&dir)?;
            }
            if let Some(parent) = dir.parent() {
                sync_directory(parent)?;
            }
        }
    }
    if !committed && !journal.runtime_parent_existed && root.join("runtimes").is_dir() {
        match fs::remove_dir(root.join("runtimes")) {
            Ok(()) => (),
            Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => (),
            Err(error) => return Err(error.into()),
        }
    }
    let stage = root.join(&journal.stage);
    if exists(&stage)? && stage.canonicalize()? == stage {
        fs::remove_dir_all(stage)?;
    }
    fs::remove_file(path)?;
    sync_directory(root)
}

pub(crate) fn recover_at_startup(root: &Path, profiles: &profiles::Profiles) -> Result<()> {
    recover(root, profiles)?;
    // The managed directory lease is held and no imports are active yet.
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(is_stage) && entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

pub(super) fn commit(
    module: &LlamaModule,
    plan: &Plan,
    models: bool,
    runtimes: &[runtime::Runtime],
    selected: Option<&Path>,
    settings: profiles::Settings,
) -> Result<Option<String>> {
    let root = &module.owner.path;
    let stage = plan.dir.path();
    let base = root.join("runtimes");
    recover(root, &module.profiles)?;
    let journal = Journal {
        id: plan.id.clone(),
        stage: stage
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(invalid)?
            .into(),
        models,
        runtimes: runtimes.iter().map(|row| row.release.clone()).collect(),
        runtime_parent_existed: exists(&base)?,
        preferences_existed: exists(&root.join(PREFERENCES))?,
        previous_selection: version_preferences::read(root)?,
        selected: selected.map(Path::to_owned),
    };
    journal.validate()?;
    if models {
        mark(&stage.join("models"), &journal.id)?;
    }
    for item in runtimes {
        mark(&item.path, &journal.id)?;
    }
    sync_staged_tree(stage)?;
    preferences::write(root, JOURNAL, &journal).map_err(|e| Error::new("importJournal", e))?;
    sync_directory(root)?;
    let written = (|| {
        if !runtimes.is_empty() {
            let path = module.owner.create_subdirectory(Path::new("runtimes"))?;
            if path != base || base.symlink_metadata()?.is_symlink() {
                return Err(conflict("The destination runtime directory changed"));
            }
        }
        for destination in journal.directories(root)? {
            flyenv_platform::command::check_active()?;
            let source = stage.join(destination.strip_prefix(root).map_err(|_| invalid())?);
            runtime::rename_exclusive(&source, &destination)?;
            // Count the published child before replacing any settings.
            if let Some(parent) = destination.parent() {
                sync_directory(parent)?;
            }
        }
        if let Some(bin) = selected {
            let mut target = version_preferences::read(root)?;
            target.selected = bin.to_str().ok_or_else(invalid)?.into();
            version_preferences::save(root, target, |bin| Ok(runtime::verify(root, bin).is_ok()))?;
        }
        module.profiles.install_legacy(settings, &journal.id)
    })();
    let cleanup = recover(root, &module.profiles);
    match (written, cleanup) {
        (Ok(()), Ok(())) => Ok(None),
        (Ok(()), Err(error)) => Ok(Some(format!(
            "Imported. Cleanup will be retried on reopening: {}",
            error.message
        ))),
        (Err(error), Ok(())) => Err(error),
        (Err(error), Err(rollback)) => Err(Error::new(
            "importRollback",
            format!(
                "{}\nRollback will be retried on reopening: {}",
                error.message, rollback.message
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopening_rolls_back_owned_partial_publish_and_removes_abandoned_stage() -> Result<()> {
        let home = tempfile::tempdir()?;
        let base = home.path().canonicalize()?;
        let root = {
            let app = LlamaModule::new(&base)?;
            app.owner.path.clone()
        };
        let imported = runtime::target(&root, "b100")?;
        let stale_stage = root.join(".legacy-plan-Zb213X");
        let other_stage = root.join(".legacy-plan-other-data");
        let models = root.join("models");
        let foreign = runtime::target(&root, "b200")?;
        for dir in [&stale_stage, &other_stage, &models, &foreign, &imported] {
            fs::create_dir_all(dir)?;
        }
        fs::write(stale_stage.join("partial-copy.gguf"), b"incomplete")?;
        fs::write(foreign.join("keep"), b"already-present")?;
        let selected = imported.join("llama-server");
        let journal = Journal {
            id: "d".repeat(64),
            stage: ".legacy-plan-NQ627i".into(),
            models: true,
            runtimes: vec!["b100".into(), "b200".into()],
            runtime_parent_existed: true,
            preferences_existed: true,
            previous_selection: VersionPreferences {
                selected: "previous".into(),
                ..Default::default()
            },
            selected: Some(selected.clone()),
        };
        mark(&models, &journal.id)?;
        mark(&imported, &journal.id)?;
        preferences::write(&root, JOURNAL, &journal).map_err(|e| Error::new("fixture", e))?;
        preferences::write(
            &root,
            PREFERENCES,
            &VersionPreferences {
                selected: selected.to_string_lossy().into(),
                ..Default::default()
            },
        )
        .map_err(|e| Error::new("fixture", e))?;

        let reopened = LlamaModule::new(&base)?;
        assert!(!models.exists());
        assert!(!imported.exists());
        assert!(!stale_stage.exists());
        assert!(other_stage.is_dir());
        assert!(foreign.join("keep").is_file());
        assert!(!root.join(JOURNAL).exists());
        assert_eq!(reopened.get_preferences()?.selected, "previous");
        Ok(())
    }
}
