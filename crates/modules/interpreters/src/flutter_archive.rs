//! Preserve the signed framework layout in the official macOS SDK.
//! No links are created until every archive entry has been decoded.
use flyenv_core::download::InstallContext;
use flyenv_shared::{Error, Result, archive::unpack_toolchain_zip};
use std::{os::unix::fs::symlink, path::Path};
use tempfile::TempDir;

fn check_alias(name: &Path, target: &Path) -> Result<()> {
    let invalid = || Error::new("archivePath", name.display());
    let (variant, file) = name
        .to_str()
        .and_then(|s| s.strip_prefix("flutter/bin/cache/artifacts/engine/"))
        .and_then(|s| {
            s.split_once("/FlutterMacOS.xcframework/macos-arm64_x86_64/FlutterMacOS.framework/")
        })
        .ok_or_else(invalid)?;
    if !matches!(
        variant,
        "darwin-x64" | "darwin-x64-profile" | "darwin-x64-release"
    ) {
        return Err(invalid());
    }
    match file {
        "Versions/Current" if target == Path::new("A") => Ok(()),
        "Headers" | "Modules" | "Resources" | "FlutterMacOS"
            if target == Path::new("Versions/Current").join(file) =>
        {
            Ok(())
        }
        _ => Err(invalid()),
    }
}

pub(super) fn extract(ctx: &InstallContext, archive: &Path, staging: &TempDir) -> Result<TempDir> {
    unpack(archive, staging, || ctx.ensure_active())
}

fn unpack(
    archive: &Path,
    staging: &TempDir,
    mut check: impl FnMut() -> Result<()>,
) -> Result<TempDir> {
    let mut aliases = Vec::new();
    let tree = unpack_toolchain_zip(
        archive,
        staging,
        "flutter",
        65_536,
        8 * 1024 * 1024 * 1024,
        &mut check,
        |name, target| {
            check_alias(name, target)?;
            aliases.push((name.to_owned(), target.to_owned()));
            Ok(())
        },
    )?;
    let root = tree.path().canonicalize()?;
    aliases.sort_by_key(|(name, _)| !name.ends_with("Versions/Current"));
    for (name, target) in aliases {
        check()?;
        let dest = root.join(&name);
        let parent = dest
            .parent()
            .ok_or_else(|| Error::new("archivePath", name.display()))?;
        if parent.canonicalize()? != parent
            || !parent.join(&target).canonicalize()?.starts_with(&root)
        {
            return Err(Error::new("archivePath", name.display()));
        }
        symlink(target, dest)?;
    }
    Ok(tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_framework_aliases() {
        let base = Path::new(
            "flutter/bin/cache/artifacts/engine/darwin-x64/FlutterMacOS.xcframework/macos-arm64_x86_64/FlutterMacOS.framework",
        );
        assert!(check_alias(&base.join("Versions/Current"), Path::new("A")).is_ok());
        assert!(check_alias(&base.join("Headers"), Path::new("Versions/Current/Headers")).is_ok());
        assert!(
            check_alias(
                &base.join("Resources"),
                Path::new("Versions/Current/Headers")
            )
            .is_err()
        );
        assert!(check_alias(&base.join("Versions/Current"), Path::new("../../other")).is_err());
        assert!(check_alias(Path::new("flutter/bin/flutter"), Path::new("A")).is_err());
    }
}
