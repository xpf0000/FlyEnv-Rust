//! The default button tests existence. The log watcher tests for changes.
//! Neither observation reads the protected body or requests elevation.
use super::{FileRole, PhpModule, Result, files, lock};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::ErrorKind};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observe {
    kind: String,
}

#[derive(Default, Serialize)]
pub(super) struct State {
    exists: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    empty: Option<bool>,
    stamp: String,
}

impl PhpModule {
    pub(super) fn document_state(&self, request: Observe) -> Result<State> {
        let guard = lock(&self.files)?;
        let (path, role) = if request.kind.ends_with(":ini") {
            let row = self.resolve(&request.kind, "ini")?;
            (
                row.install_dir.join("php.ini.default"),
                FileRole::DefaultIni,
            )
        } else {
            (self.log_path(&guard, &request.kind)?.1, FileRole::ErrorLog)
        };
        if path.as_os_str().is_empty() {
            return Ok(State::default());
        }
        let mut hash = Sha256::new();
        hash.update(path.as_os_str().as_encoded_bytes());
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_file() => meta,
            Ok(_) => return Ok(State::default()),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(State::default()),
            // If the metadata itself is unavailable, only a deliberate
            // refresh may attempt another protected read of the same path.
            Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                return Ok(State {
                    exists: role == FileRole::ErrorLog,
                    empty: None,
                    stamp: format!("{:x}", hash.finalize()),
                });
            }
            Err(e) => return Err(e.into()),
        };
        // Same-size rotation can also preserve creation and modification
        // times. Use the physical file identity whenever attributes allow it.
        if let Ok(id) = files::windows::selected_id(&path) {
            hash.update(id);
        }
        hash.update(meta.len().to_le_bytes());
        hash.update(format!("{:?}", meta.modified()?));
        Ok(State {
            exists: true,
            empty: Some(meta.len() == 0),
            stamp: format!("{:x}", hash.finalize()),
        })
    }
}
