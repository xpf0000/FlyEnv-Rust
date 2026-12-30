//! The ordinary attempts have already failed when the first-choice dialog
//! opens. Retain exactly that continuation in the application, never a
//! renderer-supplied path, route, config snapshot or replacement payload.
use super::*;
use flyenv_module_api::files::LogCursor;

#[derive(Clone, Copy)]
pub(super) enum Next<'a> {
    Editor(&'a str),
    Default,
    Log(&'a str, Option<&'a LogCursor>),
    Merge(&'a disabled::Edit),
    Disabled,
    Restore { revision: &'a str, text: &'a str },
    Final,
}

fn wire(value: impl Serialize) -> Result<String> {
    serde_json::to_string(&value).map_err(|e| Error::new("wire", e))
}

impl PhpModule {
    // The broker calls this factory only for a pending method choice.
    // Immediate ordinary or authorized operations never copy a draft here.
    pub(super) fn pause(
        &self,
        row: &Installation,
        path: &Path,
        role: FileRole,
        write: Option<Write<'_>>,
        next: Next<'_>,
    ) -> Option<Resume> {
        if matches!(next, Next::Final) {
            return None;
        }
        // The controller may itself be reachable through the project's
        // shell provider. No pending request may extend either owner's life.
        let projects = Arc::downgrade(&self.projects);
        let files = Arc::downgrade(&self.files);
        let access = Arc::downgrade(self.access.as_ref()?);
        let reopen = move || {
            let expired = || Error::new("expired", "PHP document owner closed");
            Ok::<_, Error>(Self {
                projects: projects.upgrade().ok_or_else(expired)?,
                files: files.upgrade().ok_or_else(expired)?,
                access: Some(access.upgrade().ok_or_else(expired)?),
            })
        };
        let path = path.to_owned();
        let row = row.clone();
        let bytes = write.map(|w| (w.id.to_owned(), w.digest.to_owned(), w.bytes.to_vec()));
        let dispatch = move |module: &Self, row: &Installation, path: &Path| {
            let input = bytes.as_ref().map(|(id, digest, data)| Write {
                id,
                digest,
                bytes: data,
            });
            module.fallback(
                row,
                path,
                role,
                input,
                Error::new("permission", "Access denied"),
                Next::Final,
            )
        };
        Some(match next {
            Next::Editor(kind) => {
                let kind = kind.to_owned();
                Box::new(move || {
                    let module = reopen()?;
                    let mut files = lock(&module.files)?;
                    let read = dispatch(&module, &row, &path)?;
                    wire(Self::opened(&mut files, path, &kind, read)?)
                })
            }
            Next::Default => Box::new(move || {
                let module = reopen()?;
                let _guard = lock(&module.files)?;
                let read = dispatch(&module, &row, &path)?;
                wire(files::config_text(&read.bytes)?)
            }),
            Next::Log(kind, cursor) => {
                let kind = kind.to_owned();
                let cursor = cursor.cloned();
                Box::new(move || {
                    let module = reopen()?;
                    let files = lock(&module.files)?;
                    if module.log_path(&files, &kind)?.1 != path {
                        return Err(conflict());
                    }
                    let read = dispatch(&module, &row, &path)?;
                    wire(logs::protected_log(read, path, &kind, cursor.as_ref()))
                })
            }
            Next::Merge(edit) => {
                let edit = edit.clone();
                Box::new(move || {
                    let module = reopen()?;
                    let _guard = lock(&module.files)?;
                    let read = dispatch(&module, &row, &path)?;
                    wire(module.merge_disabled(&row, &path, &edit, read)?)
                })
            }
            Next::Disabled => Box::new(move || {
                let module = reopen()?;
                let _guard = lock(&module.files)?;
                dispatch(&module, &row, &path)?;
                wire(true)
            }),
            Next::Restore { revision, text } => {
                let revision = revision.to_owned();
                let text = text.to_owned();
                Box::new(move || {
                    let module = reopen()?;
                    let mut files = lock(&module.files)?;
                    let (kind, _) = revision.split_once('|').ok_or_else(conflict)?;
                    let before = IniRevision::from_read(&dispatch(&module, &row, &path)?)?;
                    if before.revision(kind) != revision {
                        return Err(conflict());
                    }
                    let saved = module.save_checked(&row, &path, &before, &text, Next::Final)?;
                    wire(Self::opened(&mut files, path, kind, saved)?)
                })
            }
            Next::Final => return None,
        })
    }
}
