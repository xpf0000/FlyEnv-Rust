use crate::{Error, Result};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, BufReader, Read, Write},
    path::{Component, Path, PathBuf},
};

#[cfg(target_os = "macos")]
mod file_copies;
#[cfg(target_os = "macos")]
pub use file_copies::unpack_targz_with_file_copies;
mod prefixed;
pub use prefixed::{
    ArchiveLimits, unpack_prefixed_toolchain_xz, unpack_prefixed_xz, unpack_toolchain_xz,
};

const UNPACK_LIMIT: u64 = 512 * 1024 * 1024;
const ENTRY_LIMIT: usize = 10_000;
#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    TarXz,
    TarGz,
    Zip,
}

fn relative(path: &Path) -> Result<PathBuf> {
    if path.as_os_str().is_empty()
        || path.to_string_lossy().contains(['\\', ':'])
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(Error::new("archivePath", path.display()));
    }
    Ok(path
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect())
}
struct Extraction<'a> {
    dest: &'a Path,
    seen: BTreeSet<PathBuf>,
    remaining: u64,
    entry_limit: usize,
}
impl Extraction<'_> {
    fn reserve(&mut self, path: &Path, size: u64) -> Result<PathBuf> {
        let name = relative(path)?;
        if self.seen.len() >= self.entry_limit
            || !self.seen.insert(name.clone())
            || size > self.remaining
        {
            return Err(Error::new(
                "archive",
                "Too many entries, duplicate path or archive too large",
            ));
        }
        Ok(name)
    }

    fn entry(
        &mut self,
        path: &Path,
        kind: tar::EntryType,
        size: u64,
        reader: impl Read,
        executable: bool,
        check: &mut impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let name = self.reserve(path, size)?;
        let path = self.dest.join(name);
        if kind.is_dir() {
            fs::create_dir_all(&path)?;
            return Ok(());
        }
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("archivePath", path.display()))?;
        fs::create_dir_all(parent)?;
        let mut options = File::options();
        options.create_new(true).write(true);
        #[cfg(unix)]
        if executable {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o755);
        }
        #[cfg(not(unix))]
        let _ = executable;
        let mut out = options.open(&path)?;
        // Read through EOF to exercise the ZIP reader's CRC check while
        // retaining the declared-length limit and cancellation between chunks.
        let mut input = reader.take(size.saturating_add(1));
        let mut buffer = [0; 64 * 1024];
        let mut actual = 0;
        loop {
            check()?;
            let count = match input.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
            out.write_all(&buffer[..count])?;
            actual += count as u64;
        }
        if actual != size {
            return Err(Error::new("archive", "Unexpected uncompressed file length"));
        }
        self.remaining -= actual;
        Ok(())
    }
}

/// Decode into a new private directory. Partial trees are discarded on failure.
pub fn unpack(
    input: &Path,
    staging: &tempfile::TempDir,
    format: Format,
) -> Result<tempfile::TempDir> {
    unpack_cancellable(input, staging, format, UNPACK_LIMIT, || Ok(()))
}

pub fn unpack_cancellable(
    input: &Path,
    staging: &tempfile::TempDir,
    format: Format,
    max_bytes: u64,
    check: impl FnMut() -> Result<()>,
) -> Result<tempfile::TempDir> {
    let tree = tempfile::tempdir_in(staging.path())?;
    decode(input, tree.path(), format, max_bytes, check)?;
    Ok(tree)
}

