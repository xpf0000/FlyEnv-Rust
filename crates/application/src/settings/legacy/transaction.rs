//! Commit both preference stores under the shared settings lock.
use super::{FILE, Settings, digest, visibility};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};

const JOURNAL: &str = "legacy-preferences.pending.json";
const JOURNAL_LOCK: &str = "legacy-preferences.lock";
const PREFERENCE_LIMIT: usize = 2 * 1024 * 1024;
const JOURNAL_LIMIT: usize = PREFERENCE_LIMIT * 12;

fn access(root: &Path, write: bool) -> Result<Option<File>> {
    let path = root.join(JOURNAL_LOCK);
    let mut options = fs::OpenOptions::new();
    options.read(true).custom_flags(
        rustix::fs::OFlags::NOFOLLOW.bits() as i32 | rustix::fs::OFlags::NONBLOCK.bits() as i32,
    );
    let open_writer = || {
        options
            .clone()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&path)
    };
    let file = if write {
        open_writer()?
    } else {
        match options.open(&path).or_else(|error| {
            if error.kind() == ErrorKind::NotFound {
                open_writer()
            } else {
                Err(error)
            }
        }) {
            Ok(file) => file,
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound
                        | ErrorKind::PermissionDenied
                        | ErrorKind::ReadOnlyFilesystem
                ) && !path.try_exists()?
                    && !root.join(JOURNAL).try_exists()? =>
            {
                // Older readable profiles may be on a read-only root. A
                // transaction cannot start there without the journal lock.
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        }
    };
    if !file.metadata()?.is_file() {
        return Err(Error::new("ownership", "Invalid preference import lock"));
    }
    if write {
        file.lock()?
    } else {
        file.lock_shared()?
    }
    Ok(Some(file))
}

pub(super) fn read(path: &Path, limit: usize) -> Result<Option<String>> {
    read_file(path, limit, true)
}

fn read_file(path: &Path, limit: usize, check_name: bool) -> Result<Option<String>> {
    let file = match fs::OpenOptions::new()
        .read(true)
        .custom_flags(
            rustix::fs::OFlags::NOFOLLOW.bits() as i32 | rustix::fs::OFlags::NONBLOCK.bits() as i32,
        )
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let before = file.metadata()?;
    if !before.is_file() || before.nlink() > 1 || before.len() > limit as u64 {
        return Err(Error::new(
            "ownership",
            "Expected a bounded, regular preference file",
        ));
    }
    let stamp = |metadata: fs::Metadata| {
        (
            metadata.dev(),
            metadata.ino(),
            metadata.len(),
            metadata.ctime(),
            metadata.ctime_nsec(),
        )
    };
    let expected = stamp(before);
    let mut data = String::new();
    (&file).take(limit as u64 + 1).read_to_string(&mut data)?;
    if data.len() > limit
        || check_name
            && (stamp(file.metadata()?) != expected || stamp(path.symlink_metadata()?) != expected)
    {
        return Err(Error::new(
            "importConflict",
            "A preference file changed while reading",
        ));
    }
    Ok(Some(data))
}

#[derive(PartialEq, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub(crate) appearance: Option<String>,
    pub(crate) visibility: Option<String>,
}

