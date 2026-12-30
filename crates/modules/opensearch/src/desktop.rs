//! plugins/opensearch/render/store.ts. A remembered switch is only a
//! display hint. It is never used by the service or by the YAML writer.
use super::*;
use flyenv_core::files;
use std::io::Write;

const CACHE: &str = "dev-mode.json";

pub fn desktop_path_key(text: &str) -> String {
    let mut result = String::new();
    for c in text.trim().chars() {
        if matches!(c, '\\' | '/') {
            if !result.ends_with('/') {
                result.push('/');
            }
        } else {
            result.push(c);
        }
    }
    result.trim_end_matches('/').to_owned()
}

type States = BTreeMap<String, bool>;

fn read(root: &Path) -> Result<(States, Option<String>)> {
    let path = root.join(CACHE);
    if !path.is_symlink() && !path.try_exists()? {
        return Ok((States::default(), None));
    }
    files::checked_private_file(&path, root)?;
    let doc = files::read_config(&path, root)?;
    let data = serde_json::from_str(&doc.text).map_err(|e| Error::new("preferences", e))?;
    Ok((data, Some(doc.revision)))
}

pub(super) fn cached(root: &Path, dir: &Path) -> Option<bool> {
    read(root)
        .ok()?
        .0
        .get(&desktop_path_key(dir.to_str()?))
        .copied()
}

pub(super) fn record(root: &Path, dir: &Path, enabled: bool) -> Result<()> {
    let Some(path) = dir.to_str() else {
        return Ok(());
    };
    let key = desktop_path_key(path);
    let (mut states, revision) = read(root)?;
    if key.is_empty() || states.insert(key, enabled) == Some(enabled) {
        return Ok(());
    }
    let text = serde_json::to_string(&states).map_err(|e| Error::new("preferences", e))?;
    if let Some(before) = revision {
        files::save_private_config(&root.join(CACHE), root, &text, &before)?;
    } else {
        files::create_private_file(
            root,
            CACHE,
            || Ok(()),
            |f| {
                f.write_all(text.as_bytes())?;
                f.sync_all()?;
                Ok(())
            },
        )?;
    }
    Ok(())
}

#[test]
fn display_state_is_per_install_and_never_applies_yaml() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let first = root.join("first");
    let other = root.join("other");
    assert_eq!(desktop_path_key(" /tmp//old\\test/ "), "/tmp/old/test");
    record(&root, &first, true)?;
    assert_eq!(cached(&root, &first), Some(true));
    assert_eq!(cached(&root, &other), None);
    record(&root, &other, true)?;
    record(&root, &first, false)?;
    assert_eq!(cached(&root, &first), Some(false));
    assert_eq!(cached(&root, &other), Some(true));
    assert!(!first.exists() && !other.exists());
    Ok(())
}
