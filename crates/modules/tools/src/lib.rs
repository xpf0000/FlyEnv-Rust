//! Pure desktop tool operations and the user's private tool preferences.
mod capturer;
mod converters;
mod encrypt_decrypt_text;
mod file_info;
mod image_compress;
pub use image_compress::{PreviewDestination, RefusedPreview};
mod json_converter;
mod jwt;
mod legacy;
mod mime;
mod port;
mod qr;
mod rsa;
mod ssl;
mod system_env;
mod windows_env;
pub use windows_env::WindowsPathAuthorization;

use flyenv_core::files;
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "tools",
    capabilities: &[],
};

#[derive(Debug, Default, Deserialize, Serialize)]
struct Preferences {
    #[serde(default)]
    like: Vec<String>,
    #[serde(default)]
    custom: Vec<Value>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Serialize)]
struct Favorites {
    revision: String,
    items: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct CustomTool {
    id: String,
    label: String,
    component: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CustomTools {
    revision: String,
    items: Vec<CustomTool>,
    favorite_ids: Vec<String>,
}

impl CustomTools {
    fn from_preferences(revision: String, preferences: Preferences) -> Self {
        Self {
            revision,
            items: preferences
                .custom
                .into_iter()
                .filter_map(|value| serde_json::from_value(value).ok())
                .collect(),
            favorite_ids: preferences.like,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonSplitInput {
    width: Option<u32>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct JsonSplit {
    width: u32,
    has_saved_width: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Favorite {
    id: String,
    revision: String,
    liked: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CustomChange {
    id: String,
    label: String,
    component: String,
    revision: String,
    delete: bool,
}

pub struct Tools {
    windows_environment: windows_env::WindowsEnvironment,
    ports: port::Ports,
    inspector: file_info::Inspector,
    rsa: rsa::Generator,
    capture: std::sync::Arc<capturer::Capture>,
    images: image_compress::Images,
    owner: ManagedDirectory,
    files: Mutex<()>,
}

impl Tools {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            windows_environment: windows_env::WindowsEnvironment::default(),
            ports: port::Ports::default(),
            inspector: file_info::Inspector::default(),
            rsa: rsa::Generator::default(),
            capture: capturer::Capture::new(&owner.path, || Ok(false)),
            images: image_compress::Images::new(&owner.path),
            owner,
            files: Mutex::new(()),
        })
    }

    #[cfg(windows)]
    pub fn with_windows_path(mut self, writer: Option<WindowsPathAuthorization>) -> Self {
        self.windows_environment.commit = writer;
        self
    }

    pub fn with_terminals(
        mut self,
        terminals: std::sync::Arc<flyenv_terminal::TerminalManager>,
    ) -> Self {
        self.ports.terminal = Some(terminals);
        self
    }

    pub fn with_preview_destination(mut self, destination: Option<PreviewDestination>) -> Self {
        self.images.destination = destination;
        self
    }

    pub fn with_image_entitlement(
        mut self,
        entitlement: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) -> Self {
        let shared = std::sync::Arc::new(entitlement);
        let check = shared.clone();
        self.capture = capturer::Capture::new(&self.owner.path, move || check());
        self.images.set_entitlement(move || shared());
        self
    }

    fn file(&self) -> Result<PathBuf> {
        let path = self.owner.path.join("app.tools.json");
        if !path.is_symlink() && !path.try_exists()? {
            let mut file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            file.write_all(br#"{"like":[],"custom":[]}"#)?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path).map_err(|error| error.error)?;
        }
        files::checked_private_file(&path, &self.owner.path)
    }

    fn read(&self, path: &Path) -> Result<(String, Preferences)> {
        let document = files::read_config(path, &self.owner.path)?;
        let data =
            serde_json::from_str(&document.text).map_err(|error| Error::new("tools", error))?;
        Ok((document.revision, data))
    }

    fn favorite(&self, input: Favorite) -> Result<Favorites> {
        if input.id.is_empty()
            || input.id.len() > 80
            || !input
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(Error::new("argument", "Invalid tool ID"));
        }
        let _guard = lock(&self.files)?;
        let path = self.file()?;
        let (mut revision, mut preferences) = self.read(&path)?;
        if input.revision != revision {
            return Err(Error::new(
                "conflict",
                "Favorites changed. Reload before editing.",
            ));
        }
        let had = preferences.like.iter().any(|id| id == &input.id);
        if had != input.liked {
            if input.liked {
                preferences.like.push(input.id);
            } else {
                preferences.like.retain(|id| id != &input.id);
            }
            let text =
                serde_json::to_string(&preferences).map_err(|error| Error::new("tools", error))?;
            revision =
                files::save_private_config(&path, &self.owner.path, &text, &revision)?.revision;
        }
        Ok(Favorites {
            revision,
            items: preferences.like,
        })
    }

    fn json_split(&self, input: JsonSplitInput) -> Result<JsonSplit> {
        if input
            .width
            .is_some_and(|width| !(280..=900).contains(&width))
        {
            return Err(Error::new(
                "argument",
                "JSON editor split width is out of range",
            ));
        }
        let _guard = lock(&self.files)?;
        let path = self.file()?;
        let (revision, mut preferences) = self.read(&path)?;
        if let Some(width) = input.width {
            preferences
                .extra
                .insert("jsonSplitWidth".into(), Value::from(width));
            let text =
                serde_json::to_string(&preferences).map_err(|error| Error::new("tools", error))?;
            files::save_private_config(&path, &self.owner.path, &text, &revision)?;
        }
        let saved_width = preferences
            .extra
            .get("jsonSplitWidth")
            .and_then(Value::as_u64)
            .and_then(|width| u32::try_from(width).ok())
            .filter(|width| (280..=900).contains(width));
        Ok(JsonSplit {
            width: saved_width.unwrap_or(720),
            has_saved_width: saved_width.is_some(),
        })
    }

    fn custom_tools(&self) -> Result<CustomTools> {
        let _guard = lock(&self.files)?;
        let (revision, data) = self.read(&self.file()?)?;
        Ok(CustomTools::from_preferences(revision, data))
    }

    fn set_custom(&self, input: CustomChange) -> Result<CustomTools> {
        if input.id.is_empty()
            || input.id.len() > 80
            || !input
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(Error::new("argument", "Invalid custom tool ID"));
        }
        if !input.delete && (input.label.trim().is_empty() || input.component.trim().is_empty()) {
            return Err(Error::new(
                "argument",
                "Custom tool name and address are required",
            ));
        }
        let _guard = lock(&self.files)?;
        let path = self.file()?;
        let (mut revision, mut preferences) = self.read(&path)?;
        if input.revision != revision {
            return Err(Error::new(
                "conflict",
                "Custom tools changed. Reload before editing.",
            ));
        }
        let index = preferences
            .custom
            .iter()
            .position(|value| value.get("id").and_then(Value::as_str) == Some(input.id.as_str()));
        if input.delete {
            if let Some(index) = index {
                preferences.custom.remove(index);
                preferences.like.retain(|id| id != &input.id);
            }
        } else {
            let mut value = index
                .and_then(|index| preferences.custom.get(index).cloned())
                .filter(Value::is_object)
                .unwrap_or_else(|| Value::Object(serde_json::Map::new()));
            let object = value
                .as_object_mut()
                .ok_or_else(|| Error::new("internal", "Invalid custom tool"))?;
            object.insert("id".into(), Value::String(input.id));
            object.insert("label".into(), Value::String(input.label.trim().into()));
            object.insert(
                "component".into(),
                Value::String(input.component.trim().into()),
            );
            if let Some(index) = index {
                preferences.custom[index] = value;
            } else {
                preferences.custom.insert(0, value);
            }
        }
        let text =
            serde_json::to_string(&preferences).map_err(|error| Error::new("tools", error))?;
        revision = files::save_private_config(&path, &self.owner.path, &text, &revision)?.revision;
        Ok(CustomTools::from_preferences(revision, preferences))
    }
}

impl SoftwareModule for Tools {
    fn shutdown(&self) -> Result<()> {
        self.inspector.stop()?;
        self.rsa.stop()
    }

    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("getPortPids", |args| self.ports.query(args)),
            ModuleOperation::new("portHistory", |args| self.history(args)),
            ModuleOperation::new("stopPortProcesses", |args| self.ports.stop(args)),
            ModuleOperation::new("portSudo", |args| self.ports.sudo(args)),
            ModuleOperation::new("envPathList", |_: Empty| windows_env::list()),
            ModuleOperation::new("envPathUpdate", |args| {
                self.windows_environment.update(args)
            }),
            ModuleOperation::new("envPathCheck", windows_env::check),
            ModuleOperation::new("envPathOpen", windows_env::open),
            ModuleOperation::new("openSysdmCpl", |_: Empty| windows_env::properties()),
            ModuleOperation::new("systemEnvFiles", |_: Empty| system_env::list()),
            ModuleOperation::new("systemEnvRead", |args| {
                system_env::with_profile_edit(|| system_env::read(args))
            }),
            ModuleOperation::new("systemEnvSave", |args| {
                system_env::with_profile_edit(|| system_env::save(args))
            }),
            ModuleOperation::new("systemEnvReveal", system_env::reveal),
            ModuleOperation::new("favorites", |_: Empty| {
                let _guard = lock(&self.files)?;
                let (revision, data) = self.read(&self.file()?)?;
                Ok(Favorites {
                    revision,
                    items: data.like,
                })
            }),
            ModuleOperation::new("setFavorite", |args| self.favorite(args)),
            ModuleOperation::new("convertBase64", converters::convert),
            ModuleOperation::new("parseUrl", converters::url),
            ModuleOperation::new("convertUriComponent", converters::uri_component),
            ModuleOperation::new("fileStat", |args| self.inspector.stat(args)),
            ModuleOperation::new("fileHashes", |args| self.inspector.hash(args)),
            ModuleOperation::new("cancelFileInfo", |args| self.inspector.cancel(args)),
            ModuleOperation::new("hashText", converters::hash_text),
            ModuleOperation::new("jwtSign", jwt::sign),
            ModuleOperation::new("jwtRead", jwt::read),
            ModuleOperation::new("sslMake", ssl::generate),
            ModuleOperation::new("startRsa", |args| self.rsa.start(args)),
            ModuleOperation::new("pollRsa", |args| self.rsa.poll(args)),
            ModuleOperation::new("cancelRsa", |args| self.rsa.cancel(args)),
            ModuleOperation::new("encryptText", encrypt_decrypt_text::encrypt),
            ModuleOperation::new("decryptText", encrypt_decrypt_text::decrypt),
            ModuleOperation::new("generateQr", qr::generate),
            ModuleOperation::new("convertJson", json_converter::convert),
            ModuleOperation::new("jsonSplit", |args| self.json_split(args)),
            ModuleOperation::new("capturer", |args| self.capture.request(args)),
            ModuleOperation::new("imageCompressSettings", |_: Empty| self.images.settings()),
            ModuleOperation::new("imageCompressSaveSettings", |args| {
                self.images.save_settings(args)
            }),
            ModuleOperation::new("imageCompressList", image_compress::list),
            ModuleOperation::new("imageCompressProgress", |_: Empty| self.images.progress()),
            ModuleOperation::new("imageCompressScan", image_compress::scan),
            ModuleOperation::new("imageCompressBatch", |args| self.images.batch(args)),
            ModuleOperation::new("imageCompressPreview", |args| self.images.preview(args)),
            ModuleOperation::new("imageCompressExport", |args| self.images.export(args)),
            ModuleOperation::new("mimeCatalog", |_: Empty| Ok(mime::catalog())),
            ModuleOperation::new("customTools", |_: Empty| self.custom_tools()),
            ModuleOperation::new("setCustom", |args| self.set_custom(args)),
            ModuleOperation::new("previewLegacyTools", |args| self.preview_legacy(args)),
            ModuleOperation::new("applyLegacyTools", |args| self.apply_legacy(args)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withdrawn_tools_have_no_registered_operations() {
        let root = tempfile::tempdir().unwrap();
        let tools = Tools::new(root.path()).unwrap();
        let operations = tools.operations();
        for name in [
            "codeLibrary",
            "setCodeLibrary",
            "previewCodeLibraryLegacy",
            "applyCodeLibraryLegacy",
        ] {
            assert!(!operations.iter().any(|operation| operation.name == name));
        }
    }

    #[test]
    fn favorites_keep_legacy_data_and_reject_a_stale_edit() {
        let root = tempfile::tempdir().unwrap();
        let tools = Tools::new(root.path()).unwrap();
        let file = tools.file().unwrap();
        std::fs::write(&file, br#"{"like":["previous-tool"],"custom":[{"id":"old-custom","label":"Existing"}],"extra":"keep"}"#).unwrap();
        let (before, _) = tools.read(&file).unwrap();
        let after = tools
            .favorite(Favorite {
                id: "url-parse".into(),
                revision: before.clone(),
                liked: true,
            })
            .unwrap();
        assert_eq!(after.items, ["previous-tool", "url-parse"]);
        let error = tools
            .favorite(Favorite {
                id: "previous-tool".into(),
                revision: before,
                liked: false,
            })
            .err()
            .unwrap();
        assert_eq!(error.code, "conflict");
        drop(tools);
        let restored = Tools::new(root.path()).unwrap();
        let (_, preferences) = restored.read(&file).unwrap();
        assert_eq!(preferences.like, after.items);
        assert_eq!(preferences.custom[0]["id"], "old-custom");
        assert_eq!(preferences.extra["extra"], "keep");
    }

    #[test]
    fn json_split_distinguishes_default_width_from_saved_720() {
        let root = tempfile::tempdir().unwrap();
        let tools = Tools::new(root.path()).unwrap();
        assert_eq!(
            tools.json_split(JsonSplitInput { width: None }).unwrap(),
            JsonSplit {
                width: 720,
                has_saved_width: false,
            }
        );
        assert_eq!(
            tools
                .json_split(JsonSplitInput { width: Some(720) })
                .unwrap(),
            JsonSplit {
                width: 720,
                has_saved_width: true,
            }
        );
        drop(tools);

        let restored = Tools::new(root.path()).unwrap();
        assert_eq!(
            restored.json_split(JsonSplitInput { width: None }).unwrap(),
            JsonSplit {
                width: 720,
                has_saved_width: true,
            }
        );
    }

    #[test]
    fn custom_tools_upsert_validate_delete_and_preserve_legacy_fields() {
        let root = tempfile::tempdir().unwrap();
        let tools = Tools::new(root.path()).unwrap();
        let file = tools.file().unwrap();
        std::fs::write(
            &file,
            br#"{"like":["old-custom"],"custom":[{"id":"old-custom","label":"Existing","component":"https://old.example","legacy":true}],"extra":"keep"}"#,
        )
        .unwrap();
        let (revision, _) = tools.read(&file).unwrap();
        let updated = tools
            .set_custom(CustomChange {
                id: "old-custom".into(),
                label: "Updated".into(),
                component: "https://new.example/path".into(),
                revision: revision.clone(),
                delete: false,
            })
            .unwrap();
        assert_eq!(updated.items[0].label, "Updated");
        let (_, preferences) = tools.read(&file).unwrap();
        assert_eq!(preferences.custom[0]["legacy"], true);
        assert_eq!(preferences.extra["extra"], "keep");
        let stale = tools
            .set_custom(CustomChange {
                id: "old-custom".into(),
                label: "Stale".into(),
                component: "https://stale.example".into(),
                revision,
                delete: false,
            })
            .err()
            .unwrap();
        assert_eq!(stale.code, "conflict");
        let (revision, _) = tools.read(&file).unwrap();
        let error = tools
            .set_custom(CustomChange {
                id: "new-custom".into(),
                label: "New".into(),
                component: "  ".into(),
                revision: revision.clone(),
                delete: false,
            })
            .err()
            .unwrap();
        assert_eq!(error.code, "argument");
        let deleted = tools
            .set_custom(CustomChange {
                id: "old-custom".into(),
                label: "Updated".into(),
                component: "https://new.example/path".into(),
                revision,
                delete: true,
            })
            .unwrap();
        assert!(deleted.items.is_empty());
        assert!(deleted.favorite_ids.is_empty());
        let (_, preferences) = tools.read(&file).unwrap();
        assert!(preferences.like.is_empty());
        assert_eq!(preferences.extra["extra"], "keep");
    }
}
