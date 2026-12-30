//! Reveal a rule from the current DNS panel. No renderer-provided file paths.
use super::{Controller, Sites, Status};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Resolver {
    revision: String,
    domain: String,
}

// Same suffix rules as validSiteSuffix in the macOS Helper. A wildcard
// registration has already been reduced to its resolver suffix by this point.
pub(super) fn valid_suffix(name: &str) -> bool {
    crate::store::valid_name(name)
        && !name.starts_with("*.")
        && !name.ends_with('.')
        && name != "localhost"
        && !name.ends_with(".localhost")
        && name.parse::<std::net::IpAddr>().is_err()
}

impl Controller {
    pub(crate) fn resolver_file(&self, sites: &Sites, target: Resolver) -> Result<PathBuf> {
        // Inspection is read-only and still provides required suffixes when
        // the Helper is offline. Never enroll, sync or create a directory.
        let status = self.status(sites)?;
        locate(Path::new("/private/etc/resolver"), &status, &target)
    }
}

fn locate(directory: &Path, status: &Status, target: &Resolver) -> Result<PathBuf> {
    let name = &target.domain;
    if status.revision != target.revision
        || !valid_suffix(name)
        || !(status.domains.contains(name)
            || status.installed.contains(name)
            || status.conflicts.contains(name))
    {
        return Err(Error::new("siteResolverChanged", "Refresh the DNS rules"));
    }
    let file = directory.join(name);
    let missing = || Error::new("siteResolverMissing", file.display());
    let unavailable = || Error::new("siteResolverUnavailable", "Cannot reveal this DNS rule");
    let path_error = |err: std::io::Error| {
        if err.kind() == std::io::ErrorKind::NotFound {
            missing()
        } else {
            unavailable()
        }
    };
    if directory.canonicalize().map_err(path_error)? != directory {
        return Err(unavailable());
    }
    // Foreign rules can have mixed-case filenames on case-sensitive volumes.
    // An exact match wins. Never guess between multiple foreign matches.
    let mut path = file.clone();
    if path
        .symlink_metadata()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        let mut found = None;
        for entry in directory.read_dir()? {
            let entry = entry?;
            if entry
                .file_name()
                .to_str()
                .is_some_and(|actual| actual.eq_ignore_ascii_case(name))
                && found.replace(entry.path()).is_some()
            {
                return Err(unavailable());
            }
        }
        path = found.ok_or_else(missing)?;
    }
    if !path.symlink_metadata().map_err(path_error)?.is_file() {
        return Err(unavailable());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn reveal_only_current_rules_without_creating_or_following_files() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().canonicalize().unwrap();
        let sites = Sites::open(&root).unwrap();
        let dir = root.join("resolver");
        let mut status = sites.dns.status(&sites).unwrap();
        status.domains = ["test", "pending.example"].map(String::from).into();
        status.installed = ["test", "old.invalid"].map(String::from).into();
        status.conflicts.insert("taken.example".into());
        let find = |name: &str| {
            locate(
                &dir,
                &status,
                &Resolver {
                    domain: name.into(),
                    revision: status.revision.clone(),
                },
            )
        };
        assert_eq!(find("test").unwrap_err().code, "siteResolverMissing");
        assert!(!dir.exists());
        fs::create_dir(&dir).unwrap();
        for name in ["test", "old.invalid", "Taken.Example", "unrelated.invalid"] {
            fs::write(dir.join(name), "original").unwrap();
        }
        assert_eq!(find("test").unwrap(), dir.join("test"));
        assert_eq!(find("old.invalid").unwrap(), dir.join("old.invalid"));
        assert!(find("taken.example").unwrap().is_file());
        assert_eq!(
            find("pending.example").unwrap_err().code,
            "siteResolverMissing"
        );
        assert!(!dir.join("pending.example").exists());
        assert_eq!(
            find("unrelated.invalid").unwrap_err().code,
            "siteResolverChanged"
        );
        let stale = Resolver {
            domain: "test".into(),
            revision: "old".into(),
        };
        assert_eq!(
            locate(&dir, &status, &stale).unwrap_err().code,
            "siteResolverChanged"
        );
        for name in [
            "",
            ".",
            "..",
            "../hosts",
            "/etc/hosts",
            ".secret",
            "file/other",
            "*.test",
            "test.",
            "localhost",
            "127.0.0.1",
        ] {
            assert!(!valid_suffix(name), "{name}");
        }
        symlink(dir.join("test"), dir.join("pending.example")).unwrap();
        assert_eq!(
            find("pending.example").unwrap_err().code,
            "siteResolverUnavailable"
        );
        assert_eq!(fs::read_to_string(dir.join("test")).unwrap(), "original");
        fs::remove_file(dir.join("pending.example")).unwrap();
        fs::create_dir(dir.join("pending.example")).unwrap();
        assert_eq!(
            find("pending.example").unwrap_err().code,
            "siteResolverUnavailable"
        );
        let real = root.join("real");
        fs::rename(&dir, &real).unwrap();
        symlink(real, &dir).unwrap();
        assert_eq!(find("test").unwrap_err().code, "siteResolverUnavailable");
    }
}
