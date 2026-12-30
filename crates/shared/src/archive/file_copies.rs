use super::{
    BTreeSet, ENTRY_LIMIT, Error, Extraction, File, Path, PathBuf, Result, regular_tar_entry,
    relative, visit_tar,
};
#[cfg(test)]
use std::fs;

/// A publisher can discard a redundant alias or specify the archive-relative
/// regular file to copy for it. The raw target is only metadata for matching
/// against the publisher's layout. It is never resolved by the filesystem.
pub fn unpack_targz_with_file_copies(
    input: &Path,
    staging: &tempfile::TempDir,
    bytes: u64,
    mut check: impl FnMut() -> Result<()>,
    mut target: impl FnMut(&Path, &Path) -> Result<Option<PathBuf>>,
) -> Result<tempfile::TempDir> {
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: bytes,
        entry_limit: ENTRY_LIMIT,
    };
    let mut copies = Vec::new();
    let decoder = flate2::read::GzDecoder::new(File::open(input)?);
    visit_tar(decoder, bytes, |entry| {
        check()?;
        if entry.header().entry_type().is_symlink() && entry.size() == 0 {
            let alias = extract.reserve(&entry.path()?, 0)?;
            let link = entry
                .link_name()?
                .ok_or_else(|| Error::new("archive", "Missing link target"))?;
            if let Some(source) = target(&alias, &link)? {
                copies.push((alias, relative(&source)?));
            }
            return Ok(());
        }
        regular_tar_entry(&mut extract, entry, true, &mut check)
    })?;
    // No symlinks were created. Resolve only accepted files from this archive.
    // Count the additional bytes and honor the same cancellation and create-new checks.
    for (alias, source) in copies {
        check()?;
        let path = tree.path().join(&source);
        if !extract.seen.contains(&source) || !path.symlink_metadata()?.is_file() {
            return Err(Error::new("archive", "Missing regular file for alias"));
        }
        let file = File::open(path)?;
        extract.seen.remove(&alias);
        extract.entry(
            &alias,
            tar::EntryType::Regular,
            file.metadata()?.len(),
            file,
            false,
            &mut check,
        )?;
    }
    Ok(tree)
}

#[test]
fn declared_copies_are_bounded_cancellable_and_never_follow_link_text() -> Result<()> {
    use std::cell::Cell;
    let scratch = tempfile::tempdir()?;
    let archive = scratch.path().join("bundle.tar.gz");
    let build = |copies: usize| -> Result<()> {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            File::create(&archive)?,
            flate2::Compression::fast(),
        ));
        for _ in 0..copies {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            header.set_mode(0o644);
            tar.append_link(&mut header, "another/LICENSE", "../base/LICENSE")?;
        }
        let mut content = tar::Header::new_gnu();
        content.set_entry_type(tar::EntryType::Regular);
        content.set_size(3);
        content.set_mode(0o644);
        tar.append_data(&mut content, "base/LICENSE", &b"abc"[..])?;
        tar.into_inner()?.finish()?;
        Ok(())
    };
    let unpack = |source: &str, limit, cancel| {
        let copying = Cell::new(false);
        unpack_targz_with_file_copies(
            &archive,
            &scratch,
            limit,
            || {
                if cancel && copying.get() {
                    return Err(Error::new("cancelled", "test"));
                }
                Ok(())
            },
            |alias, link| {
                assert_eq!(alias, Path::new("another/LICENSE"));
                assert_eq!(link, Path::new("../base/LICENSE"));
                copying.set(true);
                Ok(Some(PathBuf::from(source)))
            },
        )
    };
    build(1)?;
    let tree = unpack("base/LICENSE", 6, false)?;
    let file = tree.path().join("another/LICENSE");
    assert!(!file.is_symlink());
    assert_eq!(fs::read(file)?, b"abc");
    drop(tree);
    assert!(unpack("base/LICENSE", 5, false).is_err());
    assert_eq!(
        unpack("base/LICENSE", 6, true).unwrap_err().code,
        "cancelled"
    );
    for invalid in [
        "../base/LICENSE",
        "/base/LICENSE",
        "another/LICENSE",
        "missing",
    ] {
        assert!(unpack(invalid, 6, false).is_err());
    }
    build(2)?;
    assert!(unpack("base/LICENSE", 9, false).is_err());
    assert_eq!(fs::read_dir(scratch.path())?.count(), 1);
    Ok(())
}