/// Some publishers repeat a single directory header. Coalesce that one
/// empty directory record only, without changing ordinary tar extraction.
pub fn unpack_targz_with_repeated_directory(
    input: &Path,
    staging: &tempfile::TempDir,
    max_bytes: u64,
    directory: &Path,
    mut check: impl FnMut() -> Result<()>,
) -> Result<tempfile::TempDir> {
    let directory = relative(directory)?;
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: max_bytes,
        entry_limit: 32_768,
    };
    let mut found = false;
    let mut repeated = false;
    let decoder = flate2::read::GzDecoder::new(File::open(input)?);
    visit_tar(decoder, max_bytes, |entry| {
        check()?;
        if !repeated
            && entry.size() == 0
            && entry.header().entry_type().is_dir()
            && relative(&entry.path()?)? == directory
        {
            if found {
                repeated = true;
                extract.entry_limit -= 1;
                if extract.seen.len() > extract.entry_limit {
                    return Err(Error::new("archive", "Too many entries"));
                }
                return Ok(());
            }
            found = true;
        }
        regular_tar_entry(&mut extract, entry, true, &mut check)
    })?;
    Ok(tree)
}

/// Extract an archive that includes one known symbolic alias to a sibling file.
/// The alias is materialized as a regular file after all archive entries pass
/// validation. The extraction tree never contains a symbolic link.
pub fn unpack_targz_with_file_alias(
    input: &Path,
    staging: &tempfile::TempDir,
    max_bytes: u64,
    alias: &Path,
    sibling: &Path,
    mut check: impl FnMut() -> Result<()>,
) -> Result<tempfile::TempDir> {
    let alias = relative(alias)?;
    let sibling = relative(sibling)?;
    if alias.file_name().is_none() || sibling.components().count() != 1 {
        return Err(Error::new(
            "archivePath",
            "An archive alias must name a sibling file",
        ));
    }
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: max_bytes,
        entry_limit: 32_768,
    };
    let decoder = flate2::read::GzDecoder::new(File::open(input)?);
    let mut found = false;
    visit_tar(decoder, max_bytes, |entry| {
        check()?;
        if !found
            && entry.header().entry_type().is_symlink()
            && entry.size() == 0
            && entry.path()?.as_ref() == alias
            && entry.link_name()?.as_deref() == Some(sibling.as_path())
        {
            found = true;
            return Ok(());
        }
        regular_tar_entry(&mut extract, entry, true, &mut check)
    })?;
    if found {
        check()?;
        let target = tree.path().join(alias.with_file_name(&sibling));
        let source = File::open(target)?;
        let metadata = source.metadata()?;
        if !metadata.is_file() {
            return Err(Error::new(
                "archive",
                "Archive alias target must be a regular file",
            ));
        }
        extract.entry(
            &alias,
            tar::EntryType::Regular,
            metadata.len(),
            source,
            false,
            &mut check,
        )?;
    }
    Ok(tree)
}

