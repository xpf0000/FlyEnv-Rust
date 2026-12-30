use super::super::{Access, Saved, WindowsElevationMethod, is_default_root, settings_root};
use super::{Action, Error, IMPORT_LIMIT, Path, Result, Target, expired, import_readback, under};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use flyenv_core::files;
use flyenv_platform::{
    discovery::windows::external_path, windows_helper as platform, windows_private,
};
use flyenv_shared::lock;
use std::sync::Arc;

const IMAGE_LIMIT: usize = 6 * 1024 * 1024;

fn changed() -> Error {
    Error::new("importConflict", "The selected file changed")
}

fn stamp(path: &Path, image: bool) -> Result<String> {
    match windows_private::selected_stamp(path) {
        Ok((id, size)) => {
            if !image && size > IMPORT_LIMIT as u64 {
                return Err(Error::new("size", "Configuration import exceeds 5 MiB"));
            }
            Ok(id)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && image => {
            let parent = path.parent().ok_or_else(expired)?;
            Ok(format!(
                "create.{}",
                windows_private::selected_directory_id(parent)?
            ))
        }
        Err(e) => Err(e.into()),
    }
}

fn selected(root: &Path, path: &Path, image: bool) -> Result<Target> {
    if !is_default_root(root) || !under(root, path, image) {
        return Err(expired());
    }
    let dir = path.parent().ok_or_else(expired)?;
    let canonical = dir.canonicalize()?;
    if !external_path(canonical.to_str().ok_or_else(expired)?)
        .eq_ignore_ascii_case(dir.to_str().ok_or_else(expired)?)
    {
        return Err(changed());
    }
    Ok(Target {
        path: path.to_owned(),
        stamp: stamp(path, image)?,
        parents: Vec::new(),
    })
}

fn preview_target(root: &Path, path: &Path) -> Result<Target> {
    let mut target = match selected(root, path, true) {
        Ok(target) => target,
        // Ordinary mkdir is allowed only for a new preview in the original
        // picker scope. A replaced file never becomes an absent file.
        Err(e) if e.code == "missing" && under(root, path, true) && is_default_root(root) => {
            Target {
                path: path.to_owned(),
                stamp: "missing".into(),
                parents: Vec::new(),
            }
        }
        Err(e) => return Err(e),
    };
    if target.stamp.starts_with("create.") || target.stamp == "missing" {
        for dir in path.ancestors().skip(1).filter(|d| d.starts_with(root)) {
            if let Ok(id) = windows_private::selected_directory_id(dir) {
                target.parents.push((dir.to_owned(), id));
            }
        }
    }
    Ok(target)
}

fn verify_preview(root: &Path, target: &mut Target, retry: bool) -> Result<()> {
    match selected(root, &target.path, true) {
        Ok(now) if now.stamp == target.stamp => return Ok(()),
        Err(e) if e.code == "missing" && !target.parents.is_empty() => {}
        _ => return Err(changed()),
    }
    if !retry {
        // Let the first ordinary export report the missing directory.
        return Ok(());
    }
    let mut absent = Vec::new();
    let mut dir = target.path.parent().ok_or_else(changed)?;
    loop {
        match windows_private::selected_directory_id(dir) {
            Ok(id) if target.parents.iter().any(|(p, s)| p == dir && *s == id) => break,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && dir != root => {
                absent.push(dir);
                dir = dir.parent().ok_or_else(changed)?;
            }
            _ => return Err(changed()),
        }
    }
    // If another process recreates a component first, that is a different
    // selection. Never follow an inserted reparse point or grant mkdir to
    // either elevated peer.
    for path in absent.into_iter().rev() {
        let parent = path.parent().ok_or_else(changed)?;
        let actual = parent.canonicalize()?;
        if !external_path(actual.to_str().ok_or_else(changed)?)
            .eq_ignore_ascii_case(parent.to_str().ok_or_else(changed)?)
        {
            return Err(changed());
        }
        std::fs::create_dir(path)?;
        windows_private::selected_directory_id(path)?;
    }
    let rebound = selected(root, &target.path, true)?;
    if !rebound.stamp.starts_with("create.") {
        return Err(changed());
    }
    *target = rebound;
    Ok(())
}

impl crate::AppContext {
    pub(crate) fn import_selected_document(&self, path: &Path) -> Result<String> {
        // Selection alone never prompts. A normal load, an I/O error or
        // an invalid encoding cannot be turned into an admin operation.
        let original = match files::import_config(path) {
            Err(error) if error.code == "permission" => error,
            result => return result,
        };
        let target = selected(&self.root, path, false)
            .map_err(|e| if e.code == "size" { e } else { original })?;
        match files::import_config(path) {
            Ok(value) => super::checked_retry(&target, selected(&self.root, path, false), value),
            Err(e) if e.code == "permission" => self.windows_privilege.submit(
                &self.root,
                Action {
                    target,
                    image: None,
                },
            ),
            result => result,
        }
    }
    /// The UI cannot introduce this path through an application request.
    /// Called solely by the system save dialog before returning to TSX.
    pub fn remember_preview_destination(&self, path: &Path, preview: &str) {
        if preview.parse::<u64>().is_err() {
            return;
        }
        if let Ok(mut state) = lock(&self.windows_privilege.control) {
            state.picked.previews.remove(preview);
            if let Ok(target) = preview_target(&self.root, path) {
                state.picked.previews.insert(preview.to_owned(), target);
            }
        }
    }
    pub fn resume_selected_file(&self, ticket: &str, cancel: bool) -> Result<Option<String>> {
        self.admission.request(false, || {
            let pending = lock(&self.windows_privilege.control)?
                .picked
                .take(ticket, cancel)?;
            // Never hold the coordinator lock during a business callback or
            // user authorization. The ticket is already consumed on failure.
            match pending {
                None => Ok(None),
                Some(super::Job::Document(resume)) => resume().map(Some),
                Some(super::Job::Picker(action)) => {
                    let prefs = settings_root(&self.root);
                    let method = Saved::load(&prefs)?.confirmed().ok_or_else(expired)?;
                    self.windows_privilege
                        .execute_selected(&self.root, method, action)
                        .map(Some)
                }
            }
        })
    }
}

pub(crate) fn preview_access(
    root: &Path,
    owner: Arc<Access>,
) -> Option<flyenv_tools::PreviewDestination> {
    if !is_default_root(root) {
        return None;
    }
    let root = root.to_owned();
    let selections = owner.clone();
    Some(flyenv_tools::PreviewDestination {
        retire: Arc::new(move |id| {
            if let Ok(mut state) = lock(&selections.control) {
                state.picked.previews.remove(id);
            }
        }),
        claim: Arc::new(move |path, preview| {
            let Some(mut target) = lock(&owner.control)?.picked.preview(preview, path) else {
                return Ok(None);
            };
            // Validate even before the first ordinary save. If the file or its
            // parent was replaced, never treat it as an unselected destination.
            verify_preview(&root, &mut target, false)?;
            let root = root.clone();
            let owner = owner.clone();
            Ok(Some(Box::new(move |bytes, original| {
                verify_preview(&root, &mut target, true)?;
                // This retry can only use bytes produced by the verified preview
                // and the already selected destination. It is never a batch retry.
                match files::export_bytes(&target.path, &root.join("tools"), bytes) {
                    Ok(()) => Ok(true),
                    Err(e) if e.code == "permission" && bytes.len() > IMAGE_LIMIT => Err(original),
                    Err(e) if e.code == "permission" => owner
                        .submit(
                            &root,
                            Action {
                                target,
                                image: Some(bytes.to_vec()),
                            },
                        )
                        .map(|_| true),
                    Err(e) => Err(e),
                }
            })))
        }),
    })
}

impl Access {
    fn submit(&self, root: &Path, action: Action) -> Result<String> {
        if platform::elevated()? {
            return Err(Error::new("permission", "The selected file was denied"));
        }
        let prefs = settings_root(root);
        let mut state = lock(&self.control)?;
        let Some(method) = Saved::load(&prefs)?.confirmed() else {
            if state.choice.is_none() {
                state.sequence += 1;
                state.choice = Some(format!("file-{}-{}", state.revision, state.sequence));
            }
            let id = state.choice.clone().ok_or_else(expired)?;
            let path = action.target.path.clone();
            let method = if action.image.is_some() {
                "writeBufferBase64ByRoot"
            } else {
                "readFileByRoot"
            };
            let ticket = state.picked.issue(&id, action)?;
            return Err(Error::new(
                "windowsPickedFileChoice",
                serde_json::json!({
                    "id":id,"ticket":ticket,"operation":format!("tools/{method}"),
                    "reason":{"items":[{"kind":method,"target":path}]}
                }),
            ));
        };
        drop(state);
        self.execute_selected(root, method, action)
    }

    fn execute_selected(
        &self,
        root: &Path,
        method: WindowsElevationMethod,
        action: Action,
    ) -> Result<String> {
        let _lease = self.acquire(&settings_root(root), Some(method))?;
        let Target {
            path,
            stamp: expected,
            ..
        } = action.target;
        let image = action.image.as_deref();
        if selected(root, &path, image.is_some())?.stamp != expected {
            return Err(changed());
        }
        let body = image.map(|bytes| STANDARD.encode(bytes));
        let raw = platform::selected_document(
            root,
            method == WindowsElevationMethod::Helper,
            &path,
            &expected,
            body.as_deref(),
        )?;
        if image.is_some() {
            return Ok(String::new());
        }
        let bytes = import_readback(&raw, &expected)?;
        if stamp(&path, false)? != expected {
            return Err(changed());
        }
        files::config_text(&bytes)
    }
}
