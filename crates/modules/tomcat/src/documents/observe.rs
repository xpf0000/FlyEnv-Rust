//! The default button and the log watcher observe metadata without reading
//! the file or requesting access on behalf of a refresh timer.
use super::*;
use serde::Deserialize;
use std::io::ErrorKind;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observe {
    pub kind: String,
}

#[derive(Default, Serialize)]
pub struct DocumentState {
    pub exists: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty: Option<bool>,
    pub stamp: String,
}
impl TomcatModule {
    pub(crate) fn document_state(&self, kind: &str) -> Result<DocumentState> {
        let _guard = lock(&self.files)?;
        let template = !kind.starts_with("site:") && kind.ends_with(".xml");
        let path = if template {
            let doc = self.selected_documents()?;
            let (_, file) = Self::document_path(&doc, Some(kind))?;
            file.with_extension("xml.default")
        } else {
            self.log_target(kind)?.0
        };
        let mut marker = DefaultHasher::new();
        path.hash(&mut marker);
        let details = fs::symlink_metadata(&path).and_then(|meta| {
            if !meta.file_type().is_file() {
                return Ok(None);
            }
            Ok(Some((meta.len(), meta.modified()?)))
        });
        let empty = match details {
            Ok(Some((size, time))) => {
                #[cfg(windows)]
                files::windows::selected_id(&path).ok().hash(&mut marker);
                #[cfg(unix)]
                files::file_id(&fs::metadata(&path)?).ok().hash(&mut marker);
                (size, time).hash(&mut marker);
                Some(size == 0)
            }
            Ok(None) => return Ok(DocumentState::default()),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(DocumentState::default()),
            Err(e) if e.kind() == ErrorKind::PermissionDenied && !template => None,
            Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                return Ok(DocumentState::default());
            }
            Err(e) => return Err(e.into()),
        };
        Ok(DocumentState {
            exists: true,
            empty,
            stamp: format!("{:x}", marker.finish()),
        })
    }
}