/// Extract regular files while reporting symbolic aliases to the module.
/// The callback must not create anything under the tree during extraction.
#[cfg(target_os = "macos")]
pub fn unpack_toolchain_targz(
    input: &Path,
    staging: &tempfile::TempDir,
    entries: usize,
    bytes: u64,
    mut check: impl FnMut() -> Result<()>,
    mut on_link: impl FnMut(&Path, &Path) -> Result<()>,
) -> Result<tempfile::TempDir> {
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: bytes,
        entry_limit: entries,
    };
    let decoder = flate2::read::GzDecoder::new(File::open(input)?);
    visit_tar(decoder, bytes, |entry| {
        check()?;
        if entry.header().entry_type().is_symlink() && entry.size() == 0 {
            let alias = extract.reserve(&entry.path()?, 0)?;
            let link = entry
                .link_name()?
                .ok_or_else(|| Error::new("archive", "Missing link target"))?;
            return on_link(&alias, &relative(&link)?);
        }
        regular_tar_entry(&mut extract, entry, true, &mut check)
    })?;
    Ok(tree)
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn toolchain_targz_reports_aliases_without_writing_through_them() -> Result<()> {
    let scratch = tempfile::tempdir()?;
    let file = scratch.path().join("runtime.tar.gz");
    for (target, duplicate) in [("file", false), ("../outside", false), ("file", true)] {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            File::create(&file)?,
            flate2::Compression::fast(),
        ));
        let mut content = tar::Header::new_gnu();
        content.set_entry_type(tar::EntryType::Regular);
        content.set_mode(0o755);
        content.set_size(3);
        tar.append_data(&mut content, "bin/file", &b"abc"[..])?;
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_size(0);
        link.set_mode(0o777);
        tar.append_link(&mut link, "bin/alias", target)?;
        if duplicate {
            tar.append_data(&mut content, "bin/alias", &b"def"[..])?;
        }
        tar.into_inner()?.finish()?;
        let mut seen = Vec::new();
        let result = unpack_toolchain_targz(
            &file,
            &scratch,
            8,
            16,
            || Ok(()),
            |a, b| {
                seen.push((a.to_owned(), b.to_owned()));
                Ok(())
            },
        );
        if target == "file" && !duplicate {
            let tree = result?;
            assert_eq!(seen, [(PathBuf::from("bin/alias"), PathBuf::from("file"))]);
            assert!(tree.path().join("bin/alias").symlink_metadata().is_err());
            assert_eq!(fs::read(tree.path().join("bin/file"))?, b"abc");
            assert!(
                unpack_toolchain_targz(&file, &scratch, 1, 16, || Ok(()), |_, _| Ok(())).is_err()
            );
            assert!(
                unpack_toolchain_targz(
                    &file,
                    &scratch,
                    8,
                    16,
                    || Ok(()),
                    |_, _| Err(Error::new("archive", "denied"))
                )
                .is_err()
            );
            assert_eq!(
                unpack_toolchain_targz(
                    &file,
                    &scratch,
                    8,
                    16,
                    || Err(Error::new("cancelled", "test")),
                    |_, _| Ok(())
                )
                .unwrap_err()
                .code,
                "cancelled"
            );
        } else {
            assert!(result.is_err())
        }
    }
    Ok(())
}

/// An authenticated SDK may contain framework links. Report their bytes to
/// the caller for policy validation without ever extracting through a link.
#[cfg(target_os = "macos")]
pub fn unpack_toolchain_zip(
    input: &Path,
    staging: &tempfile::TempDir,
    prefix: &str,
    entries: usize,
    bytes: u64,
    mut check: impl FnMut() -> Result<()>,
    mut on_link: impl FnMut(&Path, &Path) -> Result<()>,
) -> Result<tempfile::TempDir> {
    let tree = tempfile::tempdir_in(staging.path())?;
    let mut extract = Extraction {
        dest: tree.path(),
        seen: BTreeSet::new(),
        remaining: bytes,
        entry_limit: entries,
    };
    let mut archive =
        zip::ZipArchive::new(File::open(input)?).map_err(|e| Error::new("archive", e))?;
    if archive.len() > entries {
        return Err(Error::new("archive", "Too many SDK entries"));
    }
    for index in 0..archive.len() {
        check()?;
        let entry = archive
            .by_index(index)
            .map_err(|e| Error::new("archive", e))?;
        let path = relative(Path::new(
            entry
                .name()
                .map_err(|e| Error::new("archivePath", e))?
                .as_ref(),
        ))?;
        if !path.starts_with(prefix) {
            return Err(Error::new("archivePath", path.display()));
        }
        if entry.is_symlink() {
            let size = entry.size();
            extract.reserve(&path, size)?;
            let mut link = String::new();
            if size > 1024 || entry.take(size + 1).read_to_string(&mut link)? as u64 != size {
                return Err(Error::new("archivePath", "Invalid SDK link"));
            }
            extract.remaining -= size;
            on_link(&path, &relative(Path::new(&link))?)?;
            continue;
        }
        let kind = if entry.is_dir() {
            tar::EntryType::Directory
        } else if entry.is_file() {
            tar::EntryType::Regular
        } else {
            return Err(Error::new("archive", "Unexpected SDK entry"));
        };
        let executable = entry.unix_mode().is_some_and(|mode| mode & 0o111 != 0);
        extract.entry(&path, kind, entry.size(), entry, executable, &mut check)?;
    }
    Ok(tree)
}

