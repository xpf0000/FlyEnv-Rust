use super::{
    ENTRY_LIMIT, Extraction, UNPACK_LIMIT, XZ_MEMORY_LIMIT, relative, visit_tar, xz_bounded,
};
use crate::{Error, Result};
use std::{collections::BTreeSet, fs::File, path::Path};
use tempfile::TempDir;

#[derive(Clone, Copy)]
pub struct ArchiveLimits {
    pub entries: usize,
    pub bytes: u64,
    pub xz_memory: u64,
}

const STANDARD: ArchiveLimits = ArchiveLimits {
    entries: ENTRY_LIMIT,
    bytes: UNPACK_LIMIT,
    xz_memory: XZ_MEMORY_LIMIT,
};

/// Strip one expected package directory, preserving executable bits. Symlinks
/// are only reported as untrusted metadata. Callers must validate both paths
/// and wait until extraction succeeds before creating any approved links.
pub fn unpack_prefixed_xz(
    input: &Path,
    staging: &TempDir,
    prefix: &str,
    on_link: impl FnMut(&Path, &Path) -> Result<()>,
) -> Result<TempDir> {
    extract_prefixed(input, staging, prefix, STANDARD, || Ok(()), on_link)
}

/// Header and standard-library trees in the Zig toolchain exceed 20,000 entries.
/// Keep the same byte limits and disallow links altogether.
pub fn unpack_toolchain_xz(
    input: &Path,
    staging: &TempDir,
    prefix: &str,
    check: impl FnMut() -> Result<()>,
) -> Result<TempDir> {
    unpack_prefixed_toolchain_xz(
        input,
        staging,
        prefix,
        ArchiveLimits {
            entries: 32_768,
            ..STANDARD
        },
        check,
    )
}

/// Some official toolchains include a large standard library and documentation.
pub fn unpack_prefixed_toolchain_xz(
    input: &Path,
    staging: &TempDir,
    prefix: &str,
    limits: ArchiveLimits,
    check: impl FnMut() -> Result<()>,
) -> Result<TempDir> {
    extract_prefixed(input, staging, prefix, limits, check, |_, _| {
        Err(Error::new("archive", "Unexpected toolchain link"))
    })
}

fn extract_prefixed(
    input: &Path,
    staging: &TempDir,
    prefix: &str,
    limits: ArchiveLimits,
    mut check: impl FnMut() -> Result<()>,
    mut on_link: impl FnMut(&Path, &Path) -> Result<()>,
) -> Result<TempDir> {
    if Path::new(prefix).file_name() != Some(prefix.as_ref()) {
        return Err(Error::new("archivePath", prefix));
    }
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: limits.bytes,
        entry_limit: limits.entries,
    };
    visit_tar(
        xz_bounded(File::open(input)?, limits.xz_memory)?,
        limits.bytes,
        |entry| {
            check()?;
            let name = relative(&entry.path()?)?;
            let path = name
                .strip_prefix(prefix)
                .map_err(|_| Error::new("archivePath", name.display()))?;
            let kind = entry.header().entry_type();
            if !kind.is_file() && entry.size() != 0 {
                return Err(Error::new("archive", "Unexpected entry payload"));
            }
            if path.as_os_str().is_empty() {
                if !kind.is_dir() {
                    return Err(Error::new("archivePath", name.display()));
                }
                extract.reserve(Path::new("."), 0)?;
                return Ok(());
            }
            if kind.is_symlink() {
                let link = extract.reserve(path, 0)?;
                let target = entry
                    .link_name()?
                    .ok_or_else(|| Error::new("archive", "Missing symlink target"))?;
                return on_link(&link, &target);
            }
            if !kind.is_file() && !kind.is_dir() {
                return Err(Error::new("archive", "Unsupported tar entry"));
            }
            let executable = kind.is_file() && entry.header().mode()? & 0o111 != 0;
            extract.entry(path, kind, entry.size(), entry, executable, &mut check)
        },
    )?;
    Ok(tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{Format, unpack};
    use std::fs;
    use tar::EntryType::{self, Directory, Link, Regular, Symlink};

    fn fixture(path: &Path, entries: &[(&str, EntryType)]) {
        let encoder = xz2::write::XzEncoder::new(File::create(path).unwrap(), 1);
        let mut tar = tar::Builder::new(encoder);
        for &(name, kind) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(kind);
            header.set_mode(0o4755);
            if kind.is_symlink() || kind.is_hard_link() {
                header.set_link_name("../lib/tool").unwrap();
            }
            let bytes: &[u8] = if kind.is_file() { b"test" } else { b"" };
            header.set_size(bytes.len() as u64);
            // Include hostile paths that the normal tar builder rejects.
            header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
            header.set_cksum();
            tar.append(&header, bytes).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }

    #[test]
    fn strips_only_the_expected_directory_and_never_creates_links() {
        let stage = tempfile::tempdir().unwrap();
        let archive = stage.path().join("test.xz");
        fixture(
            &archive,
            &[
                ("pkg/", Directory),
                ("pkg/bin/tool", Symlink),
                ("pkg/lib/tool", Regular),
            ],
        );
        assert!(unpack(&archive, &stage, Format::TarXz).is_err());
        let mut reported = 0;
        let tree = unpack_prefixed_xz(&archive, &stage, "pkg", |name, target| {
            assert_eq!(name, Path::new("bin/tool"));
            assert_eq!(target, Path::new("../lib/tool"));
            reported += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(reported, 1);
        assert!(tree.path().join("bin/tool").symlink_metadata().is_err());
        let tool = tree.path().join("lib/tool");
        assert_eq!(fs::read(&tool).unwrap(), b"test");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = tool.metadata().unwrap().permissions().mode();
            assert_eq!(mode & 0o7100, 0o100);
        }
    }

    #[test]
    fn rejects_path_conflicts_hard_links_and_truncated_streams_without_leaking_files() {
        let stage = tempfile::tempdir().unwrap();
        let archive = stage.path().join("test.xz");
        let rejected = || {
            assert!(unpack_prefixed_xz(&archive, &stage, "pkg", |_, _| Ok(())).is_err());
            assert_eq!(fs::read_dir(stage.path()).unwrap().count(), 1);
        };
        for invalid in [
            ("pkg2/file", Regular),
            ("pkg/../escape", Regular),
            ("pkg/tool", Link),
            ("pkg/alias", Regular),
            ("pkg/alias", Symlink),
            ("pkg/lib/./tool", Regular),
            ("pkg", Regular),
        ] {
            fixture(
                &archive,
                &[("pkg/lib/tool", Regular), ("pkg/alias", Symlink), invalid],
            );
            rejected();
        }
        fixture(&archive, &[("pkg/lib/tool", Regular)]);
        let mut bytes = fs::read(&archive).unwrap();
        bytes.truncate(bytes.len() - 4);
        fs::write(&archive, bytes).unwrap();
        rejected();
    }
}
