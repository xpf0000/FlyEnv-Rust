use crate::{Error, Result};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, BufReader, Read},
    path::{Component, Path, PathBuf},
};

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
        let actual = io::copy(&mut reader.take(size.saturating_add(1)), &mut out)?;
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
                extract.entry(&path, kind, e.size(), e, false)?;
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

fn decode_tar(
    extract: &mut Extraction<'_>,
    decoded: impl Read,
    executable_bits: bool,
    mut check: impl FnMut() -> Result<()>,
) -> Result<()> {
    visit_tar(decoded, extract.remaining, |entry| {
        check()?;
        let ty = entry.header().entry_type();
        if !ty.is_dir() && !ty.is_file() {
            return Err(Error::new(
                "archive",
                "Only regular files and directories are supported",
            ));
        }
        let path = entry.path()?.into_owned();
        let executable = executable_bits && ty.is_file() && entry.header().mode()? & 0o111 != 0;
        extract.entry(&path, ty, entry.size(), entry, executable)
    })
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
    use std::io::Write;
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