fn decode(
    input: &Path,
    dest: &Path,
    format: Format,
    max_bytes: u64,
    mut check: impl FnMut() -> Result<()>,
) -> Result<()> {
    let mut extract = Extraction {
        dest,
        seen: BTreeSet::new(),
        remaining: max_bytes,
        entry_limit: if format == Format::TarGz {
            32_768
        } else {
            ENTRY_LIMIT
        },
    };
    let file = File::open(input)?;
    match format {
        Format::Zip => {
            let mut archive = zip::ZipArchive::new(file).map_err(|e| Error::new("archive", e))?;
            for i in 0..archive.len() {
                check()?;
                let e = archive.by_index(i).map_err(|e| Error::new("archive", e))?;
                let path = PathBuf::from(
                    e.name()
                        .map_err(|err| Error::new("archivePath", err))?
                        .as_ref(),
                );
                if e.is_symlink() || (!e.is_dir() && !e.is_file()) {
                    return Err(Error::new("archive", "Unsupported zip entry"));
                }
                let kind = if e.is_dir() {
                    tar::EntryType::Directory
                } else {
                    tar::EntryType::Regular
                };
                extract.entry(&path, kind, e.size(), e, false, &mut check)?;
            }
            Ok(())
        }
        Format::TarXz => decode_tar(&mut extract, xz(file)?, false, check),
        Format::TarGz => decode_tar(
            &mut extract,
            flate2::read::GzDecoder::new(file),
            true,
            check,
        ),
    }
}

const XZ_MEMORY_LIMIT: u64 = 128 * 1024 * 1024;

fn xz(file: File) -> Result<impl Read> {
    xz_bounded(file, XZ_MEMORY_LIMIT)
}

fn xz_bounded(file: File, limit: u64) -> Result<impl Read> {
    let decoder =
        xz2::stream::Stream::new_stream_decoder(limit, 0).map_err(|e| Error::new("archive", e))?;
    Ok(xz2::read::XzDecoder::new_stream(
        BufReader::new(file),
        decoder,
    ))
}

/// After extraction reports an ambiguous I/O error, distinguish a broken
/// stream from an output failure before evicting an existing cache entry.
#[cfg(target_os = "macos")]
pub fn broken_tar_xz(input: &Path, mut check: impl FnMut() -> Result<()>) -> Result<bool> {
    let decoded = xz(File::open(input)?)?;
    let result = visit_tar(decoded, UNPACK_LIMIT, |_| check());
    check()?;
    match result {
        Ok(()) => Ok(false),
        Err(error) if matches!(error.code, "io" | "archive") => Ok(true),
        Err(error) => Err(error),
    }
}

fn decode_tar(
    extract: &mut Extraction<'_>,
    decoded: impl Read,
    executable_bits: bool,
    mut check: impl FnMut() -> Result<()>,
) -> Result<()> {
    visit_tar(decoded, extract.remaining, |entry| {
        check()?;
        regular_tar_entry(extract, entry, executable_bits, &mut check)
    })
}

fn regular_tar_entry(
    extract: &mut Extraction<'_>,
    entry: tar::Entry<'_, impl Read>,
    executable_bits: bool,
    check: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    let ty = entry.header().entry_type();
    if !ty.is_dir() && !ty.is_file() {
        return Err(Error::new(
            "archive",
            "Only regular files and directories are supported",
        ));
    }
    let path = entry.path()?.into_owned();
    let executable = executable_bits && ty.is_file() && entry.header().mode()? & 0o111 != 0;
    extract.entry(&path, ty, entry.size(), entry, executable, check)
}

