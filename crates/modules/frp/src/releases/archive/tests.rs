use super::*;
use flyenv_core::download::Transfer;
use std::{
    fs,
    os::unix::fs::symlink,
    sync::{OnceLock, mpsc},
};

#[test]
fn same_archive_shares_a_turn_while_other_versions_proceed() -> Result<()> {
    let base = tempfile::tempdir()?;
    let key = base.path().join(filename("0.61.0"));
    let client = gate(key.clone())?;
    let server = gate(key)?;
    assert!(Arc::ptr_eq(&client, &server));
    let _turn = client.try_lock().unwrap();
    assert!(server.try_lock().is_err());
    assert!(
        gate(base.path().join(filename("0.62.0")))?
            .try_lock()
            .is_ok()
    );
    Ok(())
}

#[test]
fn another_module_can_only_reuse_private_bytes_with_matching_length_and_sha256() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let base = temp.path().canonicalize()?;
    let dest = base.join("target");
    let transfer = Arc::new(Transfer::default());
    let (tx, rx) = mpsc::channel();
    transfer.start("0.60.0", &dest, move |ctx| {
        let stage = ctx.staging()?;
        let target = stage.path().join("archive.tar.gz");
        let cached = base.join("pkg");
        let hash = format!("{:x}", Sha256::digest(b"official"));
        let mut pin = Pin {
            version: "0.60.0".into(),
            size: Some(8),
            digest: Some(hash.clone()),
            observed: OnceLock::new(),
        };
        fs::write(&cached, b"unusable")?;
        assert!(!read_cached(ctx, &cached, &target, &pin, &hash)?);
        assert!(!target.exists());
        fs::write(&cached, b"official")?;
        let linked = base.join("link");
        symlink(&cached, &linked)?;
        assert!(!read_cached(ctx, &linked, &target, &pin, &hash)?);
        pin.size = Some(9);
        assert!(!read_cached(ctx, &cached, &target, &pin, &hash)?);
        pin.size = None;
        assert!(!size_matches(0, &pin) && !size_matches(LIMIT + 1, &pin));
        assert!(read_cached(ctx, &cached, &target, &pin, &hash)?);
        fs::write(cached, b"replaced")?;
        assert_eq!(fs::read(&target)?, b"official");
        let out = tempfile::tempdir_in(stage.path())?;
        fs::rename(target, out.path().join("checked"))?;
        ctx.publish(stage, out.path())?;
        tx.send(()).unwrap();
        Ok(())
    })?;
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    transfer.shutdown(Duration::from_secs(2))?;
    assert_eq!(fs::read(dest.join("checked"))?, b"official");
    Ok(())
}
