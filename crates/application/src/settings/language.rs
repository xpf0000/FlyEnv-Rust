//! Offline resources and the user-editable lang directory. A list operation
//! never initializes files. Only the explicit folder action writes templates.
use flyenv_platform::paths::ServerPaths;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Cursor, ErrorKind},
    path::{Path, PathBuf},
    sync::LazyLock,
};

type Dictionary = BTreeMap<String, String>;
fn catalog() -> Result<&'static Dictionary> {
    static BUILT_IN: LazyLock<serde_json::Result<Dictionary>> =
        LazyLock::new(|| serde_json::from_str(include_str!("locales.json")));
    BUILT_IN.as_ref().map_err(error)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    locale: String,
}

#[derive(Serialize)]
struct Choice {
    locale: String,
    label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Languages {
    built_in: Vec<Choice>,
    custom: Vec<Choice>,
}

#[derive(Serialize)]
pub(crate) struct Pack {
    locale: String,
    #[serde(rename = "requestedLocale", skip_serializing_if = "Option::is_none")]
    requested_locale: Option<String>,
    messages: Dictionary,
    phrases: Dictionary,
}

#[derive(Deserialize)]
struct Metadata {
    lang: String,
    // An existing selection only needs a matching language. A string
    // label is required solely to offer the entry in the selector.
    #[serde(default)]
    label: Value,
}

fn error(detail: impl std::fmt::Display) -> Error {
    Error::new("language", detail)
}

pub(super) fn valid(locale: &str) -> bool {
    locale == "zh-CN"
        || (locale.starts_with(|c: char| c.is_ascii_lowercase())
            && locale
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'))
}

fn source(locale: &str) -> &str {
    if locale == "zh-CN" { "zh" } else { locale }
}

// Explicit language selection follows src/lang/catalog.ts. First-launch
// config uses just the system language's base component (see system_locale).
fn normalize(input: &str) -> Result<String> {
    if input.contains(['/', '\\', '\0']) {
        return Err(error("Invalid language code"));
    }
    let value = if input.is_empty() { "en" } else { input };
    let value = value.trim().to_ascii_lowercase().replace('_', "-");
    let table = catalog()?;
    let base = value.split('-').next().unwrap_or_default();
    let selected = match value.as_str() {
        "zh-hant" | "zh-tw" | "zh-hk" => "zhhant",
        exact if table.contains_key(exact) => exact,
        _ if table.contains_key(base) => base,
        _ => &value,
    };
    Ok(if selected == "zh" { "zh-CN" } else { selected }.to_owned())
}

pub(super) fn system_locale(input: &str) -> String {
    let base = input
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match base.as_str() {
        "zh" => "zh-CN".into(),
        _ if catalog().is_ok_and(|table| table.contains_key(&base)) => base,
        _ => "en".into(),
    }
}

fn directory(root: &Path) -> Result<PathBuf> {
    let paths = ServerPaths::for_profile(root).map_err(error)?;
    let path = paths.map_or(root, |p| p.run.as_path()).join("lang");
    if path.is_symlink() {
        return Err(error("Unsafe language directory"));
    }
    Ok(path)
}

fn metadata(folder: &Path, locale: &str) -> Option<Metadata> {
    let index = folder.join("index.json");
    // The legacy list displays matching directory metadata first. Validate
    // the normalized code separately before any locale-based file lookup.
    if catalog().ok()?.contains_key(locale)
        || folder.is_symlink()
        || index.is_symlink()
        || !index.is_file()
    {
        return None;
    }
    let data: Metadata = serde_json::from_reader(File::open(index).ok()?).ok()?;
    (data.lang == locale).then_some(data)
}

pub(crate) fn list(root: &Path) -> Result<Languages> {
    let built_in = catalog()?
        .iter()
        .map(|(locale, label)| Choice {
            locale: locale.clone(),
            label: label.clone(),
        })
        .collect();
    let mut custom = vec![];
    if let Ok(entries) = fs::read_dir(directory(root)?) {
        for entry in entries.flatten() {
            if let Some(locale) = entry.file_name().to_str()
                && let Some(meta) = metadata(&entry.path(), locale)
                && let Value::String(label) = meta.label
            {
                custom.push(Choice {
                    locale: meta.lang,
                    label,
                });
            }
        }
    }
    custom.sort_by(|a, b| a.locale.cmp(&b.locale));
    Ok(Languages { built_in, custom })
}

fn bundled(code: &str) -> Result<BTreeMap<String, Value>> {
    let mut archive =
        zip::ZipArchive::new(Cursor::new(include_bytes!("locales.pack"))).map_err(error)?;
    let file = archive.by_name(&format!("{code}.json")).map_err(error)?;
    serde_json::from_reader(file).map_err(error)
}

fn flatten(key: &str, value: &Value, out: &mut Dictionary) {
    match value {
        Value::String(text) => {
            out.insert(key.to_owned(), text.clone());
        }
        Value::Object(data) => {
            for (child, value) in data {
                flatten(&format!("{key}.{child}"), value, out);
            }
        }
        _ => {}
    }
}

fn load(root: &Path, code: &str) -> Result<Dictionary> {
    let code = source(code);
    let mut messages = Dictionary::new();
    if catalog()?.contains_key(code) {
        for (key, value) in bundled(code)? {
            flatten(&key, &value, &mut messages);
        }
        return Ok(messages);
    }
    if !valid(code) {
        return Err(error("Invalid language code"));
    }
    let folder = directory(root)?.join(code);
    if metadata(&folder, code).is_none() {
        return Err(error(format!("Unavailable language pack: {code}")));
    }
    for entry in fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        let path = entry.path();
        if !entry.file_type().map_err(error)?.is_file()
            || path.extension().is_none_or(|ext| ext != "json")
            || entry.file_name() == "index.json"
        {
            continue;
        }
        let key = path
            .file_stem()
            .and_then(|f| f.to_str())
            .ok_or_else(|| error("Invalid namespace"))?;
        let value: Value = serde_json::from_reader(File::open(&path).map_err(error)?)
            .map_err(|e| error(format!("{code}/{key}.json: {e}")))?;
        if !value.is_object() {
            return Err(error(format!("Invalid namespace: {code}/{key}.json")));
        }
        flatten(key, &value, &mut messages);
    }
    Ok(messages)
}

pub(crate) fn pack(root: &Path, query: Query) -> Result<Pack> {
    // The native renderer uses some shorter keys. Only reuse an English phrase
    // when all translations agree. An ambiguous label retains its native fallback.
    static ENGLISH: LazyLock<Result<Dictionary>> = LazyLock::new(|| load(Path::new(""), "en"));
    let fallback = ENGLISH.as_ref().map_err(Clone::clone)?;
    let locale = normalize(&query.locale)?;
    let messages = load(root, &locale)?;
    let mut phrases = Dictionary::new();
    for (key, text) in &messages {
        if let Some(english) = fallback.get(key) {
            let entry = phrases
                .entry(english.clone())
                .or_insert_with(|| text.clone());
            if entry != text {
                entry.clear();
            }
        }
    }
    phrases.retain(|_, v| !v.is_empty());
    Ok(Pack {
        requested_locale: (locale != query.locale).then_some(query.locale),
        locale,
        messages,
        phrases,
    })
}

fn add_template(file: PathBuf, data: &Value) -> Result<()> {
    match OpenOptions::new().write(true).create_new(true).open(&file) {
        Ok(out) => serde_json::to_writer_pretty(out, data).map_err(error),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(error(e)),
    }
}

impl crate::AppContext {
    /// Only the active profile language directory is eligible for revealing.
    pub fn language_directory(&self, locale: &str) -> Result<PathBuf> {
        self.admission.request(false, || {
            let _guard = flyenv_shared::lock(&self.preference_operations)?;
            initialize(&self.root, locale)
        })
    }
}

fn initialize(root: &Path, locale: &str) -> Result<PathBuf> {
    let (code, label) = if source(locale) == "zh" {
        ("zh", "中文")
    } else {
        ("en", "English")
    };
    let dir = directory(root)?;
    let folder = dir.join(code);
    if folder.is_symlink() {
        return Err(error("Unsafe template directory"));
    }
    fs::create_dir_all(&folder).map_err(error)?;
    for (key, value) in bundled(code)? {
        add_template(folder.join(format!("{key}.json")), &value)?;
    }
    add_template(
        folder.join("index.json"),
        &serde_json::json!({"lang":code, "label":label}),
    )?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorted_builtins_templates_custom_refresh_and_invalid_namespaces() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let catalog = list(root).unwrap();
        assert_eq!(catalog.built_in.len(), 34);
        assert_eq!(catalog.built_in.first().unwrap().locale, "ar");
        assert_eq!(catalog.built_in.last().unwrap().locale, "zhhant");
        assert_eq!(system_locale("zh-TW"), "zh-CN");
        assert_eq!(system_locale("pt_BR"), "pt");
        assert_eq!(system_locale("xx"), "en");
        for entry in catalog.built_in {
            assert!(
                load(root, &entry.locale).unwrap().contains_key("base.lang"),
                "{}",
                entry.locale
            );
        }
        assert!(!root.join("lang").exists());
        let dir = initialize(root, "zh-CN").unwrap();
        let file = dir.join("zh/base.json");
        assert!(fs::read_to_string(&file).unwrap().contains("语言"));
        fs::write(&file, "{}").unwrap();
        initialize(root, "zh-CN").unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), "{}");
        initialize(root, "fr").unwrap();
        for code in ["zz", "xx", "broken", "mismatch", "Bad"] {
            fs::create_dir(dir.join(code)).unwrap();
            let meta = match code {
                "broken" => "}".to_owned(),
                "mismatch" => r#"{"lang":"xx","label":"bad"}"#.to_owned(),
                _ => serde_json::json!({"lang":code, "label":"Custom"}).to_string(),
            };
            fs::write(dir.join(code).join("index.json"), meta).unwrap();
        }
        let code = dir.join("xx").join("base.json");
        fs::write(&code, r#"{"lang":"Custom name"}"#).unwrap();
        let list = list(root).unwrap();
        assert_eq!(
            list.custom
                .iter()
                .map(|i| i.locale.as_str())
                .collect::<Vec<_>>(),
            ["Bad", "xx", "zz"]
        );
        assert_eq!(load(root, "xx").unwrap()["base.lang"], "Custom name");
        fs::write(&code, r#"{"lang":"Changed"}"#).unwrap();
        assert_eq!(load(root, "xx").unwrap()["base.lang"], "Changed");
        fs::write(&code, r#"[]"#).unwrap();
        for invalid in ["xx", "../zz", "", "Bad", "en/../../zz", "mismatch"] {
            assert!(load(root, invalid).is_err());
        }
    }

    #[test]
    fn saved_custom_language_requires_matching_metadata_but_not_a_menu_label() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("lang/zz");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("base.json"), r#"{"lang":"My language"}"#).unwrap();
        for metadata in [r#"{"lang":"zz"}"#, r#"{"lang":"zz","label":8}"#] {
            fs::write(dir.join("index.json"), metadata).unwrap();
            assert!(list(root.path()).unwrap().custom.is_empty());
            assert_eq!(load(root.path(), "zz").unwrap()["base.lang"], "My language");
        }
        fs::write(dir.join("index.json"), r#"{"lang":"xx"}"#).unwrap();
        assert!(load(root.path(), "zz").is_err());
    }

    #[test]
    fn lists_regional_aliases_but_loads_the_canonical_built_in_language() {
        let root = tempfile::tempdir().unwrap();
        for locale in ["en", "zh", "zh-CN", "pt_BR", "zz"] {
            let folder = root.path().join("lang").join(locale);
            fs::create_dir_all(&folder).unwrap();
            fs::write(
                folder.join("index.json"),
                serde_json::json!({"lang":locale, "label":format!("Custom {locale}")}).to_string(),
            )
            .unwrap();
            fs::write(folder.join("base.json"), r#"{"lang":"Custom name"}"#).unwrap();
        }
        let rows = list(root.path()).unwrap();
        let codes: Vec<_> = rows.custom.iter().map(|row| row.locale.as_str()).collect();
        assert_eq!(codes, ["pt_BR", "zh-CN", "zz"]);
        let language = pack(
            root.path(),
            Query {
                locale: "zh-CN".into(),
            },
        )
        .unwrap();
        assert_eq!(language.locale, "zh-CN");
        assert_eq!(language.messages["base.lang"], "语言");
    }

    #[test]
    fn explicit_language_uses_catalog_aliases_before_the_base_language() {
        let temp = tempfile::tempdir().unwrap();
        let prepare = |locale: &str| {
            pack(
                temp.path(),
                Query {
                    locale: locale.into(),
                },
            )
        };
        for (input, canonical) in [
            ("zh_TW", "zhhant"),
            (" zh-Hant ", "zhhant"),
            ("zh-HK", "zhhant"),
            ("zh", "zh-CN"),
            ("zh-CN", "zh-CN"),
            ("ZH_SG", "zh-CN"),
            ("pt_BR", "pt-br"),
            ("pt-PT", "pt"),
            ("fr-CA", "fr"),
            ("de", "de"),
        ] {
            let pack = prepare(input).unwrap();
            assert_eq!(pack.locale, canonical);
            assert_eq!(
                pack.requested_locale.as_deref(),
                (input != canonical).then_some(input)
            );
            assert!(pack.messages.contains_key("base.lang"));
        }
        assert_eq!(system_locale("zh_TW"), "zh-CN");
        assert_eq!(system_locale("pt-BR"), "pt");
        for invalid in ["../fr", "en-../fr", "xx", "en-\\fr"] {
            assert!(prepare(invalid).is_err(), "{invalid}");
        }
        assert!(!temp.path().join("lang").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_closed_context_cannot_create_a_language_directory() {
        let root = tempfile::tempdir().unwrap();
        let app = crate::AppContext::open(root.path().to_owned()).unwrap();
        app.shutdown().unwrap();
        assert_eq!(app.language_directory("en").unwrap_err().code, "closed");
        assert!(!root.path().join("lang").exists());
    }

    #[test]
    fn does_not_follow_directory_symlinks() {
        let temp = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(other.path(), temp.path().join("lang")).unwrap();
        assert!(initialize(temp.path(), "zh-CN").is_err());
        assert!(fs::read_dir(other.path()).unwrap().next().is_none());
    }
}
