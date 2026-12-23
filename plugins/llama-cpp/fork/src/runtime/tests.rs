//! Adapted from tests/runtime-install.test.ts and the deleted 043533fa
//! scripts/llamacpp-{runtime-probe,plugin-contract}-test.ts.
use super::*;
use std::os::unix::fs::symlink;

const TAG: &str = "b4000";

#[cfg(test)]
fn fixture(path: &Path, tag: &str, server: &str, script: &str) -> Result<Runtime> {
    let bin = path.join(server);
    fs::create_dir_all(bin.parent().unwrap())?;
    fs::write(&bin, format!("#!/bin/sh\n{script}\n"))?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let mut doc =
        serde_json::json!({"release":tag,"platform":"macos","arch":"arm64","backend":"metal"});
    if server != SERVER {
        doc["executable"] = server.into()
    }
    fs::write(path.join(MANIFEST), doc.to_string())?;
    read_runtime(path, tag)
}

#[test]
fn original_manifest_default_binary_and_nested_executable_are_preserved() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    assert!(scan(&root)?.is_empty());
    let a = fixture(&target(&root, TAG)?, TAG, SERVER, "exit 0")?;
    let b = fixture(
        &target(&root, "v0.5.0")?,
        "v0.5.0",
        "release/bin/llama-server",
        "exit 0",
    )?;
    fs::create_dir(root.join("runtimes/other-macos-arm64-metal"))?;
    let rows = scan(&root)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(verify(&root, &b.bin)?.identity, b.identity);
    assert_eq!(rows[0].backend, "metal");
    assert_eq!(rows[0].bin, a.bin);
    let pins = [Variant {
        release: TAG.into(),
        promoted_as: None,
        asset_name: "asset".into(),
        asset_url: "https://github.com/".into(),
        size: 120,
        sha256: None,
    }];
    let result = merge(&pins, rows);
    assert_eq!(result.len(), 2);
    assert_eq!(
        result[0].release.removal_identity.as_deref(),
        Some(a.identity.as_str())
    );
    assert_eq!(result[1].release.url, b.path.to_string_lossy());
    assert_eq!(result[1].size, 0);
    let json = serde_json::to_value(&result[0]).unwrap();
    assert_eq!(json["version"], TAG);
    assert_eq!(json["size"], 120);
    Ok(())
}

#[test]
fn changed_or_redirected_runtimes_cannot_be_removed_with_a_stale_receipt() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let path = target(&root, TAG)?;
    let row = fixture(&path, TAG, SERVER, "exit 0")?;
    assert!(target(&root, "../x").is_err());
    fs::write(&row.bin, "changed")?;
    assert!(remove(&root, TAG, &row.identity).is_err());
    let other = root.join("other");
    fs::rename(&row.bin, &other)?;
    symlink(&other, &row.bin)?;
    assert!(verify(&root, &row.bin).is_err());
    assert!(remove(&root, TAG, &row.identity).is_err());
    fs::remove_file(&row.bin)?;
    fs::rename(&other, &row.bin)?;
    let manifest = path.join(MANIFEST);
    let mut doc: serde_json::Value = serde_json::from_str(&fs::read_to_string(&manifest)?).unwrap();
    for file in ["../llama-server", "/tmp/llama-server", "not-a-server"] {
        doc["executable"] = file.into();
        fs::write(&manifest, doc.to_string())?;
        assert!(scan(&root).is_err());
    }
    let fresh = fixture(&path, TAG, SERVER, "exit 0")?;
    fs::rename(&path, &other)?;
    symlink(&other, &path)?;
    assert!(remove(&root, TAG, &fresh.identity).is_err());
    assert!(other.join(MANIFEST).is_file());
    Ok(())
}

