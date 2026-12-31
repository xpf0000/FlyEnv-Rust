//! A failed first launch may relinquish only the untouched marker it published.
pub const MARKER: &str = ".flyenv-release";
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::ReleaseClaim;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::ReleaseClaim;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn failed_claim_only_removes_its_own_pristine_marker() {
        for scenario in [
            "pristine",
            "data",
            "replacement",
            "edited",
            "linked",
            "directory-replaced",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().canonicalize().unwrap();
            let dir = root.join("index");
            fs::create_dir(&dir).unwrap();
            let marker = dir.join(MARKER);
            let claim = ReleaseClaim::create(&dir, "29.1").unwrap();
            match scenario {
                "data" => fs::write(dir.join("partial"), "partial index").unwrap(),
                "replacement" => {
                    fs::remove_file(&marker).unwrap();
                    fs::write(&marker, "29.1\n").unwrap();
                }
                "edited" => fs::write(&marker, "30.2\n").unwrap(),
                "linked" => fs::hard_link(&marker, root.join("additional")).unwrap(),
                "directory-replaced" => {
                    fs::rename(&dir, root.join("original")).unwrap();
                    fs::create_dir(&dir).unwrap();
                    fs::write(&marker, "29.1\n").unwrap();
                }
                _ => {}
            }
            claim.relinquish().unwrap();
            assert_eq!(marker.exists(), scenario != "pristine", "{scenario}");
            if scenario == "directory-replaced" {
                assert!(root.join("original").join(MARKER).is_file());
            }
        }
    }
}
