use super::*;
use std::{fs, os::unix::fs::symlink, process::Command};

#[cfg(test)]
fn pack(root: &Path, args: &[&str]) -> Vec<u8> {
    let out = Command::new("/usr/bin/tar")
        .current_dir(root)
        .env_clear()
        .env("LC_ALL", "en_US.UTF-8")
        .env("COPYFILE_DISABLE", "1")
        .args(["--format", "7zip", "-cf", "-"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

#[test]
fn official_7z_layout_retains_manifest_and_never_executes_assets() -> Result<()> {
    let source = tempfile::tempdir()?;
    let path = source.path();
    let raw = b"{\n \"id\": \"sample\"\n}\n";
    fs::create_dir_all(path.join("sample/1.0.0/render"))?;
    fs::write(path.join("sample/1.0.0/plugin.json"), raw)?;
    fs::write(
        path.join("sample/1.0.0/render/index.mjs"),
        "throw new Error()",
    )?;
    fs::write(path.join("sample/1.0.0/render/图.svg"), "icon")?;
    for (base, name, expected) in [
        (path.to_owned(), "sample", "sample/1.0.0"),
        (path.join("sample"), "1.0.0", "1.0.0"),
        (path.join("sample/1.0.0"), "plugin.json", ""),
    ] {
        let bytes = pack(&base, &[name]);
        let staging = tempfile::tempdir()?;
        let root = extract(&bytes, staging.path())?;
        assert_eq!(root, staging.path().join(expected));
        assert_eq!(fs::read(root.join("plugin.json"))?, raw);
        if !expected.is_empty() {
            assert_eq!(fs::read(root.join("render/图.svg"))?, b"icon");
            assert_eq!(
                fs::metadata(root.join("render/index.mjs"))?.mode() & 0o7777,
                0o600
            );
        }
    }
    Ok(())
}

#[test]
fn invalid_7z_members_are_rejected_before_writing_any_file() -> Result<()> {
    let source = tempfile::tempdir()?;
    let path = source.path();
    fs::write(path.join("plugin.json"), "{}")?;
    fs::write(path.join("payload"), "data")?;
    symlink("payload", path.join("alias"))?;
    assert!(
        Command::new("/usr/bin/mkfifo")
            .arg(path.join("pipe"))
            .status()?
            .success()
    );
    let stage = path.join("stage");
    fs::create_dir(&stage)?;
    for args in [
        vec!["plugin.json", "alias"],
        vec!["plugin.json", "pipe"],
        vec!["plugin.json", "plugin.json"],
        vec!["-s", ",^payload$,../outside,", "plugin.json", "payload"],
        vec![
            "-s",
            ",^payload$,plugin.json/child,",
            "plugin.json",
            "payload",
        ],
        vec!["-s", ",^plugin.json$,a/b/c/plugin.json,", "plugin.json"],
        vec![
            "-s",
            ",^plugin.json$,a/plugin.json,",
            "-s",
            ",^payload$,b/data,",
            "plugin.json",
            "payload",
        ],
        vec!["payload"],
    ] {
        assert!(extract(&pack(path, &args), &stage).is_err(), "{args:?}");
        assert_eq!(fs::read_dir(&stage)?.count(), 0, "{args:?}");
        assert!(!path.join("outside").exists());
    }
    let mut damaged = pack(path, &["plugin.json"]);
    damaged.truncate(32); // Drop the 7z next header, not just bsdtar block padding.
    assert!(extract(&damaged, &stage).is_err());
    assert!(extract(b"", &stage).is_err());
    Ok(())
}

#[test]
fn declared_and_actual_limits_are_independent() -> Result<()> {
    let entry = |name: &str, size| Entry {
        path: name.into(),
        size: Some(size),
    };
    let mut plan = Plan::default();
    plan.add(entry("plugin.json", MAX_UNPACKED))?;
    assert!(plan.add(entry("next", 1)).is_err());
    let mut plan = Plan::default();
    for index in 0..MAX_ITEMS {
        plan.add(entry(&index.to_string(), 0))?;
    }
    assert!(plan.add(entry("next", 0)).is_err());
    let source = tempfile::tempdir()?;
    fs::write(source.path().join("plugin.json"), "1234567890")?;
    let bytes = pack(source.path(), &["plugin.json"]);
    for (declared, mut budget) in [(10, 5), (4, 10), (11, 11)] {
        let mut file = tempfile::tempfile()?;
        let mut reader = Reader::new(&bytes)?;
        assert!(reader.next()?.is_some());
        assert!(reader.copy(&mut file, declared, &mut budget).is_err());
        assert!(file.metadata()?.len() <= declared.min(10));
    }
    Ok(())
}

#[test]
fn verify_rejects_replaced_or_linked_files_and_nonempty_staging() -> Result<()> {
    let root = tempfile::tempdir()?;
    let dir = staging(root.path())?;
    let manifest = root.path().join("plugin.json");
    let other = tempfile::tempdir()?;
    let external = other.path().join("external");
    fs::write(&external, "{}")?;
    let mut plan = Plan::default();
    plan.add(Entry {
        path: "plugin.json".into(),
        size: Some(2),
    })?;
    fs::hard_link(&external, &manifest)?;
    assert!(plan.verify(&dir).is_err());
    fs::remove_file(&manifest)?;
    symlink(&external, &manifest)?;
    assert!(plan.verify(&dir).is_err());
    fs::write(other.path().join("plugin.json"), "overwrite")?;
    let bytes = pack(other.path(), &["plugin.json"]);
    assert!(extract(&bytes, root.path()).is_err());
    assert_eq!(fs::read(external)?, b"{}");
    let alias = other.path().join("alias");
    symlink(root.path(), &alias)?;
    assert!(extract(&bytes, &alias).is_err());
    Ok(())
}

#[test]
fn paths_cannot_escape_on_either_separator() {
    for name in [
        "",
        "../x",
        "a/../b",
        "a//b",
        ".",
        "/absolute",
        r"\outside",
        r"a\..\escape",
        r"C:\escape",
        "C:escape",
        "a\0b",
    ] {
        assert!(relative(name, false).is_err(), "{name:?}");
    }
}