fn visit_tar<R: Read>(
    decoded: R,
    max_bytes: u64,
    mut visit: impl FnMut(tar::Entry<'_, io::Take<R>>) -> Result<()>,
) -> Result<()> {
    // Cap metadata and padding as well as regular-file payloads.
    let mut archive = tar::Archive::new(decoded.take(max_bytes.saturating_add(32 * 1024 * 1024)));
    for entry in archive.entries()? {
        visit(entry?)?;
    }
    // Consume the trailer so decompressor integrity failures are observed.
    let mut reader = archive.into_inner();
    io::copy(&mut reader, &mut io::sink())?;
    if reader.limit() == 0 {
        return Err(Error::new("archive", "Uncompressed stream exceeds limit"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_declared_zero_length_directory_header_can_repeat() {
        let scratch = tempfile::tempdir().unwrap();
        let archive = scratch.path().join("package.tar.gz");
        for (name, kind, size, count, accepted) in [
            ("lib/sub", tar::EntryType::Directory, 0, 2, true),
            ("lib/sub", tar::EntryType::Directory, 0, 3, false),
            ("lib/sub", tar::EntryType::Directory, 1, 2, false),
            ("lib/sub", tar::EntryType::Regular, 0, 2, false),
            ("lib/sub", tar::EntryType::Symlink, 0, 2, false),
            ("lib/other", tar::EntryType::Directory, 0, 2, false),
        ] {
            let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
                File::create(&archive).unwrap(),
                flate2::Compression::fast(),
            ));
            for _ in 0..count {
                let mut h = tar::Header::new_gnu();
                h.set_entry_type(kind);
                h.set_mode(0o755);
                h.set_size(size);
                tar.append_data(&mut h, name, io::repeat(0).take(size))
                    .unwrap();
            }
            tar.into_inner().unwrap().finish().unwrap();
            assert!(unpack(&archive, &scratch, Format::TarGz).is_err());
            let result = unpack_targz_with_repeated_directory(
                &archive,
                &scratch,
                5000,
                Path::new("lib/sub"),
                || Ok(()),
            );
            assert_eq!(result.is_ok(), accepted, "{name} {kind:?} {size} {count}");
        }
    }

    #[test]
    fn materializes_only_the_declared_file_alias() {
        let scratch = tempfile::tempdir().unwrap();
        let archive = scratch.path().join("package.tar.gz");
        for target in ["base.yaml", "../base.yaml"] {
            let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
                File::create(&archive).unwrap(),
                flate2::Compression::fast(),
            ));
            let mut content = tar::Header::new_gnu();
            content.set_entry_type(tar::EntryType::Regular);
            content.set_size(3);
            content.set_mode(0o644);
            tar.append_data(&mut content, "config/base.yaml", &b"a:1"[..])
                .unwrap();
            let mut link = tar::Header::new_gnu();
            link.set_entry_type(tar::EntryType::Symlink);
            link.set_size(0);
            link.set_mode(0o644);
            tar.append_link(&mut link, "config/default.yaml", target)
                .unwrap();
            tar.into_inner().unwrap().finish().unwrap();
            assert!(unpack(&archive, &scratch, Format::TarGz).is_err());
            let result = unpack_targz_with_file_alias(
                &archive,
                &scratch,
                1024,
                Path::new("config/default.yaml"),
                Path::new("base.yaml"),
                || Ok(()),
            );
            if target == "base.yaml" {
                let path = result.as_ref().unwrap().path().join("config/default.yaml");
                assert!(!path.is_symlink());
                assert_eq!(fs::read(path).unwrap(), b"a:1");
            } else {
                assert!(result.is_err());
            }
        }
    }

    #[test]
    fn reads_regular_deflated_zip() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("sample.zip");
        let mut zip = zip::ZipWriter::new(File::create(&file).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.add_directory("example/config/", opts).unwrap();
        zip.start_file("example/config/app.conf", opts).unwrap();
        zip.write_all(b"events {}").unwrap();
        zip.finish().unwrap();
        let out = unpack(&file, &temp, Format::Zip).unwrap();
        assert_eq!(
            fs::read(out.path().join("example/config/app.conf")).unwrap(),
            b"events {}"
        );
    }

    #[test]
    fn cancels_during_a_single_large_archive_entry() {
        const SIZE: u64 = 4 * 1024 * 1024;
        let temp = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir_in(temp.path()).unwrap();
        let archive = temp.path().join("one-file");
        for format in [Format::Zip, Format::TarGz] {
            let file = File::create(&archive).unwrap();
            let mut payload = io::repeat(b'x').take(SIZE);
            match format {
                Format::Zip => {
                    let mut zip = zip::ZipWriter::new(file);
                    let options = zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated);
                    zip.start_file("payload", options).unwrap();
                    io::copy(&mut payload, &mut zip).unwrap();
                    zip.finish().unwrap();
                }
                Format::TarGz => {
                    let gzip = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
                    let mut tar = tar::Builder::new(gzip);
                    let mut header = tar::Header::new_gnu();
                    header.set_mode(0o644);
                    header.set_size(SIZE);
                    tar.append_data(&mut header, "payload", payload).unwrap();
                    tar.into_inner().unwrap().finish().unwrap();
                }
                Format::TarXz => unreachable!(),
            }
            let result = unpack_cancellable(&archive, &staging, format, SIZE, || {
                let tree = fs::read_dir(staging.path())?.next().transpose()?.unwrap();
                let path = tree.path().join("payload");
                match path.metadata() {
                    Ok(meta) if (1..SIZE).contains(&meta.len()) => {
                        Err(Error::new("cancelled", "Cancelled during payload copy"))
                    }
                    Ok(_) => Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(error.into()),
                }
            });
            assert_eq!(result.unwrap_err().code, "cancelled");
            assert_eq!(fs::read_dir(staging.path()).unwrap().count(), 0);
        }
    }

    #[test]
    fn rejects_paths_links_and_duplicate_files() {
        for name in [
            "/escape",
            "../escape",
            "ok/../../outside",
            "C:/outside",
            "bad\\path",
        ] {
            assert_eq!(relative(Path::new(name)).unwrap_err().code, "archivePath");
        }
        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("pkg.tar.xz");
        let encoder = xz2::write::XzEncoder::new(File::create(&pkg).unwrap(), 1);
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o777);
        header.set_link_name("../outside").unwrap();
        tar.append_data(&mut header, "link", io::empty()).unwrap();
        tar.into_inner().unwrap().finish().unwrap();
        assert_eq!(
            unpack(&pkg, &temp, Format::TarXz).unwrap_err().code,
            "archive"
        );
        let mut extraction = Extraction {
            dest: temp.path(),
            seen: BTreeSet::new(),
            remaining: 100,
            entry_limit: ENTRY_LIMIT,
        };
        extraction
            .entry(
                Path::new("duplicate"),
                tar::EntryType::Regular,
                5,
                &b"hello"[..],
                false,
                &mut || Ok(()),
            )
            .unwrap();
        assert!(
            extraction
                .entry(
                    Path::new("duplicate"),
                    tar::EntryType::Regular,
                    5,
                    &b"again"[..],
                    false,
                    &mut || Ok(()),
                )
                .is_err()
        );
        assert_eq!(fs::read(temp.path().join("duplicate")).unwrap(), b"hello");
    }
}

#[cfg(all(test, unix))]
mod real_go {
    use super::*;
    use std::process::Command;

    #[test]
    #[ignore = "requires an authenticated official platform Go archive"]
    fn extracts_go_and_preserves_compiler_tools() {
        let input = std::env::var_os("FLYENV_TEST_GO_ARCHIVE").unwrap();
        let stage = tempfile::tempdir().unwrap();
        let tree = unpack(Path::new(&input), &stage, Format::TarGz).unwrap();
        let root = tree.path().join("go");
        let output = Command::new(root.join("bin/go"))
            .arg("version")
            .env("GOROOT", &root)
            .env("GOTOOLCHAIN", "local")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).starts_with("go version go1.26.5 "));
        let output = Command::new(root.join("bin/go"))
            .args(["tool", "compile", "-V"])
            .env("GOROOT", root)
            .env("GOTOOLCHAIN", "local")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("compile version go1.26.5"));
    }
}
