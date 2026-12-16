use super::*;
use flyenv_core::download::{Transfer, TransferState, managed_zip::Publisher as _};
use serde_json::json;
use std::sync::Arc;

#[test]
fn exact_architecture_asset_url_boundaries_and_optional_digest() {
    let value = "0.52.0";
    let mut row = json!({"tag_name":"v0.52.0", "draft":false, "prerelease":false,
        "assets":[{"name":filename(value), "browser_download_url":url(value), "size":LIMIT}]});
    let pin = github::select(&row).unwrap();
    assert!(pin.digest.is_none() && pin.size == Some(LIMIT));
    let hash = "a1".repeat(32);
    row["assets"][0]["digest"] = json!(format!("sha256:{hash}"));
    assert_eq!(github::select(&row).unwrap().digest.unwrap(), hash);
    for (field, bad) in [
        ("draft", json!(true)),
        ("prerelease", json!(true)),
        ("tag_name", json!("0.52.0")),
        ("tag_name", json!("v0.52.0-rc.1")),
        ("tag_name", json!("v../0.52.0")),
    ] {
        let mut item = row.clone();
        item[field] = bad;
        assert!(github::select(&item).is_none());
    }
    for (field, bad) in [
        ("name", json!("frp_0.52.0_linux_arm64.tar.gz")),
        (
            "browser_download_url",
            json!(format!("{}?alternate", url(value))),
        ),
        ("size", json!(0)),
        ("size", json!(-1)),
        ("size", json!(1.5)),
        ("size", json!(LIMIT + 1)),
        ("digest", json!("sha256:not-a-hash")),
    ] {
        let mut item = row.clone();
        item["assets"][0][field] = bad;
        assert!(github::select(&item).is_none());
    }
    assert!(!stable("0.51.99") && stable("0.52.0") && stable("1.0.0"));
    assert!(descending("0.100.1", "0.99.9").is_lt());
    assert!(version("0.1.0") && !version("0.1.2.3") && !version("0.2."));
}

#[test]
fn rate_limit_fallback_takes_ten_distinct_versions_and_only_the_matching_digest() -> Result<()> {
    let mut feed = String::new();
    for v in (50..=62).rev() {
        let link = format!("<link href=\"{SITE}/tag/v0.{v}.0\"/>");
        feed.push_str(&link.repeat(2));
    }
    let tags = github::feed(&feed)?;
    assert_eq!(tags.len(), 10);
    assert_eq!(tags[0], "0.62.0");
    assert_eq!(tags[9], "0.53.0");
    assert!(github::feed("/fatedier/frp/releases/tag/v0.60.0-rc\"").is_err());
    let tag = &tags[0];
    let link = format!(
        "<a href=\"/fatedier/frp/releases/download/v{tag}/{}\">",
        filename(tag)
    );
    let html = format!(
        "<li>sha256:{}</li><li>{link} sha256:{}</li>",
        "b".repeat(64),
        "a".repeat(64)
    );
    assert!(github::expanded(tag, &link).unwrap().digest.is_none());
    assert!(github::expanded(tag, &format!("{link} sha256:invalid")).is_none());
    assert!(github::expanded(&tags[1], &html).is_none());
    let error = || Err(Error::new("network", "one failed request"));
    let partial =
        github::partial([error(), Ok(github::expanded(tag, &html)), Ok(None)].into_iter())?;
    assert_eq!(partial.len(), 1);
    assert_eq!(partial[0].digest, Some("a".repeat(64)));
    assert!(github::partial([error(), Ok(None)].into_iter()).is_err());
    Ok(())
}

fn unpack_only<const CLIENT: bool>(root: &Path, archive: PathBuf) -> Result<()> {
    let transfer = Arc::new(Transfer::default());
    let dest = root.join(Publisher::<CLIENT>::BIN);
    transfer.start("0.61.0", &dest, move |ctx| {
        let stage = ctx.staging()?;
        let tree = Publisher::<CLIENT>::extract(ctx, &archive, &stage, "0.61.0")?;
        Publisher::<CLIENT>::verify(ctx, tree.path(), "0.61.0")?;
        ctx.publish(stage, tree.path())
    })?;
    let end = std::time::Instant::now() + Duration::from_secs(8);
    loop {
        let p = transfer.snapshot()?;
        if p.state == TransferState::Installed {
            break;
        }
        assert!(
            p.state != TransferState::Error && std::time::Instant::now() < end,
            "{p:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let file = dest.join(Publisher::<CLIENT>::BIN);
    assert_eq!(fs::read_to_string(&file)?, Publisher::<CLIENT>::BIN);
    assert_eq!(file.metadata()?.mode() & 0o777, 0o755);
    assert_eq!(fs::read_dir(&dest)?.count(), 1);
    Ok(())
}

#[test]
fn only_requested_binary_published_at_0755() -> Result<()> {
    let _exclusive = flyenv_shared::lock(&crate::PORT_TEST)?;
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let dir = directory("0.61.0");
    let archive = root.join(filename("0.61.0"));
    fs::create_dir(root.join(&dir))?;
    for file in ["frpc", "frps", "frpc.toml", "frps.toml", "LICENSE"] {
        fs::write(root.join(&dir).join(file), file)?;
    }
    let result = std::process::Command::new("/usr/bin/tar")
        .current_dir(&root)
        .env_clear()
        .env("COPYFILE_DISABLE", "1")
        .arg("-czf")
        .arg(&archive)
        .arg(&dir)
        .status()?;
    assert!(result.success());
    unpack_only::<true>(&root, archive.clone())?;
    unpack_only::<false>(&root, archive)
}

#[test]
fn manual_refresh_bypasses_disk_and_only_success_replaces_the_list() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let cache = temp.path().canonicalize()?;
    fs::write(
        cache.join(format!("frp-darwin-{ARCH}.json")),
        r#"["0.69.0"]"#,
    )?;
    let verify = || Ok(());
    let offline = || Err(Error::new("network", "fixture"));
    assert_eq!(load_catalog(&cache, false, verify, offline)?, ["0.69.0"]);
    assert!(load_catalog(&cache, true, verify, offline).is_err());
    assert_eq!(load_catalog(&cache, false, verify, offline)?, ["0.69.0"]);
    let rows = load_catalog(&cache, true, verify, || {
        Ok(Arc::new(vec![github::Pin {
            version: "0.70.0".into(),
            size: None,
            digest: None,
            observed: Default::default(),
        }]))
    })?;
    assert_eq!(rows, ["0.70.0"]);
    assert_eq!(load_catalog(&cache, false, verify, offline)?, rows);
    Ok(())
}
