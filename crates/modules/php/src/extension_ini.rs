//! Post-install action for one verified MacPorts extension. The caller holds the PHP file lock.
use super::extension_packages::ExtensionPackage;
use flyenv_core::files::{checked_private_file, read_config, save_private_config};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use std::path::Path;

const BEGIN: &str = ";[FlyEnv-xdebug-ini-begin]";
const END: &str = ";[FlyEnv-xdebug-ini-end]";

pub(super) fn enable(owner: &ManagedDirectory, path: &Path, row: &ExtensionPackage) -> Result<()> {
    let path = checked_private_file(path, &owner.path)?;
    let file = read_config(&path, &owner.path)?;
    let output = if row.soname == "xdebug.so" {
        let dir = owner.create_subdirectory(Path::new("xdebug"))?;
        let value = dir
            .to_str()
            .filter(|s| {
                !s.contains(['"', '\\']) && !s.contains("${") && !s.contains(char::is_control)
            })
            .ok_or_else(|| Error::new("path", "Unsafe Xdebug output directory for php.ini"))?;
        Some(value.to_owned())
    } else {
        None
    };
    let next = patch(&file.text, row, output.as_deref());
    if file.text != next {
        save_private_config(&path, &owner.path, &next, &file.revision)?;
    }
    Ok(())
}

fn matches_library(raw: &str, soname: &str) -> bool {
    let raw = raw.trim();
    let value = match raw.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let Some((value, tail)) = raw[1..].split_once(quote) else {
                return false;
            };
            if !tail.trim().is_empty() && !tail.trim_start().starts_with(';') {
                return false;
            }
            value
        }
        _ => raw.split(';').next().unwrap_or_default().trim(),
    };
    let name = value.rsplit('/').next().unwrap_or_default();
    name.eq_ignore_ascii_case(soname)
        || soname
            .strip_suffix(".so")
            .is_some_and(|stem| name.eq_ignore_ascii_case(stem))
}

