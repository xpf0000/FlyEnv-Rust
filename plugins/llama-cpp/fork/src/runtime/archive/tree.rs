use flyenv_shared::{
    Error, Result,
    archive::{unpack_toolchain_targz, unpack_toolchain_zip},
};
#[cfg(test)]
use std::fs;
use std::{
    collections::BTreeMap,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

const ENTRIES: usize = 16_384;
const UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

fn invalid() -> Error {
    Error::new("archive", "Unsupported llama.cpp library alias")
}

type Aliases = BTreeMap<PathBuf, PathBuf>;

fn library(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.starts_with("lib")
                && name.ends_with(".dylib")
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        })
}

fn alias(aliases: &mut Aliases, from: &Path, to: &Path) -> Result<()> {
    if !library(from)
        || !library(to)
        || to.file_name() != Some(to.as_os_str())
        || aliases
            .insert(from.into(), from.with_file_name(to))
            .is_some()
    {
        return Err(invalid());
    }
    Ok(())
}

// Resolve version aliases to a regular sibling first. No archive member is
// ever written through a link. Cycles and broken links fail before probing.
fn restore(root: &Path, aliases: &Aliases, check: &impl Fn() -> Result<()>) -> Result<()> {
    for (name, link) in aliases {
        check()?;
        let mut target = link;
        let mut depth = 0;
        while let Some(next) = aliases.get(target) {
            depth += 1;
            if depth > 16 {
                return Err(invalid());
            }
            target = next;
        }
        if !root.join(target).symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        let sibling = target.file_name().ok_or_else(invalid)?;
        symlink(sibling, root.join(name))?;
    }
    Ok(())
}

pub(crate) fn extract(
    package: &Path,
    stage: &TempDir,
    check: impl Fn() -> Result<()>,
) -> Result<TempDir> {
    let mut aliases = Aliases::new();
    let record = |path: &Path, to: &Path| alias(&mut aliases, path, to);
    let tree = if package.extension().is_some_and(|ext| ext == "zip") {
        unpack_toolchain_zip(package, stage, "", ENTRIES, UNPACKED, &check, record)?
    } else {
        unpack_toolchain_targz(package, stage, ENTRIES, UNPACKED, &check, record)?
    };
    restore(tree.path(), &aliases, &check)?;
    Ok(tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aliases_are_local_dylibs_and_never_used_for_extraction() -> Result<()> {
        let stage = tempfile::tempdir()?;
        let mut links = Aliases::new();
        let name = Path::new("libggml.dylib");
        let sibling = Path::new("libggml.1.dylib");
        let real = Path::new("libggml.1.2.dylib");
        for target in [
            "../libggml.dylib",
            "/tmp/libggml.dylib",
            "lib/other.dylib",
            "llama-server",
        ] {
            assert!(alias(&mut links, name, Path::new(target)).is_err())
        }
        alias(&mut links, name, sibling)?;
        alias(&mut links, sibling, name)?;
        assert!(restore(stage.path(), &links, &|| Ok(())).is_err());
        links.remove(sibling);
        alias(&mut links, sibling, real)?;
        fs::write(stage.path().join(real), b"dylib")?;
        restore(stage.path(), &links, &|| Ok(()))?;
        assert_eq!(fs::read(stage.path().join(name))?, b"dylib");
        Ok(())
    }
}
