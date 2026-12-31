use super::{Error, Extraction, Result};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub(super) fn decode_zip(
    file: File,
    extract: &mut Extraction<'_>,
    allowed: Option<(&Path, &Path)>,
    check: &mut impl FnMut() -> Result<()>,
) -> Result<bool> {
    let mut archive = zip::ZipArchive::new(file).map_err(|e| Error::new("archive", e))?;
    let mut found = false;
    for i in 0..archive.len() {
        check()?;
        let entry = archive.by_index(i).map_err(|e| Error::new("archive", e))?;
        let path = PathBuf::from(
            entry
                .name()
                .map_err(|e| Error::new("archivePath", e))?
                .as_ref(),
        );
        if entry.is_symlink() {
            if !found
                && let Some((alias, target)) = allowed
                && path.as_os_str() == alias.as_os_str()
                && let Some(target) = target.to_str()
                && entry.size() == target.len() as u64
            {
                let mut bytes = Vec::new();
                entry
                    .take(target.len() as u64 + 1)
                    .read_to_end(&mut bytes)?;
                if bytes == target.as_bytes() {
                    found = true;
                    continue;
                }
            }
            return Err(Error::new("archive", "Unsupported zip entry"));
        }
        let kind = if entry.is_dir() {
            tar::EntryType::Directory
        } else if entry.is_file() {
            tar::EntryType::Regular
        } else {
            return Err(Error::new("archive", "Unsupported zip entry"));
        };
        extract.entry(&path, kind, entry.size(), entry, false, check)?;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{Format, unpack, unpack_with_file_alias};
    use std::{fs, io::Write};

    #[test]
    fn zip_alias_requires_the_exact_pair_and_budgets_a_second_copy() -> Result<()> {
        let scratch = tempfile::tempdir()?;
        let archive = scratch.path().join("archive.zip");
        for (name, target, budget, valid) in [
            ("config/current.yaml", "base.yaml", 6, true),
            ("config/current.yaml", "base.yaml", 5, false),
            ("config/current.yaml", "../base.yaml", 6, false),
            ("config/current.yaml", "file.yaml", 6, false),
            ("config/unexpected.yaml", "base.yaml", 6, false),
        ] {
            let mut zip = zip::ZipWriter::new(File::create(&archive)?);
            let options = zip::write::SimpleFileOptions::default();
            zip.add_symlink(name, target, options).unwrap();
            zip.start_file("config/base.yaml", options).unwrap();
            zip.write_all(b"a:1")?;
            zip.finish().unwrap();
            assert!(unpack(&archive, &scratch, Format::Zip).is_err());
            let result = unpack_with_file_alias(
                &archive,
                &scratch,
                Format::Zip,
                budget,
                Path::new("config/current.yaml"),
                Path::new("base.yaml"),
                || Ok(()),
            );
            assert_eq!(result.is_ok(), valid, "{name} {target} {budget}");
            if valid {
                let tree = result?;
                let copy = tree.path().join(name);
                assert!(copy.symlink_metadata()?.is_file());
                fs::write(tree.path().join("config/base.yaml"), b"changed")?;
                assert_eq!(fs::read(&copy)?, b"a:1");
            }
        }
        Ok(())
    }
}
