#![cfg(unix)]
use super::*;
use std::{fs, os::unix::fs::PermissionsExt};

fn fake(contents: &str) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("manager");
    fs::write(&path, format!("#!/bin/sh\n{contents}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    (temp, path)
}
fn reader(path: &Path) -> Reader<'_> {
    Reader {
        bin: path,
        deadline: Instant::now() + Duration::from_secs(5),
        notices: Default::default(),
    }
}
const SPEC: CatalogSpec = CatalogSpec {
    package: "sample",
    brew_versioned: true,
    port_description: "Example port",
};

#[test]
fn declared_homebrew_aliases_resolve_to_one_row_within_the_same_tap() {
    for batch in [true, false] {
        let metadata = r#"{"full_name":"acme/main/sample","versions":{"stable":"2"},"installed":[],"aliases":["sample@2","other/tap/sample@3"]}"#;
        let (_temp, bin) = fake(&format!(
            r#"
case "$1" in
 search) printf 'acme/main/sample@2\nother/tap/sample@3\n';;
 info)
   if [ "$#" -gt 4 ]; then
       {mixed}
   elif [ "$4" = "other/tap/sample@3" ]; then
       printf '[]'
   else printf '[{metadata}]'; fi;;
 *) exit 8;;
esac"#,
            mixed = if batch {
                format!("printf '[{metadata}]'")
            } else {
                "printf '[]'".into()
            }
        ));
        let result = brew::catalog(&SPEC, &reader(&bin)).unwrap();
        assert_eq!(result.rows.len(), 1);
        assert_eq!(result.rows[0].name, "acme/main/sample");
        assert_eq!(
            result.warnings,
            ["catalogFormat: Missing Homebrew metadata for other/tap/sample@3"]
        );
    }
}

#[test]
fn versioned_search_recovers_independent_taps_after_a_batch_failure() {
    let (_temp, bin) = fake(
        r#"
[ "$HOMEBREW_NO_AUTO_UPDATE" = 1 ] || exit 3
case "$1" in
 search) printf 'acme/main/sample@2\nsample@8\n';;
 info)
   [ "$#" = 4 ] || exit 4
   [ "$4" != sample@8 ] || exit 5
   printf '[{"full_name":"%s","versions":{"stable":"2.3"},"installed":[{"version":"2.1"}],"linked_keg":null}]' "$4";;
 *) exit 6;;
esac"#,
    );
    let result = brew::catalog(&SPEC, &reader(&bin)).unwrap();
    assert_eq!(
        result.rows.iter().map(|r| &*r.name).collect::<Vec<_>>(),
        ["acme/main/sample@2", "sample"]
    );
    assert_eq!(result.rows[0].installed, ["2.1"]);
    assert!(result.rows[0].active.is_none());
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("Missing Homebrew metadata for sample@8"))
    );
}
#[test]
fn failures_remain_distinct_from_an_empty_catalog() {
    let (_temp, bin) = fake("echo 'No match for ^sample[0-9]*$ found'");
    assert!(port::catalog(&SPEC, &reader(&bin)).unwrap().rows.is_empty());
    let (_temp, bin) = fake("echo 'invalid'");
    assert_eq!(
        port::catalog(&SPEC, &reader(&bin)).unwrap_err().code,
        "catalogFormat"
    );
    let (_temp, bin) = fake("printf 'bad JSON'");
    assert_eq!(
        brew::catalog(
            &CatalogSpec {
                brew_versioned: false,
                ..SPEC
            },
            &reader(&bin)
        )
        .unwrap_err()
        .code,
        "catalogFormat"
    );
    let (_temp, bin) = fake("sleep 3");
    let mut slow = reader(&bin);
    slow.deadline = Instant::now() + Duration::from_millis(60);
    assert_eq!(
        port::catalog(&SPEC, &slow).unwrap_err().code,
        "managerTimeout"
    );
}
#[test]
fn macports_tracks_inactive_versions_and_keeps_unknown_installation_state_on_failure() {
    let search =
        "printf 'sample\\t3.3\\twww\\tExample port\\nsample2\\t2.4\\twww\\tExample port\\n'";
    for fail in [false, true] {
        let installed = if fail {
            "exit 6"
        } else {
            "printf 'The following ports are currently installed:\\n  sample @2.0_1\\n  sample @1.1_0 (active)\\n'"
        };
        let (_temp, bin) = fake(&format!(
            "case \"$1\" in search) {search};; installed) {installed};; *) exit 7;; esac"
        ));
        let result = port::catalog(&SPEC, &reader(&bin)).unwrap();
        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.rows[0].installation_known, !fail);
        if fail {
            assert!(!result.warnings.is_empty());
        } else {
            assert_eq!(result.rows[0].installed, ["2.0_1", "1.1_0"]);
            assert_eq!(result.rows[0].active.as_deref(), Some("1.1_0"));
            assert!(result.rows[1].installed.is_empty());
        }
    }
}

#[test]
fn partial_success_and_missing_names_do_not_discard_verified_rows() {
    let (_temp, bin) = fake(
        r#"
case "$1" in
 search) printf 'sample@2\nsample@4\n';;
 info)
    if [ "$#" = 6 ]; then
        printf '[{"full_name":"sample","versions":{"stable":"1"},"installed":[]},{"full_name":"sample","versions":{"stable":"1"},"installed":[]},{"bad":true}]'
    elif [ "$4" = 'sample@2' ]; then
        printf '[{"full_name":"sample@2","versions":{"stable":"2"},"installed":[]}]'
    elif [ "$4" = 'sample@4' ]; then printf '[]'
    else exit 8; fi;;
 *) exit 1;;
esac"#,
    );
    let data = brew::catalog(&SPEC, &reader(&bin)).unwrap();
    assert_eq!(
        data.rows.iter().map(|r| &*r.name).collect::<Vec<_>>(),
        ["sample", "sample@2"]
    );
    for notice in [
        "Duplicate",
        "Unexpected formula",
        "Missing Homebrew metadata for sample@4",
    ] {
        assert!(data.warnings.iter().any(|v| v.contains(notice)));
    }
    let (_temp, bin) = fake("printf '[]'");
    assert_eq!(
        brew::catalog(
            &CatalogSpec {
                brew_versioned: false,
                ..SPEC
            },
            &reader(&bin)
        )
        .unwrap_err()
        .code,
        "catalogFormat"
    );
    let (_temp, bin) = fake(
        r#"
case "$1" in
 search) printf 'sample\t2\twww\tExample port\nbad-row\n';;
 installed) printf 'None of the specified ports are installed.\n';;
 *) exit 1;;
esac"#,
    );
    let data = port::catalog(&SPEC, &reader(&bin)).unwrap();
    assert_eq!(data.rows.len(), 1);
    assert!(data.rows[0].installation_known);
    assert!(
        data.warnings
            .iter()
            .any(|v| v.contains("Invalid MacPorts catalog row"))
    );
}
