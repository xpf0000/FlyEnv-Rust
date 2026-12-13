//! Homebrew has finished successfully. Publish one library without changing
//! the inode still mapped by a running PHP process or modifying its ini.
use flyenv_shared::{Error, Result};
use rustix::fs::{
    AtFlags, Dir, FileType, Mode, OFlags, mkdirat, open, openat, renameat, statat, unlinkat,
};
use rustix::io::Errno;
use std::{
    ffi::{CStr, CString},
    fs::{File, Permissions},
    hash::{BuildHasher, RandomState},
    io,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Component, Path, PathBuf},
};

fn invalid() -> Error {
    Error::new(
        "phpExtensionCopy",
        "Cannot verify the Homebrew extension paths",
    )
}

fn active_keg(prefix: &Path, cellar: &Path, formula: &str) -> Result<PathBuf> {
    let rack = formula
        .strip_prefix("shivammathur/extensions/")
        .ok_or_else(invalid)?;
    if !prefix.is_absolute()
        || !cellar.is_absolute()
        || prefix.canonicalize()? != prefix
        || cellar.canonicalize()? != cellar
        || !matches!(rack.split_once('@'), Some((name, series)) if !name.is_empty() && !series.is_empty())
        || rack.contains('/')
    {
        return Err(invalid());
    }
    let keg = prefix.join("opt").join(rack).canonicalize()?;
    if keg.parent() != Some(cellar.join(rack).as_path()) {
        return Err(Error::new(
            "phpExtensionCopy",
            "Homebrew extension keg is outside the confirmed Cellar",
        ));
    }
    Ok(keg)
}

fn directory_flags() -> OFlags {
    OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW
}

// AppNodeFn.readdirRecursive traverses sorted directory entries depth-first.
// Visit them in reverse to find the last .so, never following a nested link.
fn last_library(dir: &File) -> io::Result<Option<(CString, File)>> {
    let mut entries = Dir::read_from(dir)?.collect::<rustix::io::Result<Vec<_>>>()?;
    entries.sort_unstable_by(|a, b| b.file_name().cmp(a.file_name()));
    for entry in entries {
        let name = entry.file_name();
        if matches!(name.to_bytes(), b"." | b"..") {
            continue;
        }
        let stat = statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        let kind = FileType::from_raw_mode(stat.st_mode);
        if kind == FileType::Directory {
            let child = File::from(openat(dir, name, directory_flags(), Mode::empty())?);
            if let Some(found) = last_library(&child)? {
                return Ok(Some(found));
            }
        } else if name.to_bytes().ends_with(b".so") {
            if kind != FileType::RegularFile {
                return Err(io::Error::other("Homebrew extension is not a regular file"));
            }
            let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
            let file = File::from(openat(dir, name, flags, Mode::empty())?);
            let meta = file.metadata()?;
            if !meta.is_file() || meta.ino() != stat.st_ino || meta.dev() != stat.st_dev as u64 {
                return Err(io::Error::other("Homebrew extension changed during lookup"));
            }
            return Ok(Some((name.to_owned(), file)));
        }
    }
    Ok(None)
}

// php-config can point outside the Homebrew prefix. The caller verifies its
// identity. Reject links and traversal even while creating a missing suffix.
fn destination(path: &Path) -> io::Result<File> {
    if !path.is_absolute()
        || path.parent().is_none()
        || path.components().any(|part| part == Component::ParentDir)
    {
        return Err(io::Error::other("Invalid PHP extension directory"));
    }
    let flags = directory_flags();
    let mut dir = open("/", flags, Mode::empty())?;
    for part in path.components().skip(1) {
        let Component::Normal(name) = part else {
            return Err(io::Error::other("Invalid PHP extension directory"));
        };
        dir = match openat(&dir, name, flags, Mode::empty()) {
            Err(Errno::NOENT) => {
                match mkdirat(&dir, name, Mode::from_raw_mode(0o755)) {
                    Ok(()) | Err(Errno::EXIST) => {}
                    Err(e) => return Err(e.into()),
                }
                openat(&dir, name, flags, Mode::empty())?
            }
            result => result?,
        };
    }
    Ok(File::from(dir))
}

fn publish(dir: &File, name: &CStr, mut source: File) -> io::Result<()> {
    let stage = format!(".flyenv-copy-{:016x}", RandomState::new().hash_one(name));
    let flags = OFlags::WRONLY | OFlags::CLOEXEC | OFlags::CREATE | OFlags::EXCL;
    let mut file = File::from(openat(dir, &stage, flags, Mode::from_raw_mode(0o600))?);
    let result = (|| -> io::Result<()> {
        let meta = source.metadata()?;
        if io::copy(&mut source, &mut file)? != meta.len() {
            return Err(io::Error::other("Incomplete extension copy"));
        }
        file.set_permissions(Permissions::from_mode(meta.mode() & 0o777))?;
        file.sync_all()?;
        match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(st) if FileType::from_raw_mode(st.st_mode) == FileType::RegularFile => {}
            Err(Errno::NOENT) => {}
            Err(e) => return Err(e.into()),
            Ok(_) => return Err(io::Error::other("Unsafe extension destination")),
        }
        let staged = statat(dir, &stage, AtFlags::SYMLINK_NOFOLLOW)?;
        let opened = file.metadata()?;
        if staged.st_ino != opened.ino() || staged.st_dev as u64 != opened.dev() {
            return Err(io::Error::other("Staged extension was replaced"));
        }
        renameat(dir, &stage, dir, name)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = unlinkat(dir, &stage, AtFlags::empty());
    }
    result
}

