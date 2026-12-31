//! Tool/path.ts::fetchPATH. These real paths are for display only. Never
//! infer permission to replace a link, edit a profile or uninstall a tool.
use flyenv_platform::paths::ServerPaths;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn paths(root: &Path, managed: &[String]) -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    let desktop = if flyenv_platform::paths::is_desktop_profile(root) {
        ServerPaths::current().map(Some)
    } else {
        Ok(None)
    };
    #[cfg(not(target_os = "linux"))]
    let desktop = ServerPaths::for_profile(root);
    let Ok(Some(paths)) = desktop else {
        return Vec::new();
    };
    collect(&paths.run.join("env"), managed)
}

fn collect(dir: &Path, managed: &[String]) -> Vec<PathBuf> {
    let mut paths = BTreeSet::new();
    // The desktop owns this directory. Its immediate entries are normally links.
    if dir.is_symlink() {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let flag = entry.file_name();
        // A more recent Native choice supersedes the old slot of the same name.
        if managed.iter().any(|bound| flag == bound.as_str()) {
            continue;
        }
        let Ok(path) = entry.path().canonicalize() else {
            continue;
        };
        if !path.is_dir() {
            continue;
        }
        #[cfg(target_os = "macos")]
        if flag == flyenv_python::MANIFEST.type_flag {
            for name in flyenv_python::DESKTOP_SHIMS {
                if let Ok(bin) = path.join("bin").join(name).canonicalize()
                    && bin.is_file()
                    && bin.to_str().is_some()
                {
                    paths.insert(bin);
                }
            }
        }
        if path.to_str().is_some() {
            paths.insert(path);
        }
    }
    paths.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn reads_only_directories_and_python_shims_without_claiming_links() -> std::io::Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let dir = root.join("env");
        assert!(collect(&dir, &[]).is_empty());
        assert!(!dir.exists());
        let python = dir.join("python");
        fs::create_dir_all(python.join("bin"))?;
        let bun = root.join("bun 1");
        fs::create_dir(&bun)?;
        symlink("../bun 1", dir.join("bun"))?;
        symlink("bun", dir.join("another"))?;
        symlink("absent", dir.join("dangling"))?;
        symlink("cycle", dir.join("cycle"))?;
        let bin = root.join("interpreter");
        fs::write(&bin, b"")?;
        symlink(&bin, dir.join("file"))?;
        symlink(&bin, python.join("bin/python3"))?;
        symlink("python3", python.join("bin/python"))?;
        let mut expected = vec![bun, python];
        #[cfg(target_os = "macos")]
        expected.push(bin);
        expected.sort();
        assert_eq!(collect(&dir, &[]), expected);
        fs::remove_file(dir.join("another"))?;
        assert_eq!(collect(&dir, &["bun".into()]).len(), expected.len() - 1);
        assert_eq!(collect(&dir, &["python".into()]), vec![root.join("bun 1")]);
        assert_eq!(fs::read_link(dir.join("bun"))?, Path::new("../bun 1"));
        assert_eq!(collect(&dir, &[]), expected);
        symlink(&dir, root.join("redirected"))?;
        assert!(collect(&root.join("redirected"), &[]).is_empty());
        Ok(())
    }
}
