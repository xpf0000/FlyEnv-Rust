use super::*;
use serde_json::json;
use std::{
    io::Write,
    os::unix::fs::{MetadataExt, symlink},
};
use tempfile::{NamedTempFile, TempDir};

#[cfg(test)]
fn path(dir: &TempDir) -> std::path::PathBuf {
    dir.path().canonicalize().unwrap().join("hosts")
}

#[test]
fn manual_preview_never_creates_a_registration_or_hides_a_readable_document() {
    let root = tempfile::tempdir().unwrap();
    let sites = Sites::open(root.path()).unwrap();
    let registry = root.path().join("hosts/host.json");
    let preview = || preview_from(&sites, Path::new("hosts"), "127.0.0.1 localhost\n".into());
    let empty = preview();
    assert_eq!(empty.entries.as_deref(), Some(""));
    assert!(!registry.exists());
    fs::write(&registry, "broken").unwrap();
    let broken = preview();
    assert!(broken.error.is_some() && broken.merged.is_none());
    assert_eq!(broken.content, empty.content);
    assert_eq!(fs::read(&registry).unwrap(), b"broken");
}

// This publisher only accepts a test-owned temporary directory. System publication
// belongs to the signed Helper, including its platform ACL and ownership policy.
fn publish(dir: &TempDir, expected: &str, entries: &str) -> Result<bool> {
    let path = path(dir);
    let content = read(&path)?;
    if format!("{:x}", Sha256::digest(content.as_bytes())) != expected {
        return Err(Error::new(
            "conflict",
            "Reload the fixture before publishing",
        ));
    }
    let merged = reconcile(&content, entries)?;
    if merged == content {
        return Ok(false);
    }
    let mut pending = NamedTempFile::new_in(dir)?;
    pending.write_all(merged.as_bytes())?;
    pending.as_file().sync_all()?;
    pending.persist(path).map_err(|e| e.error)?;
    Ok(true)
}

#[test]
fn real_private_file_keeps_third_party_bytes_noop_and_stale_edits() {
    let root = tempfile::tempdir().unwrap();
    let file = path(&root);
    let other = "\u{feff}# keep\r\n10.5.0.1     demo.invalid\r\n\r\n";
    let first = format!("{other}{BEGIN}\nold\n{END}\r\n# after\r\n{BEGIN}\nother\n{END}\r\nlast");
    fs::write(&file, &first).unwrap();
    let rev = |s: &str| format!("{:x}", Sha256::digest(s.as_bytes()));
    let entries = "127.0.0.1     demo.invalid\n::1     demo.invalid";
    assert!(publish(&root, &rev(&first), entries).unwrap());
    let merged = format!("{other}{BEGIN}\n{entries}\n{END}\r\n# after\r\nlast");
    assert_eq!(fs::read(&file).unwrap(), merged.as_bytes());
    let inode = file.metadata().unwrap().ino();
    assert!(!publish(&root, &rev(&merged), entries).unwrap());
    assert_eq!(file.metadata().unwrap().ino(), inode);
    assert_eq!(
        publish(&root, &rev(&first), "").unwrap_err().code,
        "conflict"
    );
    assert_eq!(fs::read(&file).unwrap(), merged.as_bytes());
    assert!(publish(&root, &rev(&merged), "").unwrap());
    assert_eq!(
        fs::read(file).unwrap(),
        format!("{other}# after\r\nlast").as_bytes()
    );
}

#[test]
fn missing_nested_or_reverse_markers_leave_private_file_intact() {
    let root = tempfile::tempdir().unwrap();
    for seed in [
        BEGIN.into(),
        END.into(),
        format!("{END}\r\n{BEGIN}"),
        format!("{BEGIN}\n{BEGIN}\n{END}"),
    ] {
        fs::write(path(&root), &seed).unwrap();
        let digest = format!("{:x}", Sha256::digest(seed.as_bytes()));
        assert_eq!(
            publish(&root, &digest, "127.0.0.1     test")
                .unwrap_err()
                .code,
            "hostsMarkers"
        );
        assert_eq!(fs::read(path(&root)).unwrap(), seed.as_bytes());
    }
    let first = reconcile("last", "127.0.0.1     test").unwrap();
    assert_eq!(first, format!("last\n{BEGIN}\n127.0.0.1     test\n{END}\n"));
    assert_eq!(reconcile(&first, "").unwrap(), "last\n");
    assert_eq!(reconcile("last", "").unwrap(), "last");
    let first = format!("\u{feff}{BEGIN}\r\nold\r\n{END}\r\n10.4.0.9 keep.invalid");
    assert_eq!(
        reconcile(&first, "").unwrap(),
        "\u{feff}10.4.0.9 keep.invalid"
    );
}

#[test]
fn fixed_file_reader_rejects_aliases_multiple_links_binary_and_oversize() {
    let root = tempfile::tempdir().unwrap();
    let stored = path(&root);
    let other = stored.with_file_name("other");
    fs::write(&other, b"third party").unwrap();
    symlink(&other, &stored).unwrap();
    assert_eq!(read(&stored).unwrap_err().code, "hostsIdentity");
    fs::remove_file(&stored).unwrap();
    fs::hard_link(&other, &stored).unwrap();
    assert_eq!(read(&stored).unwrap_err().code, "hostsIdentity");
    fs::remove_file(&stored).unwrap();
    for input in [b"abc\0".to_vec(), vec![255]] {
        fs::write(&stored, input).unwrap();
        assert_eq!(read(&stored).unwrap_err().code, "encoding");
    }
    fs::write(&stored, vec![b'a'; LIMIT + 1]).unwrap();
    assert_eq!(read(&stored).unwrap_err().code, "hostsSize");
    assert_eq!(fs::read(&other).unwrap(), b"third party");
}

#[test]
fn complete_site_registration_keeps_sorted_aliases_and_first_occurrence() {
    let rows = [
        json!({"type":"tomcat","name":"z.test","alias":"e.test\na.test\nLOCALHOST\n::1\nA.LocalHost"}),
        json!({"name":"e.test","alias":"127.0.0.1 a.test,*.b.test;d.test"}),
    ];
    let output = entries(&rows).unwrap();
    assert_eq!(output.lines().count(), 10);
    let names: Vec<_> = output
        .lines()
        .step_by(2)
        .map(|s| s.strip_prefix("127.0.0.1     ").unwrap())
        .collect();
    assert_eq!(names, ["a.test", "e.test", "z.test", "*.b.test", "d.test"]);
    assert_eq!(
        entries(&[json!({"name":"bad\nname"})]).unwrap_err().code,
        "hostsName"
    );
}

#[test]
fn inline_marker_examples_never_claim_third_party_records() {
    let entries = "127.0.0.1     new.invalid";
    let owners = format!("{BEGIN}\n{entries}\n{END}\n");
    for original in [
        format!(
            "# For example, {BEGIN} starts the section.\n10.4.0.9 project.invalid\n# Close with {END}.\n"
        ),
        format!(
            "10.4.0.8 one.invalid # mentions {BEGIN}\r\n10.4.0.9 two.invalid # mentions {END}\r\n"
        ),
    ] {
        assert_eq!(
            reconcile(&original, entries).unwrap(),
            format!("{original}{owners}")
        );
        assert_eq!(reconcile(&original, "").unwrap(), original);
    }
}
