use super::*;
use crate::{
    plugins::{
        Catalog,
        disk::protection::{ENVELOPE, UUID},
        state::Source,
    },
    registry::ModuleRegistry,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, os::unix::fs::symlink};

fn source() -> Source {
    Source {
        url: "https://example.invalid/plugins".to_owned(),
    }
}

fn original(profile: &Path, run: &Path) -> Catalog {
    let mut root = Anchor::select(profile, run);
    assert!(matches!(root.desktop, Location::RunPath(_)));
    root.desktop = Location::RunPath(Some(Arc::new(Protector::fixture())));
    Catalog::with_anchor(profile, root)
}

fn state(root: &Path, label: &str) -> Result<()> {
    fs::create_dir_all(root)?;
    fs::write(
        root.join("plugins.json"),
        json!({"version": 2, "plugins": {}, "sources": [label], "preserve": 42}).to_string(),
    )?;
    Ok(())
}

#[test]
fn original_wins_as_a_unit_without_blending_or_replacing_either_catalog() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let profile = tmp.path().join("user");
    let run = tmp.path().join("原 数据");
    state(&profile, "native")?;
    let native = fs::read(profile.join("plugins.json"))?;
    fs::create_dir_all(run.join("plugins"))?;
    let open = || Catalog::with_anchor(&profile, Anchor::select(&profile, &run));
    assert_eq!(open().sources()?, ["native"]);
    assert!(!run.join("plugins.json").exists());
    state(&run, "original")?;
    let owner = open();
    assert_eq!(owner.runtime.root, profile.canonicalize()?);
    assert_eq!(owner.root.path(), run.canonicalize()?);
    assert_eq!(owner.sources()?, ["original"]);
    assert_eq!(owner.change_source(source(), true)?.len(), 2);
    assert_eq!(open().sources()?, ["original", &source().url]);
    assert_eq!(fs::read(profile.join("plugins.json"))?, native);
    let after: serde_json::Value =
        serde_json::from_slice(&fs::read(run.join("plugins.json"))?).unwrap();
    assert_eq!(after["preserve"], 42);
    fs::write(run.join("plugins.json"), "{")?;
    assert!(open().change_source(source(), true).is_err());
    assert_eq!(fs::read(run.join("plugins.json"))?, b"{");
    fs::remove_file(run.join("plugins.json"))?;
    fs::create_dir_all(run.join("plugins/opensearch"))?;
    let broken = open();
    let registry = ModuleRegistry::default();
    assert_eq!(broken.read(&registry).err().unwrap().code, "plugin_state");
    assert!(broken.installed(&registry).is_err());
    assert!(broken.sources().is_err());
    assert!(broken.change_source(source(), true).is_err());
    assert!(!run.join("plugins.json").exists());
    assert_eq!(fs::read(profile.join("plugins.json"))?, native);
    Ok(())
}

#[test]
fn absent_root_is_created_only_on_first_write_and_never_rebound() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let home = tmp.path().canonicalize()?;
    let profile = home.join("user");
    fs::create_dir(&profile)?;
    let run = home.join("library/RunPath");
    let owner = Catalog::with_anchor(&profile, Anchor::select(&profile, &run));
    assert!(owner.sources()?.is_empty());
    assert!(!run.exists());
    owner.change_source(source(), true)?;
    assert!(run.join("plugins.json").exists());
    let moved = home.join("previous");
    fs::rename(&run, &moved)?;
    assert!(owner.change_source(source(), true).is_err());
    assert!(!run.exists());
    state(&profile, "private")?;
    symlink(&profile, &run)?;
    assert!(owner.change_source(source(), true).is_err());
    let other = Catalog::with_anchor(&profile, Anchor::select(&profile, &run));
    assert!(other.sources().is_err());
    assert!(other.change_source(source(), true).is_err());
    assert_eq!(Catalog::new(&profile).sources()?, ["private"]);
    Ok(())
}

