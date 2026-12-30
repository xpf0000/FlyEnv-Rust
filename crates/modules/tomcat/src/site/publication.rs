//! Publish a validated base while the host revision is locked. Rollback
//! touches only the exact contents written here, never the entire Catalina tree.
use super::*;
use flyenv_core::files::{read_config, save_private_config};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
type Identity = (u64, u64);
fn identity(path: &Path) -> Result<Option<Identity>> {
    if path.is_symlink() {
        return Err(invalid("Tomcat descriptor path changed"));
    }
    if !path.try_exists()? {
        return Ok(None);
    }
    if path.canonicalize()? != path {
        return Err(invalid("Tomcat configuration moved"));
    }
    let meta = path.symlink_metadata()?;
    #[cfg(unix)]
    return Ok(Some((meta.dev(), meta.ino())));
    #[cfg(windows)]
    Ok(Some(if meta.is_dir() {
        base::directory(path)?
    } else {
        flyenv_platform::windows_private::file_index(path)?
    }))
}

struct Edit {
    path: PathBuf,
    before: Option<String>,
    after: Option<String>,
    file: Option<Identity>,
}

#[derive(Default)]
pub(crate) struct Publication {
    base: Option<base::Identity>,
    dirs: BTreeMap<PathBuf, Option<Identity>>,
    edits: Vec<Edit>,
    applied: usize,
    created: Vec<PathBuf>,
}

impl Publication {
    pub(super) fn bind(&mut self, base: &Path) -> Result<()> {
        self.base = Some(base::Identity::capture(base)?);
        Ok(())
    }
    pub(super) fn change(
        &mut self,
        path: PathBuf,
        before: Option<String>,
        mut after: Option<String>,
    ) -> Result<()> {
        if let Some(text) = &mut after {
            if before.as_ref().is_some_and(|s| s.contains("\r\n")) {
                *text = text.replace("\r\n", "\n").replace('\n', "\r\n");
            }
            if text.len() as u64 > documents::MAX_FILE {
                return Err(invalid("Tomcat configuration exceeds one MiB"));
            }
        }
        if before != after {
            let parent = path
                .parent()
                .ok_or_else(|| invalid("Missing Tomcat directory"))?;
            for dir in parent.ancestors().take(2) {
                self.dirs.entry(dir.into()).or_insert(identity(dir)?);
            }
            let file = identity(&path)?;
            self.edits.push(Edit {
                path,
                before,
                after,
                file,
            });
        }
        Ok(())
    }
    fn check(&self, path: &Path, file: Option<Identity>) -> Result<()> {
        self.base
            .as_ref()
            .ok_or_else(|| invalid("Missing Tomcat base identity"))?
            .verify()?;
        for dir in path.ancestors().skip(1).take(2) {
            if self.dirs.get(dir) != Some(&identity(dir)?) {
                return Err(invalid("Tomcat descriptor directory changed"));
            }
        }
        if identity(path)? != file {
            return Err(invalid("Tomcat file was replaced"));
        }
        Ok(())
    }
    pub(crate) fn apply(&mut self, base: &Path) -> Result<()> {
        for i in 0..self.edits.len() {
            self.check(&self.edits[i].path, self.edits[i].file)?;
            let edit = &mut self.edits[i];
            if edit.before.is_none() {
                let parent = edit
                    .path
                    .parent()
                    .ok_or_else(|| invalid("Missing descriptor parent"))?;
                for dir in [base.join("conf/Catalina"), parent.to_owned()] {
                    if !dir.try_exists()? {
                        fs::create_dir(&dir)?;
                        self.dirs.insert(dir.clone(), identity(&dir)?);
                        self.created.push(dir.clone());
                    }
                    base::directory(&dir)?;
                }
            }
            replace(
                base,
                &edit.path,
                edit.before.as_deref(),
                edit.after.as_deref(),
            )?;
            edit.file = identity(&edit.path)?;
            self.applied += 1;
        }
        Ok(())
    }

