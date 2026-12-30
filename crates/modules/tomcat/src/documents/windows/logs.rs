use super::*;

impl TomcatModule {
    pub(super) fn log_file(&self, kind: &str) -> Result<Target> {
        let (path, root) = self.log_target(kind)?;
        let role = if kind.starts_with("site:") {
            FileRole::SiteLog
        } else {
            FileRole::Console
        };
        Ok(Target {
            kind: kind.to_owned(),
            role,
            path,
            root,
        })
    }

    pub(super) fn reveal_file(&self, kind: &str) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let (path, root) = self.log_target(kind)?;
        let path = files::checked_private_file(&path, &root)?;
        managed::selected_id(&path)?;
        Ok(path)
    }

    pub(super) fn read_bound_log(
        &self,
        kind: &str,
        cursor: Option<&LogCursor>,
    ) -> Result<LogChunk> {
        let mut edits = lock(&self.files)?;
        let target = self.log_file(kind)?;
        match self.ordinary(&target, || {
            managed::log(&target.path, &target.root, kind, cursor)
        }) {
            Ok(file) => Ok(file),
            Err(error) => {
                let cursor = cursor.cloned();
                self.after_denial(
                    &mut edits,
                    &target,
                    error,
                    None,
                    move |_, _, target, file| {
                        Ok(managed::protected_log(
                            file,
                            target.path.clone(),
                            &target.kind,
                            cursor.as_ref(),
                        ))
                    },
                )
            }
        }
    }

    pub(super) fn clear_bound_log(&self, kind: &str, id: Option<&str>) -> Result<LogChunk> {
        let mut edits = lock(&self.files)?;
        let target = self.log_file(kind)?;
        let error = match self.ordinary(&target, || {
            managed::clear(&target.path, &target.root, kind, id)
        }) {
            Err(e) if e.code == "permission" && self.may_access(&target) => e,
            result => return result,
        };
        // A legacy clear without a displayed cursor has no authority to elevate.
        let Some(id) = id else { return Err(error) };
        let (identity, digest) = managed::clear_evidence(&target.path, &target.root, id)?;
        let edit = Write {
            id: &identity,
            digest: &digest,
            bytes: &[],
        };
        self.after_denial(
            &mut edits,
            &target,
            error,
            Some(edit),
            |_, _, target, file| {
                Ok(managed::protected_log(
                    file,
                    target.path.clone(),
                    &target.kind,
                    None,
                ))
            },
        )
    }
}

#[cfg(windows)]
impl LogProvider for TomcatModule {
    fn log_path_for_reveal(&self, kind: &str) -> Result<PathBuf> {
        self.reveal_file(kind)
    }
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        self.read_bound_log(kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        self.clear_bound_log(kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        self.clear_bound_log(kind, None)
    }
}