#[test]
fn activation_never_overwrites_a_destination_or_a_new_generation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let path = target(&root, TAG)?;
    fs::create_dir_all(&path)?;
    let first = fixture(&root.join("stage"), TAG, SERVER, "echo old")?;
    let activate = || publish::activate(&first.path, &path, TAG, &first.identity, None);
    assert!(activate().is_err());
    assert!(first.bin.exists());
    fs::remove_dir(&path)?;
    activate()?;
    let old = scan(&root)?.remove(0);
    let second = fixture(&root.join("next"), TAG, "bin/llama-server", "echo next")?;
    let update =
        |new_id: &str| publish::activate(&second.path, &path, TAG, new_id, Some(&old.identity));
    assert!(update("mismatch").is_err());
    assert!(fs::read_to_string(&old.bin)?.contains("old"));
    update(&second.identity)?;
    let new = scan(&root)?.remove(0);
    assert!(fs::read_to_string(&new.bin)?.contains("next"));
    assert!(remove(&root, TAG, &old.identity).is_err());
    remove(&root, TAG, &new.identity)?;
    assert!(scan(&root)?.is_empty());
    Ok(())
}

#[test]
fn probe_distinguishes_signal_nonzero_and_tail_without_touching_existing_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let active = fixture(&target(&root, TAG)?, TAG, SERVER, "echo previous")?;
    let work = root.join("staging");
    let test = |script: &str| {
        let candidate = fixture(&work, TAG, "nested/llama-server", script)?;
        let server = publish::server(&work)?;
        assert_eq!(work.join(server), candidate.bin);
        publish::probe(&candidate.bin, &work, || Ok(()))
    };
    assert_eq!(test("echo version: b4000")?, "version: b4000");
    for (script, detail) in [
        ("echo backend-failed; exit 2", "backend-failed"),
        ("echo dyld-failed >&2; exit 1", "dyld-failed"),
        ("exit 1", "version probe failed (1)"),
        ("kill -TERM $$", "SIGTERM"),
        (
            r#"head -c 100000 /dev/zero | tr '\000' x; echo final-diagnostic >&2; exit 1"#,
            "final-diagnostic",
        ),
    ] {
        let error = test(script).unwrap_err();
        assert!(
            error.message.contains(detail),
            "missing {detail} in probe error"
        );
        assert!(error.message.len() < 65000);
        assert_eq!(verify(&root, &active.bin)?.identity, active.identity);
    }
    Ok(())
}

#[test]
fn network_failure_keeps_verified_local_runtime_rows_and_the_problem() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let row = fixture(&target(&root, TAG)?, TAG, SERVER, "exit 0")?;
    let local = scan(&root)?;
    let result = merge_catalog(Err(Error::new("network", "offline")), local.clone())?;
    assert_eq!(result.warning.as_deref(), Some("offline"));
    assert_eq!(
        result.rows[0].release.removal_identity.as_deref(),
        Some(row.identity.as_str())
    );
    assert!(merge_catalog(Err(Error::new("closing", "closed")), local).is_err());
    Ok(())
}

#[test]
fn private_llama_wire_samples() -> Result<()> {
    let Some(output) = std::env::var_os("FLYENV_LLAMA_WIRE_SAMPLES") else {
        return Ok(());
    };
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let local = fixture(&target(&root, TAG)?, TAG, SERVER, "exit 0")?;
    let release = Variant {
        release: "b13368".into(),
        promoted_as: Some("v1.2.0".into()),
        asset_name: "llama-b13368-bin-macos-arm64.tar.gz".into(),
        asset_url: "https://github.com/ggml-org/llama.cpp/releases/download/b13368/llama-b13368-bin-macos-arm64.tar.gz".into(),
        size: 17_629_551,
        sha256: None,
    };
    let pins = std::sync::Arc::new(vec![release]);
    let merged = merge_catalog(Ok(pins), vec![local])?;
    let mut data = crate::legacy::tests::wire_samples()?;
    data.insert(
        "runtimeCatalog".into(),
        serde_json::json!({
                "args": {"channel":"stable","refresh":true},
                "result": merged
        }),
    );
    fs::write(output, serde_json::Value::Object(data).to_string())?;
    Ok(())
}