    pub(crate) fn rollback(&mut self, base: &Path) -> Result<()> {
        let mut failure = None;
        for edit in self.edits[..self.applied].iter().rev() {
            if let Err(error) = self.check(&edit.path, edit.file) {
                failure = Some(error);
                continue;
            }
            if let Err(error) = replace(
                base,
                &edit.path,
                edit.after.as_deref(),
                edit.before.as_deref(),
            ) {
                failure = Some(error);
            }
        }
        for dir in self.created.iter().rev() {
            if self.base.as_ref().is_some_and(|v| v.verify().is_ok())
                && identity(dir).is_ok_and(|id| id.is_some() && self.dirs.get(dir) == Some(&id))
            {
                let _ = fs::remove_dir(dir);
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

fn replace(base: &Path, path: &Path, before: Option<&str>, after: Option<&str>) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("Missing configuration parent"))?;
    base::directory(parent)?;
    if let Some(expected) = before {
        if documents::read_source(path, base)? != expected {
            return Err(invalid("Tomcat configuration changed"));
        }
        let file = read_config(path, base)?;
        if file.text != expected {
            return Err(invalid("Tomcat configuration changed"));
        }
        if let Some(text) = after {
            save_private_config(path, base, text, &file.revision)?;
        } else {
            fs::remove_file(path)?;
        }
    } else if let Some(text) = after {
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        use std::io::Write;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        staged.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_conflict_rolls_back_only_this_publication() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for name in ["conf", "webapps", "logs", "work", "temp"] {
            fs::create_dir(base.join(name)).unwrap();
        }
        let first = base.join("conf/Catalina/test/ROOT.xml");
        let second = base.join("conf/server.xml");
        fs::write(&second, "new user text").unwrap();
        let mut plan = Publication::default();
        plan.bind(&base).unwrap();
        plan.change(first.clone(), None, Some("managed".into()))
            .unwrap();
        plan.change(second.clone(), Some("old".into()), Some("replace".into()))
            .unwrap();
        assert!(plan.apply(&base).is_err());
        assert!(first.exists());
        plan.rollback(&base).unwrap();
        assert!(!first.exists());
        assert_eq!(fs::read_to_string(second).unwrap(), "new user text");
    }

    #[test]
    fn rollback_refuses_replaced_parent_or_same_content_file() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for name in ["conf", "webapps", "logs", "work", "temp"] {
            fs::create_dir(base.join(name)).unwrap();
        }
        for move_parent in [true, false] {
            let parent = base.join(format!("conf/Catalina/test{move_parent}"));
            let file = parent.join("ROOT.xml");
            let mut plan = Publication::default();
            plan.bind(&base).unwrap();
            plan.change(file.clone(), None, Some("managed".into()))
                .unwrap();
            plan.apply(&base).unwrap();
            if move_parent {
                fs::rename(&parent, base.join("backup")).unwrap();
                fs::create_dir(&parent).unwrap();
            } else {
                fs::rename(&file, base.join("old-file")).unwrap();
            }
            fs::write(&file, "managed").unwrap();
            assert!(plan.rollback(&base).is_err());
            assert_eq!(fs::read_to_string(file).unwrap(), "managed");
        }
    }
    #[test]
    fn rollback_crlf_and_reject_oversized_output() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for name in ["conf", "webapps", "logs", "work", "temp"] {
            fs::create_dir(base.join(name)).unwrap();
        }
        let file = base.join("conf/server.xml");
        fs::write(&file, "before\r\n").unwrap();
        let mut plan = Publication::default();
        plan.bind(&base).unwrap();
        assert!(
            plan.change(file.clone(), None, Some("a".repeat(1024 * 1024 + 1)))
                .is_err()
        );
        plan.change(
            file.clone(),
            Some("before\r\n".into()),
            Some("after\n".into()),
        )
        .unwrap();
        plan.apply(&base).unwrap();
        plan.rollback(&base).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), "before\r\n");
    }
}
