use super::*;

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