pub(super) fn copy(prefix: &Path, cellar: &Path, formula: &str, directory: &Path) -> Result<()> {
    let keg = active_keg(prefix, cellar, formula)?;
    let dir = File::from(
        open(
            &keg,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW_ANY,
            Mode::empty(),
        )
        .map_err(io::Error::from)?,
    );
    let (name, source) = last_library(&dir)?.ok_or_else(|| {
        Error::new(
            "phpExtensionCopy",
            "Homebrew finished, but no extension library was found",
        )
    })?;
    if active_keg(prefix, cellar, formula)? != keg {
        return Err(invalid());
    }
    let output = destination(directory)?;
    publish(&output, &name, source).map_err(|err| {
        Error::new(
            "phpExtensionCopy",
            format!("Homebrew finished, but copying the extension failed: {err}"),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Read, os::unix::fs::symlink};

    const FORMULA: &str = "shivammathur/extensions/pecl_http@8.4";
    const RACK: &str = "pecl_http@8.4";

    struct Brew {
        _root: tempfile::TempDir,
        prefix: PathBuf,
        cellar: PathBuf,
        keg: PathBuf,
        directory: PathBuf,
    }

    impl Brew {
        fn new() -> Result<Self> {
            let tmp = tempfile::tempdir()?;
            let root = tmp.path().canonicalize()?;
            let prefix = root.join("brew");
            let cellar = prefix.join("Cellar");
            let keg = cellar.join(RACK).join("4.2.6");
            let directory = root.join("PHP files/extensions");
            fs::create_dir_all(keg.join("lib"))?;
            fs::create_dir_all(prefix.join("opt"))?;
            symlink(&keg, prefix.join("opt").join(RACK))?;
            Ok(Self {
                _root: tmp,
                prefix,
                cellar,
                keg,
                directory,
            })
        }

        fn run(&self) -> Result<()> {
            copy(&self.prefix, &self.cellar, FORMULA, &self.directory)
        }
    }

    #[test]
    fn last_library_keeps_basename_and_mapped_inode_across_atomic_replace() -> Result<()> {
        let brew = Brew::new()?;
        let lib = brew.keg.join("lib/http.so");
        fs::write(brew.keg.join("a.so"), "earlier")?;
        fs::write(&lib, "old")?;
        fs::write(brew.keg.join("lib/zzz.so.bak"), "backup")?;
        brew.run()?;
        let dest = brew.directory.join("http.so");
        let mut mapped = File::open(&dest)?;
        fs::write(lib, "updated")?;
        brew.run()?;
        let mut previous = String::new();
        mapped.read_to_string(&mut previous)?;
        assert_eq!(previous, "old");
        assert_ne!(mapped.metadata()?.ino(), dest.metadata()?.ino());
        assert_eq!(fs::read_to_string(dest)?, "updated");
        assert_eq!(fs::read_dir(brew.directory)?.count(), 1);
        Ok(())
    }

    #[test]
    fn wrong_tap_keg_and_linked_library_cannot_replace_an_installed_file() -> Result<()> {
        let brew = Brew::new()?;
        fs::create_dir_all(&brew.directory)?;
        let old = brew.directory.join("http.so");
        fs::write(&old, "old")?;
        assert!(brew.run().is_err());
        let other = brew.cellar.join("another/4.2.6");
        fs::create_dir_all(&other)?;
        fs::write(other.join("http.so"), "foreign")?;
        symlink(&other, brew.keg.join("foreign"))?;
        assert!(brew.run().is_err());
        symlink(other.join("http.so"), brew.keg.join("lib/http.so"))?;
        assert!(brew.run().is_err());
        let opt = brew.prefix.join("opt").join(RACK);
        fs::remove_file(&opt)?;
        symlink(&other, &opt)?;
        assert!(brew.run().is_err());
        assert!(
            copy(
                &brew.prefix,
                &brew.cellar,
                "another/tap/pecl_http@8.4",
                &brew.directory
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(old)?, "old");
        Ok(())
    }

    #[test]
    fn rejects_parent_traversal_and_target_links_without_leaving_staging_files() -> Result<()> {
        let brew = Brew::new()?;
        fs::write(brew.keg.join("lib/http.so"), "new")?;
        assert!(destination(Path::new("/")).is_err());
        assert!(destination(Path::new("relative")).is_err());
        assert!(destination(&brew.keg.join("../invalid")).is_err());
        let link = brew.prefix.join("linked");
        symlink(&brew.prefix, &link)?;
        assert!(copy(&brew.prefix, &brew.cellar, FORMULA, &link.join("outside")).is_err());
        assert!(!brew.prefix.join("outside").exists());
        fs::create_dir_all(&brew.directory)?;
        let other = brew.prefix.join("other");
        fs::write(&other, "preserved")?;
        symlink(&other, brew.directory.join("http.so"))?;
        assert!(brew.run().is_err());
        assert_eq!(fs::read_to_string(other)?, "preserved");
        assert!(brew.directory.join("http.so").is_symlink());
        assert_eq!(fs::read_dir(brew.directory)?.count(), 1);
        Ok(())
    }
}