fn patch(text: &str, row: &ExtensionPackage, output: Option<&str>) -> String {
    let key = if row.zend {
        "zend_extension"
    } else {
        "extension"
    };
    let mut enabled = false;
    let mut legacy = None;
    let mut configured = false;
    let mut offset = 0;
    let mut insert = text.len();
    let mut local = false;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let trim = line.trim();
        if let Some((section, _)) = trim.strip_prefix('[').and_then(|s| s.split_once(']')) {
            // PATH and HOST settings are local. Keep the loader and template global.
            local = section.split_once('=').is_some_and(|(kind, _)| {
                kind.trim().eq_ignore_ascii_case("PATH") || kind.trim().eq_ignore_ascii_case("HOST")
            });
            insert = if local { insert.min(start) } else { text.len() };
            configured |= section.trim().eq_ignore_ascii_case("xdebug");
            continue;
        }
        if local {
            continue;
        }
        configured |= matches!(trim, BEGIN | END);
        let Some((name, raw)) = trim.split_once('=') else {
            continue;
        };
        let name = name.trim();
        configured |= name
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("xdebug."));
        if name.eq_ignore_ascii_case(key) && matches_library(raw, &row.soname) {
            enabled = true;
        } else if row.zend
            && name.eq_ignore_ascii_case("extension")
            && matches_library(raw, &row.soname)
        {
            legacy = Some(start + line.len() - line.trim_start().len());
        }
    }

    let mut next = text.to_owned();
    let mut additions = Vec::new();
    if !enabled && legacy.is_none() {
        additions.push(format!("{key}={}", row.soname));
    }
    if let Some(output) = output.filter(|_| !configured) {
        // The automatic template, unlike the clipboard template, adds no section header.
        additions.push(format!(
            r#"{BEGIN}
xdebug.idekey = "PHPSTORM"
xdebug.client_host = localhost
xdebug.client_port = 9003
xdebug.mode = debug
xdebug.profiler_append = 0
xdebug.profiler_output_name = cachegrind.out.%p
xdebug.start_with_request = yes
xdebug.trigger_value=StartProfileForMe
xdebug.output_dir = "{output}"
{END}"#
        ));
    }
    if !additions.is_empty() {
        let mut block = additions.join("\n");
        if insert > 0 && !text[..insert].ends_with('\n') {
            block.insert(0, '\n');
        }
        if insert < text.len() || text.ends_with('\n') {
            block.push('\n');
        }
        next.insert_str(insert, &block);
    }
    if !enabled && let Some(at) = legacy {
        // Repair the original extension=xdebug.so spelling without losing the value or comment.
        next.insert_str(at, "zend_");
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension_packages::parse;
    use flyenv_module_api::package_catalog::PackageSource;
    use std::{fs, path::PathBuf};

    fn port(name: &str) -> ExtensionPackage {
        parse(
            PackageSource::Port,
            "8.4",
            &format!("php84-{name}\t1.0\tphp"),
        )
        .remove(0)
    }

    fn private(root: &Path, text: &str) -> (ManagedDirectory, PathBuf) {
        let owner = ManagedDirectory::open(root, "php").unwrap();
        let path = owner
            .create_subdirectory(Path::new("php-1234567890abcdef"))
            .unwrap()
            .join("php.ini");
        fs::write(&path, text).unwrap();
        (owner, path)
    }

    #[test]
    fn mapped_library_ignores_comments_and_similar_names_and_stays_global() {
        let row = port("mysql");
        let original = "; extension=mysqli.so\nextension=mysqli.so.bak\n[PATH=/tmp]\nfoo=2\n[HOST=localhost]\nbar=1";
        let next = patch(original, &row, None);
        assert_eq!(
            next,
            "; extension=mysqli.so\nextension=mysqli.so.bak\nextension=mysqli.so\n[PATH=/tmp]\nfoo=2\n[HOST=localhost]\nbar=1"
        );
        assert_eq!(patch(&next, &row, None), next);
        for line in [
            "extension=mysqli",
            "extension='mysqli.so' ; keep",
            "  extension = \"/my ; path/mysqli.so\"",
        ] {
            assert_eq!(patch(line, &row, None), line);
        }
    }

    #[test]
    fn xdebug_reinstall_preserves_private_crlf_file_and_adds_one_automatic_template() {
        let temp = tempfile::tempdir().unwrap();
        let (owner, path) = private(&temp.path().join("with spaces"), "[PHP]\r\n; keep me\r\n");
        let row = port("xdebug");
        enable(&owner, &path, &row).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(
            "[PHP]\r\n; keep me\r\nzend_extension=xdebug.so\r\n;[FlyEnv-xdebug-ini-begin]\r\n"
        ));
        assert!(!text.contains("\n[xdebug]"));
        assert!(!text.replace("\r\n", "").contains('\n'));
        let dir = owner.path.join("xdebug");
        assert!(dir.is_dir());
        assert!(text.contains(&format!("xdebug.output_dir = \"{}\"", dir.display())));
        assert!(text.ends_with(";[FlyEnv-xdebug-ini-end]\r\n"));
        enable(&owner, &path, &row).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn preserves_custom_settings_and_repairs_legacy_loader_in_place() {
        let row = port("xdebug");
        let original = "  extension = \"xdebug.so\" ; keep\n;[FlyEnv-xdebug-ini-begin]\nxdebug.mode = profile\n;[FlyEnv-xdebug-ini-end]";
        let next = patch(original, &row, Some("/new"));
        assert_eq!(next, original.replacen("extension", "zend_extension", 1));
        let custom = "[xdebug]\nxdebug.client_port = 9004\n";
        assert_eq!(
            patch(custom, &row, Some("/new")),
            format!("{custom}zend_extension=xdebug.so\n")
        );
    }

    #[test]
    fn unsafe_output_or_shared_ini_never_publishes_an_edit() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["a\"b", "a\nb", "${HOME}", "a\\b"] {
            let (owner, path) = private(&temp.path().join(name), "; keep");
            assert!(enable(&owner, &path, &port("xdebug")).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), "; keep");
        }
        let (owner, path) = private(temp.path(), "; keep");
        fs::hard_link(&path, temp.path().join("shared.ini")).unwrap();
        assert!(enable(&owner, &path, &port("mysql")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "; keep");
    }
}