fn install(run: &Path) -> Result<()> {
    let package = run.join("plugins/opensearch/0.1.1");
    fs::create_dir_all(package.join("fork"))?;
    fs::create_dir_all(package.join("render"))?;
    for name in ["fork", "render"] {
        fs::write(
            package.join(name).join("index.mjs"),
            "throw Error('no execution')",
        )?;
    }
    let raw = include_str!("../../opensearch.json");
    fs::write(package.join("plugin.json"), raw)?;
    let token = format!(
        "{:x}",
        Sha256::digest(format!("{UUID}:opensearch:0.1.1:{raw}"))
    );
    fs::write(
        run.join("plugins.json"),
        json!({
            "version": 2, "plugins": {"opensearch": {"activeVersion":"0.1.1",
            "source":"official", "installToken":token, "enabled":true}}, "sources": []
        })
        .to_string(),
    )?;
    Ok(())
}

#[test]
fn encrypted_record_is_rechecked_on_read_and_write_without_resigning() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let profile = tmp.path().join("user");
    let run = tmp.path().join("library");
    state(&profile, "independent")?;
    install(&run)?;
    let owner = original(&profile, &run);
    let registry = ModuleRegistry::default();
    let file = run.join(".plugin-install-secret");
    let records = run.join("plugins.json");
    let bytes = fs::read(&records)?;
    let check_unavailable = || -> Result<()> {
        assert!(owner.read(&registry).is_err());
        assert!(owner.installed(&registry).is_err());
        assert!(owner.change_source(source(), true).is_err());
        assert!(
            owner
                .root
                .transaction(|dir| dir.install_secret(true))
                .is_err()
        );
        assert_eq!(fs::read(&records)?, bytes);
        Ok(())
    };
    check_unavailable()?;
    assert!(!file.exists());
    fs::write(&file, "enc:invalid")?;
    check_unavailable()?;
    assert_eq!(fs::read(&file)?, b"enc:invalid");
    let stored = format!("enc:{ENVELOPE}");
    fs::write(&file, &stored)?;
    // An embedded profile does not gain access to the account.
    let report = Catalog::new(&run).read(&registry)?;
    assert_eq!(report.items[0].eligibility, "installIdentityUnavailable");
    let report = owner.read(&registry)?;
    assert_eq!(report.items[0].eligibility, "metadataVerified");
    assert_eq!(owner.installed(&registry)?.len(), 1);
    assert!(
        owner
            .root
            .transaction(|dir| dir.install_secret(true))?
            .as_str()
            == UUID
    );
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains(UUID) && !json.contains(ENVELOPE));
    assert_eq!(fs::read(&records)?, bytes);
    fs::write(&file, "enc:replaced")?;
    check_unavailable()?;
    fs::write(&file, &stored)?;
    let manifest = run.join("plugins/opensearch/0.1.1/plugin.json");
    fs::write(&manifest, format!("{}\n", fs::read_to_string(&manifest)?))?;
    assert_eq!(
        owner.read(&registry)?.items[0].eligibility,
        "installRecordMismatch"
    );
    assert_eq!(fs::read(&file)?, stored.as_bytes());
    assert_eq!(fs::read(&records)?, bytes);
    Ok(())
}

#[test]
fn native_only_desktop_keeps_its_installation_and_protects_incomplete_records() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let profile = tmp.path().join("user");
    let run = tmp.path().join("library");
    install(&profile)?;
    fs::create_dir_all(run.join("plugins"))?;
    let owner = Catalog::with_anchor(&profile, Anchor::select(&profile, &run));
    assert!(matches!(owner.root.desktop, Location::NativeProfile));
    let registry = ModuleRegistry::default();
    let state = profile.join("plugins.json");
    let before = fs::read(&state)?;
    let file = profile.join(".plugin-install-secret");
    let envelope = format!("enc:{ENVELOPE}");
    for provided in [None, Some("enc:invalid"), Some(envelope.as_str())] {
        if let Some(value) = provided {
            fs::write(&file, value)?;
        }
        assert_eq!(owner.read(&registry).err().unwrap().code, "plugin_identity");
        assert!(owner.change_source(source(), true).is_err());
        assert!(owner.change_source(source(), false).is_err());
        assert_eq!(fs::read(&state)?, before);
        assert_eq!(fs::read_to_string(&file).ok().as_deref(), provided);
    }
    fs::write(&file, UUID)?;
    assert_eq!(
        owner.read(&registry)?.items[0].eligibility,
        "metadataVerified"
    );
    assert_eq!(owner.change_source(source(), true)?, [source().url]);
    assert_eq!(fs::read_to_string(&file)?, UUID);
    assert!(!run.join("plugins.json").exists());
    Ok(())
}
