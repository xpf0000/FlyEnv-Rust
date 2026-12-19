use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MimeExtensions {
    mime_type: String,
    extensions: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExtensionType {
    extension: String,
    mime_type: String,
}

#[derive(Serialize, Default)]
pub(super) struct MimeCatalog {
    extensions: Vec<MimeExtensions>,
    types: Vec<ExtensionType>,
}

// Pinned mime-types 3.0.2 exports generated from mime-db 1.54.0.
// Keep both original directions: duplicate suffixes have a preferred MIME type.
pub(super) fn catalog() -> &'static MimeCatalog {
    static CATALOG: LazyLock<MimeCatalog> = LazyLock::new(|| MimeCatalog {
        extensions: serde_json::from_str(include_str!("extensions.json")).unwrap_or_default(),
        types: serde_json::from_str(include_str!("types.json")).unwrap_or_default(),
    });
    &CATALOG
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_catalog_has_complete_ordered_mappings_and_preferred_types() {
        let data = catalog();
        assert_eq!(data.extensions.len(), 1015);
        assert_eq!(data.types.len(), 1239);
        let jpeg = data
            .extensions
            .iter()
            .find(|row| row.mime_type == "image/jpeg")
            .unwrap();
        assert_eq!(jpeg.extensions, ["jpg", "jpeg", "jpe"]);
        for (extension, mime_type) in [
            ("jpg", "image/jpeg"),
            ("xml", "application/xml"),
            ("js", "text/javascript"),
        ] {
            let row = data
                .types
                .iter()
                .find(|row| row.extension == extension)
                .unwrap();
            assert_eq!(row.mime_type, mime_type);
        }
        assert!(std::ptr::eq(catalog(), data));
    }
}