impl Snapshot {
    pub(super) fn read(root: &Path) -> Result<Self> {
        Ok(Self {
            appearance: read(&root.join(FILE), PREFERENCE_LIMIT)?,
            visibility: read(&root.join(visibility::FILE), PREFERENCE_LIMIT)?,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Journal {
    before: Snapshot,
    appearance: String,
    visibility: String,
    receipt: String,
}

fn json<T: Serialize>(data: &T) -> Result<String> {
    serde_json::to_string_pretty(data).map_err(|error| Error::new("settings", error))
}

fn atomic(root: &Path, name: &str, data: &str) -> Result<()> {
    let mut temporary = tempfile::NamedTempFile::new_in(root)?;
    temporary.write_all(data.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(root.join(name))
        .map_err(|error| Error::from(error.error))?;
    Ok(())
}

fn sync(root: &Path) -> Result<()> {
    File::open(root)?.sync_all()?;
    Ok(())
}

fn remove_journal(root: &Path) -> Result<()> {
    fs::remove_file(root.join(JOURNAL))?;
    sync(root)
}

fn rollback(root: &Path, journal: &Journal) -> Result<()> {
    // Restore a file only while it still contains the bytes we published.
    let mut failure = None;
    for (name, before, after) in [
        (
            visibility::FILE,
            &journal.before.visibility,
            &journal.visibility,
        ),
        (FILE, &journal.before.appearance, &journal.appearance),
    ] {
        let path = root.join(name);
        let restored = (|| -> Result<()> {
            if read(&path, PREFERENCE_LIMIT)?.is_some_and(|data| &digest(&data) == after) {
                if let Some(before) = before {
                    atomic(root, name, before)?;
                } else {
                    fs::remove_file(path)?;
                }
                sync(root)?;
            }
            Ok(())
        })();
        if let Err(error) = restored {
            failure.get_or_insert(error);
        }
    }
    sync(root)?;
    if let Some(error) = failure {
        return Err(error);
    }
    remove_journal(root)
}

fn pending(root: &Path) -> Result<Option<Journal>> {
    // The journal is immutable. A reader may finish with its open file
    // after a successful commit unlinks the name.
    read_file(&root.join(JOURNAL), JOURNAL_LIMIT, false)?
        .map(|data| {
            serde_json::from_str(&data).map_err(|error| Error::new("importRecovery", error))
        })
        .transpose()
}

fn committed(root: &Path, journal: &Journal) -> bool {
    read_file(&root.join(visibility::FILE), PREFERENCE_LIMIT, false)
        .ok()
        .flatten()
        .and_then(|data| serde_json::from_str::<visibility::Preferences>(&data).ok())
        .is_some_and(|data| data.imported_from(&journal.receipt))
}

pub(crate) fn read_consistently<T>(
    root: &Path,
    inspect: impl FnOnce(Option<Snapshot>) -> Result<T>,
) -> Result<T> {
    let _journal_lock = access(root, false)?;
    let before = pending(root)?
        .filter(|journal| !committed(root, journal))
        .map(|journal| journal.before);
    inspect(before)
}

pub(crate) fn recover(root: &Path) -> Result<()> {
    if !root.join(JOURNAL).try_exists()? {
        return Ok(());
    }
    let _journal_lock = access(root, true)?;
    if let Some(journal) = pending(root)? {
        if committed(root, &journal) {
            sync(root)?;
            remove_journal(root)?;
        } else {
            rollback(root, &journal)?;
        }
    }
    Ok(())
}

pub(super) fn commit(
    root: &Path,
    before: Snapshot,
    settings: &Settings,
    visibility: &visibility::Preferences,
    receipt: String,
) -> Result<()> {
    let _journal_lock = access(root, true)?;
    let appearance = json(settings)?;
    let visibility = json(visibility)?;
    if appearance.len() > PREFERENCE_LIMIT || visibility.len() > PREFERENCE_LIMIT {
        return Err(Error::new("size", "The imported preferences are too large"));
    }
    let journal = Journal {
        before,
        appearance: digest(&appearance),
        visibility: digest(&visibility),
        receipt,
    };
    let data = json(&journal)?;
    if data.len() > JOURNAL_LIMIT {
        return Err(Error::new(
            "size",
            "The existing preferences are too large to back up",
        ));
    }
    atomic(root, JOURNAL, &data)?;
    let written = (|| {
        sync(root)?;
        if Snapshot::read(root)? != journal.before {
            return Err(Error::new(
                "importConflict",
                "The destination preferences changed before committing",
            ));
        }
        atomic(root, FILE, &appearance)?;
        sync(root)?;
        // The receipt is the commit marker. Publish it only after the
        // appearance file and its directory entry are durable.
        atomic(root, visibility::FILE, &visibility)?;
        sync(root)
    })();
    if let Err(error) = written {
        rollback(root, &journal)
            .map_err(|recovery| Error::new("importRecovery", format!("{error}; {recovery}")))?;
        return Err(error);
    }
    if let Err(error) = remove_journal(root) {
        tracing::warn!(%error, "Legacy preference import committed with journal cleanup pending");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_publish_recovers_exact_bytes_and_retains_an_external_change() -> Result<()> {
        let root = tempfile::tempdir()?;
        let root = root.path();
        let appearance = "{ \"theme\": \"dark\" }";
        let visible = "{ \"external\": true }";
        let prior = "{ \"theme\": \"light\" }\n";
        atomic(root, FILE, appearance)?;
        atomic(root, visibility::FILE, visible)?;
        atomic(
            root,
            JOURNAL,
            &json(&Journal {
                before: Snapshot {
                    appearance: Some(prior.into()),
                    visibility: None,
                },
                appearance: digest(appearance),
                visibility: digest("{}"),
                receipt: "receipt".into(),
            })?,
        )?;
        recover(root)?;
        assert_eq!(fs::read_to_string(root.join(FILE))?, prior);
        assert_eq!(fs::read_to_string(root.join(visibility::FILE))?, visible);
        assert!(!root.join(JOURNAL).exists());
        Ok(())
    }

    #[test]
    fn interrupted_second_write_restores_the_first_and_keeps_failed_recovery_evidence() -> Result<()>
    {
        let home = tempfile::tempdir()?;
        let root = home.path();
        let english = r##"{"locale":"en","theme":"light","accent":"#409eff"}"##;
        let chinese = r##"{"locale":"zh-CN","theme":"dark","accent":"#409eff"}"##;
        atomic(root, FILE, chinese)?;
        fs::create_dir(root.join(visibility::FILE))?;
        atomic(
            root,
            JOURNAL,
            &json(&Journal {
                before: Snapshot {
                    appearance: Some(english.into()),
                    visibility: None,
                },
                appearance: digest(chinese),
                visibility: digest("{}"),
                receipt: digest("source"),
            })?,
        )?;
        assert!(!crate::settings::get(root).unwrap().is_chinese());
        assert!(recover(root).is_err());
        assert_eq!(fs::read_to_string(root.join(FILE))?, english);
        assert!(root.join(JOURNAL).exists());
        fs::remove_dir(root.join(visibility::FILE))?;
        recover(root)?;
        assert!(!root.join(JOURNAL).exists());
        Ok(())
    }

    #[test]
    fn committed_receipt_keeps_imported_preferences_if_cleanup_was_interrupted() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path();
        let english = r##"{"locale":"en","theme":"light","accent":"#409eff"}"##;
        let chinese = r##"{"locale":"zh-CN","theme":"dark","accent":"#409eff"}"##;
        let receipt = digest("source");
        let visible = format!(r#"{{"showItem":{{}},"legacyImports":["{receipt}"]}}"#);
        atomic(root, FILE, chinese)?;
        atomic(root, visibility::FILE, &visible)?;
        atomic(
            root,
            JOURNAL,
            &json(&Journal {
                before: Snapshot {
                    appearance: Some(english.into()),
                    visibility: None,
                },
                appearance: digest(chinese),
                visibility: digest(&visible),
                receipt,
            })?,
        )?;
        assert!(crate::settings::get(root).unwrap().is_chinese());
        recover(root)?;
        assert!(crate::settings::get(root).unwrap().is_chinese());
        assert!(!root.join(JOURNAL).exists());
        Ok(())
    }
}
