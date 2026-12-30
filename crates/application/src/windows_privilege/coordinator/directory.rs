//! ServerPath.ensureBaseDirectories, restricted to the native Windows data root.
//! The only recovery target is the root. Children just detect a denied lookup.
//! Missing module directories are still created lazily by their original owner.
use std::{
    io::{self, ErrorKind},
    path::Path,
};

pub(super) fn denied(
    root: &Path,
    access: impl Fn(&Path) -> io::Result<()>,
    child: impl Fn(&Path) -> io::Result<()>,
) -> bool {
    let refused = |error: io::Error| error.kind() == ErrorKind::PermissionDenied;
    match access(root) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            root.parent().is_some_and(|p| access(p).is_err_and(refused))
        }
        Err(e) => refused(e),
        // ServerPath order for the corresponding Windows providers. The
        // native data root itself owns BaseDir and the cache uses its own lease.
        Ok(()) => ["app", "nginx", "php", "redis", "mongodb", "version-cache"]
            .iter()
            .any(|name| child(&root.join(name)).is_err_and(refused)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn absent_root_checks_parent_and_does_not_walk_children() {
        let root = Path::new("local/data");
        for (reason, expected) in [
            (ErrorKind::NotFound, false),
            (ErrorKind::PermissionDenied, true),
            (ErrorKind::AlreadyExists, false),
        ] {
            assert_eq!(
                denied(
                    root,
                    |path| Err(if path == root {
                        ErrorKind::NotFound
                    } else {
                        reason
                    }
                    .into()),
                    |_| panic!("missing root"),
                ),
                expected
            );
        }
        assert!(denied(
            root,
            |_| Err(ErrorKind::PermissionDenied.into()),
            |_| panic!("denied root")
        ));
        assert!(!denied(
            root,
            |_| Err(ErrorKind::Other.into()),
            |_| panic!("unrelated root failure")
        ));
    }

    #[test]
    fn one_denied_child_needs_the_same_recheck_after_recovery() {
        let root = Path::new("local/data");
        let visited = RefCell::new(Vec::new());
        let attempt = |recovered: bool| {
            denied(
                root,
                |_| Ok(()),
                |dir| {
                    let key = dir.strip_prefix(root).unwrap().to_path_buf();
                    visited.borrow_mut().push(key.clone());
                    match key.to_str().unwrap() {
                        "app" => Err(ErrorKind::NotFound.into()),
                        "nginx" => Err(ErrorKind::InvalidInput.into()),
                        "php" if !recovered => Err(ErrorKind::PermissionDenied.into()),
                        _ => Ok(()),
                    }
                },
            )
        };
        assert!(attempt(false));
        assert_eq!(visited.borrow().last().unwrap(), Path::new("php"));
        assert!(attempt(false));
        assert!(!attempt(true));
        assert_eq!(visited.borrow().last().unwrap(), Path::new("version-cache"));
    }
}
