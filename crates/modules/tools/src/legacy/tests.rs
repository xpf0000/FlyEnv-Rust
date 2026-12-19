use super::*;
use serde_json::json;
use std::fs;

const SAVED: &str = "aaaabbbbccccddddeeeeffff00001111";
const OLD: &str = "11112222333344445555666677778888";

fn link(id: &str, label: &str, url: &str) -> Value {
    json!({"id":id,"label":label,"component":url,"isCustom":true,"type":"Custom","index":0})
}

fn approval(path: &Path, preview: Preview) -> Approval {
    Approval {
        path: path.to_owned(),
        revision: preview.revision,
        source_revision: preview.source_revision,
        built_in_ids: vec![],
    }
}

#[test]
fn import_preserves_order_unknown_ids_and_repeatability() -> Result<()> {
    let workspace = tempfile::tempdir()?;
    let root = workspace.path().join("current");
    let source = workspace.path().join("app.tools.json");
    let tools = Tools::new(&root)?;
    let path = tools.file()?;
    let saved = link(SAVED, "Native link", "https://user.example/current");
    let old = link(OLD, "旧链接", "https://user.example/old");
    let current = json!({"like":["Timestamp"],"custom":[saved],"extra":10}).to_string();
    fs::write(&path, &current)?;
    let backup = json!({"like":[SAVED,"url-parse",OLD,OLD,"JsonParse","UrlParse","CodeLibrary","CodePlay","SiteSucker"],
        "custom":[old,link(SAVED,"Previous link","https://user.example/conflict")]})
    .to_string();
    fs::write(&source, &backup)?;
    let preview = || {
        tools.preview_legacy(Source {
            path: source.clone(),
            built_in_ids: vec![],
        })
    };

    let plan = preview()?;
    assert_eq!(
        plan.links
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        [OLD]
    );
    assert_eq!((plan.favorites, plan.conflicts), (4, 1));
    assert_eq!(fs::read_to_string(&path)?, current);
    let result = tools.apply_legacy(approval(&source, plan))?;
    assert_eq!(
        result.favorite_ids,
        ["Timestamp", "url-parse", OLD, "JsonParse", "UrlParse"]
    );
    let (_, stored) = tools.read(&path)?;
    assert_eq!(stored.custom, [saved, old]);
    assert_eq!(stored.extra["extra"], 10);

    let repeat = preview()?;
    assert!(repeat.links.is_empty());
    assert_eq!(repeat.favorites, 0);
    let saved_bytes = fs::read(&path)?;
    assert_eq!(
        tools.apply_legacy(approval(&source, repeat))?.revision,
        result.revision
    );
    assert_eq!(fs::read(&path)?, saved_bytes);
    assert_eq!(fs::read_to_string(&source)?, backup);
    drop(tools);
    assert_eq!(
        Tools::new(&root)?.custom_tools()?.favorite_ids,
        result.favorite_ids
    );
    Ok(())
}

#[test]
fn import_requires_current_preview_and_rejects_invalid_sources() -> Result<()> {
    let workspace = tempfile::tempdir()?;
    let tools = Tools::new(&workspace.path().join("current"))?;
    let path = tools.file()?;
    let source = workspace.path().join("app.tools.json");
    let preview = || {
        tools.preview_legacy(Source {
            path: source.clone(),
            built_in_ids: vec!["Timestamp".into()],
        })
    };
    fs::write(&source, br#"{"like":["url-parse"]}"#)?;
    let plan = preview()?;
    fs::write(&source, br#"{"like":["url-encode"]}"#)?;
    assert_eq!(
        tools
            .apply_legacy(approval(&source, plan))
            .err()
            .unwrap()
            .code,
        "importConflict"
    );
    let plan = preview()?;
    tools.favorite(super::super::Favorite {
        id: "Timestamp".into(),
        revision: plan.revision.clone(),
        liked: true,
    })?;
    let current = fs::read(&path)?;
    assert_eq!(
        tools
            .apply_legacy(approval(&source, plan))
            .err()
            .unwrap()
            .code,
        "importConflict"
    );
    fs::write(&source, json!({"lang":"en"}).to_string())?;
    assert_eq!(preview().err().unwrap().code, "legacyTools");
    fs::write(
        &source,
        json!({"custom":[link("Timestamp", "Built-in ID", "https://example.test/")]}).to_string(),
    )?;
    assert_eq!(preview()?.conflicts, 1);
    fs::write(&source, json!({"custom":[link(OLD, "First", "https://example.test/"),link(OLD, "Duplicate", "https://example.test/")]}).to_string())?;
    assert_eq!(preview().err().unwrap().code, "legacyTools");
    assert_eq!(
        tools
            .preview_legacy(Source {
                path: path.clone(),
                built_in_ids: vec![]
            })
            .err()
            .unwrap()
            .code,
        "argument"
    );
    assert_eq!(fs::read(&path)?, current);
    Ok(())
}

#[cfg(unix)]
#[test]
fn import_rejects_symlink_and_hardlink_sources() -> Result<()> {
    let workspace = tempfile::tempdir()?;
    let tools = Tools::new(&workspace.path().join("current"))?;
    let source = workspace.path().join("app.tools.json");
    fs::write(&source, br#"{"like":[]}"#)?;
    let symlink = workspace.path().join("symlink.json");
    std::os::unix::fs::symlink(&source, &symlink)?;
    assert!(
        tools
            .preview_legacy(Source {
                path: symlink,
                built_in_ids: vec![]
            })
            .is_err()
    );
    let hardlink = workspace.path().join("hardlink.json");
    fs::hard_link(&source, &hardlink)?;
    assert!(
        tools
            .preview_legacy(Source {
                path: hardlink,
                built_in_ids: vec![]
            })
            .is_err()
    );
    Ok(())
}
