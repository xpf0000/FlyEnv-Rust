use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

#[test]
fn user_files_first_then_read_only_builtin_and_bound_save() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::Antigravity, tmp.path().canonicalize()?)?;
    assert!(disk::prepare(&paths)?);
    let root = paths.config.join("skills");
    let file = root.join("review/SKILL.md");
    fs::create_dir(root.join("review"))?;
    fs::write(&file, "---\nNAME: 'Review'\nDescription: \"PR\"\n---\n")?;
    fs::write(
        root.join("standalone.md"),
        "name: ignored\ndescription: check",
    )?;
    fs::write(root.join("ignored.txt"), "ignored")?;
    let builtin = paths.config.join("builtin/skills");
    fs::create_dir_all(&builtin)?;
    fs::write(builtin.join("pair.md"), "built-in")?;
    let entries = disk::antigravity(&paths)?;
    assert_eq!(
        entries
            .iter()
            .map(|e| (e.name.as_str(), e.description.as_str(), e.builtin))
            .collect::<Vec<_>>(),
        vec![
            ("Review", "PR", false),
            ("standalone", "check", false),
            ("pair", "", true)
        ]
    );
    let row = entries[0].row(0);
    let selected = selected(&paths, &entries, &row.id)?;
    let doc = disk::read(selected)?;
    assert!(doc.editable);
    let mut save = Save {
        id: row.id,
        revision: doc.revision,
        text: "changed".into(),
    };
    let next = disk::save(selected, &save)?;
    assert_eq!(fs::read_to_string(&file)?, "changed");
    assert_eq!(disk::read(selected)?.revision, next);
    assert_eq!(disk::save(selected, &save).unwrap_err().code, "conflict");
    save.revision = next;
    let replacement = root.join("replacement");
    fs::write(&replacement, "changed")?;
    fs::rename(replacement, &file)?;
    assert_eq!(disk::save(selected, &save).unwrap_err().code, "conflict");
    let doc = disk::read(&entries[2])?;
    assert!(!doc.editable);
    save.revision = doc.revision;
    assert!(disk::save(&entries[2], &save).is_err());
    assert_eq!(fs::read_to_string(builtin.join("pair.md"))?, "built-in");
    fs::remove_file(&file)?;
    assert!(disk::read(selected)?.missing);
    Ok(())
}

#[test]
fn copilot_formats_locations_permissions_and_replaced_links() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::CopilotCli, tmp.path().canonicalize()?)?;
    let dir = paths.config.join("skills/reviewer");
    fs::create_dir_all(&dir)?;
    let file = dir.join("SKILL.md");
    fs::write(&file, "review")?;
    let items =
        serde_json::json!([{"name":"empty"},{"name":"reviewer","source":"user","path":file}]);
    let output = format!("header\n{{\"skills\":{items}}}");
    for data in [output, items.to_string()] {
        let entries = copilot(&paths, data.as_bytes())?;
        assert!(disk::read(&entries[0])?.missing);
        assert_eq!(entries[1].name, "reviewer (user)");
        assert_eq!(
            entries[1].path.as_deref().and_then(Path::parent),
            Some(dir.as_path())
        );
        assert_eq!(
            root(Client::CopilotCli, &paths, &entries),
            paths.config.join("skills")
        );
        assert!(selected(&paths, &entries, "../../SKILL.md").is_err());
        assert!(disk::finder(&paths, &dir, false).is_err());
    }
    assert_eq!(
        root(Client::CopilotCli, &paths, &[]),
        paths.home.join(".copilot")
    );
    let entries = copilot(&paths, items.to_string().as_bytes())?;
    let entry = &entries[1];
    fs::set_permissions(&file, fs::Permissions::from_mode(0o400))?;
    assert!(!disk::read(entry)?.editable);
    let private = paths.home.join("private");
    fs::write(&private, "secret")?;
    fs::remove_file(&file)?;
    symlink(&private, &file)?;
    assert!(disk::read(entry).is_err());
    fs::remove_file(&file)?;
    fs::hard_link(&private, &file)?;
    assert!(disk::read(entry).is_err());
    assert_eq!(fs::read_to_string(private)?, "secret");
    for bad in [
        paths.home.join("skills/../SKILL.md"),
        paths.home.join(".ssh/config"),
        tmp.path()
            .parent()
            .unwrap()
            .join("skills/external/SKILL.md"),
    ] {
        let data = serde_json::json!([{"name":"malicious","path":bad}]);
        let entries = copilot(&paths, data.to_string().as_bytes())?;
        assert!(!entries[0].row(0).located);
    }
    Ok(())
}

#[test]
fn prepare_does_not_follow_config_links() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::Antigravity, tmp.path().canonicalize()?)?;
    let other = paths.home.join("other");
    fs::create_dir(&other)?;
    symlink(&other, paths.home.join(".gemini"))?;
    assert!(disk::prepare(&paths).is_err());
    assert_eq!(fs::read_dir(&other)?.count(), 0);
    Ok(())
}
