use flyenv_shared::{Error, Result};
use std::path::Path;

/// Opt-in boundary from Conf/setup.ts. This applies to editor documents
/// only. Service launches, log files and selected TLS assets have their own rules.
pub fn check_editor_path(path: &Path) -> Result<()> {
    if cfg!(not(windows))
        && ["/etc", "/private/etc", "/opt/local"]
            .iter()
            .any(|root| path.starts_with(root))
    {
        return Err(Error::new(
            "missing",
            "No config file found, please reselect the version",
        ));
    }
    Ok(())
}

#[cfg(all(test, not(windows)))]
#[test]
fn editor_paths_require_a_whole_system_directory_component() {
    for root in ["/etc", "/private/etc", "/opt/local"] {
        assert_eq!(
            check_editor_path(Path::new(root)).unwrap_err().code,
            "missing"
        );
        assert_eq!(
            check_editor_path(&Path::new(root).join("config/opensearch.yml"))
                .unwrap_err()
                .code,
            "missing"
        );
        check_editor_path(Path::new(&format!("{root}2/config/opensearch.yml"))).unwrap();
    }
    check_editor_path(Path::new("/opt/homebrew/etc/opensearch/opensearch.yml")).unwrap();
}
