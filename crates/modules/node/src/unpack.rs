use flyenv_shared::{Error, Result, archive::unpack_prefixed_xz};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
};
use tempfile::TempDir;

const LAUNCHERS: &[(&str, &str)] = &[
    ("bin/npm", "../lib/node_modules/npm/bin/npm-cli.js"),
    ("bin/npx", "../lib/node_modules/npm/bin/npx-cli.js"),
    (
        "bin/corepack",
        "../lib/node_modules/corepack/dist/corepack.js",
    ),
];

pub(super) fn unpack(input: &Path, staging: &TempDir, prefix: &str) -> Result<TempDir> {
    if !prefix.starts_with("node-v")
        || !(prefix.ends_with("-darwin-arm64") || prefix.ends_with("-darwin-x64"))
    {
        return Err(Error::new("archivePath", prefix));
    }
    let mut links = Vec::new();
    let tree = unpack_prefixed_xz(input, staging, prefix, |name, target| {
        links.push(launcher(name, target)?);
        Ok(())
    })?;
    install_launchers(tree.path(), &links)?;
    Ok(tree)
}

fn launcher(name: &Path, target: &Path) -> Result<(&'static str, &'static str)> {
    LAUNCHERS
        .iter()
        .copied()
        .find(|&(bin, script)| name.as_os_str() == bin && target.as_os_str() == script)
        .ok_or_else(|| Error::new("archivePath", name.display()))
}

fn check_executable(path: &Path) -> Result<()> {
    let file = fs::symlink_metadata(path)?;
    if !file.is_file() || file.len() == 0 || file.permissions().mode() & 0o100 == 0 {
        return Err(Error::new("archive", path.display()));
    }
    Ok(())
}

fn install_launchers(root: &Path, links: &[(&str, &str)]) -> Result<()> {
    // Extraction never creates links. Validate all files in this private tree
    // before adding any launcher, so no archive entry can traverse a link.
    check_executable(&root.join("bin/node"))?;
    for &(_, target) in links {
        check_executable(&root.join("bin").join(target))?;
    }
    for &(name, target) in links {
        symlink(target, root.join(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn executable(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"tool").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn restores_relative_launchers_that_survive_atomic_publication() {
        let stage = tempfile::tempdir().unwrap();
        for links in [LAUNCHERS, &LAUNCHERS[..2]] {
            let tree = tempfile::tempdir_in(stage.path()).unwrap();
            executable(&tree.path().join("bin/node"));
            for &(bin, target) in links {
                assert_eq!(
                    launcher(Path::new(bin), Path::new(target)).unwrap(),
                    (bin, target)
                );
                executable(&tree.path().join("bin").join(target));
            }
            install_launchers(tree.path(), links).unwrap();
            let published = stage.path().join(format!("release-{}", links.len()));
            fs::rename(tree.path(), &published).unwrap();
            for &(name, target) in links {
                let link = published.join(name);
                assert_eq!(fs::read_link(&link).unwrap(), Path::new(target));
                assert_eq!(fs::read(link).unwrap(), b"tool");
            }
            assert_eq!(published.join("bin/corepack").exists(), links.len() == 3);
        }
    }

    #[test]
    fn rejects_unlisted_retargeted_dangling_and_non_executable_launchers() {
        for (bin, target) in [
            ("bin/node", LAUNCHERS[0].1),
            ("bin/npm", LAUNCHERS[1].1),
            ("bin/npm", "/usr/bin/npm"),
            ("bin/npm", "../../outside"),
            ("bin/npm", "../lib/./node_modules/npm/bin/npm-cli.js"),
        ] {
            assert!(launcher(Path::new(bin), Path::new(target)).is_err());
        }
        let tree = tempfile::tempdir().unwrap();
        let bin = tree.path().join("bin");
        assert!(install_launchers(tree.path(), &[]).is_err());
        executable(&bin.join("node"));
        executable(&bin.join(LAUNCHERS[0].1));
        assert!(install_launchers(tree.path(), LAUNCHERS).is_err());
        assert!(bin.join("npm").symlink_metadata().is_err());
        let script = bin.join(LAUNCHERS[1].1);
        fs::write(&script, b"not executable").unwrap();
        assert!(install_launchers(tree.path(), &LAUNCHERS[..2]).is_err());
        fs::remove_file(&script).unwrap();
        symlink(bin.join("node"), &script).unwrap();
        assert!(install_launchers(tree.path(), &LAUNCHERS[..2]).is_err());
    }
}
