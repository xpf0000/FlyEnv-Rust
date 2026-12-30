use super::*;
use flyenv_module_api::package_catalog::OfficialBrew;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

const SPEC: CatalogSpec = CatalogSpec {
    package: "php",
    port_package: None,
    brew_lookup: BrewLookup::CoreAndTap,
    row_actions: true,
    official_brew: Some(OfficialBrew {
        tap: "shivammathur/php",
        families: &["php"],
    }),
    port_description: "",
    port_version: None,
    port_companions: None,
};

fn query(root: &Path, script: &str) -> Result<PackageCatalog> {
    let bin = root.join("brew");
    fs::write(
        &bin,
        format!(
            "#!/bin/sh\ncd \"$(dirname \"$0\")\" || exit 1\nprintf '%s\\n' \"$*\" >> calls\n{script}\n"
        ),
    )?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    let reader = Reader {
        bin: &bin,
        deadline: Instant::now() + Duration::from_secs(5),
        notices: Default::default(),
    };
    catalog(&SPEC, &reader)
}

#[test]
fn only_declared_tap_and_core_and_their_numbered_variants_are_allowed() {
    for name in [
        "php",
        "php@8.4",
        "homebrew/core/php",
        "homebrew/core/php@8",
        "shivammathur/php/php",
        "shivammathur/php/php@8.4",
    ] {
        assert!(allowed(name, &SPEC), "{name}");
    }
    for name in [
        "php-fpm",
        "foo/php/php",
        "php@.8",
        "php@8.",
        "php@8..4",
        "php@8.4\n",
        "homebrew/core/php@8/../a",
        "shivammathur/php/php@8.4x",
    ] {
        assert!(!allowed(name, &SPEC), "{name}");
    }
}

#[test]
fn optional_tap_absent_still_has_core_and_does_not_request_unavailable_names() {
    let root = tempfile::tempdir().unwrap();
    let result = query(
        root.path(),
        r#"
case "$1" in
 tap) echo other/tap;;
 search) printf 'php@8.4\nshivammathur/php/php@8.4\nother/tap/php@8.3\nphp@8.1 --bad\n';;
 info)
 printf '[{"full_name":"php@8.4","versions":{"stable":"8.4.23"},"installed":[]},{"full_name":"php","versions":{"stable":"8.5.1"},"installed":[]}]';;
 *) exit 1;;
esac"#,
    ).unwrap();
    assert_eq!(result.missing_tap.as_deref(), Some("shivammathur/php"));
    assert_eq!(result.rows.len(), 2);
    assert_eq!(result.rows[0].name, "php");
    let calls = fs::read_to_string(root.path().join("calls")).unwrap();
    assert_eq!(
        calls.lines().last(),
        Some("info homebrew/core/php homebrew/core/php@8.4 --json --formula")
    );
    assert_eq!(calls.lines().count(), 3);
}

#[test]
fn optional_tap_offer_survives_total_core_metadata_failure() {
    for search in ["exit 0", "echo php@8.4"] {
        let root = tempfile::tempdir().unwrap();
        let result = query(
            root.path(),
            &format!(
                r#"
case "$1" in
 tap) exit 0;;
 search) {search};;
 info) echo 'Core unavailable' >&2; exit 4;;
 *) exit 1;;
esac"#
            ),
        )
        .unwrap();
        assert_eq!(result.missing_tap.as_deref(), Some("shivammathur/php"));
        assert!(result.rows.is_empty());
        assert!(
            result
                .warnings
                .iter()
                .any(|w| w.contains("Core unavailable"))
        );
    }
}

#[test]
fn missing_core_metadata_cannot_hide_the_active_core_keg_from_a_tap_row() {
    let root = tempfile::tempdir().unwrap();
    receipt(&root.path().join("Cellar/php/8.4.25"), "homebrew/core").unwrap();
    let result = query(
        root.path(),
        r#"
case "$1" in
 tap) echo shivammathur/php;;
 search) exit 0;;
 info)
 [ "$#" = 4 ] && [ "$2" = shivammathur/php/php ] || exit 4
 printf '[{"name":"php","full_name":"shivammathur/php/php","tap":"shivammathur/php","versions":{"stable":"8.5.9"},"installed":[{"version":"8.4.25"}]}]';;
 --cellar) echo "$PWD/Cellar";;
 *) exit 1;;
esac"#,
    ).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert!(result.rows[0].installed.is_empty());
    assert_eq!(result.rows[0].conflicting_formula.as_deref(), Some("php"));
}

#[test]
fn failed_search_keeps_seeds_batch_failure_recovers_valid_sources() {
    let root = tempfile::tempdir().unwrap();
    let result = query(
        root.path(),
        r#"
case "$1" in
 tap) echo shivammathur/php;;
 search) exit 1;;
 info)
 [ "$#" = 4 ] || exit 4
 [ "$2" = "homebrew/core/php" ] || exit 5
 printf '[{"full_name":"php","versions":{"stable":"8.5.1"},"installed":[]}]';;
 *) exit 1;;
esac"#,
    )
    .unwrap();
    assert!(result.missing_tap.is_none());
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0].name, "php");
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("shivammathur/php/php"))
    );
    let calls = fs::read_to_string(root.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 5);
}

#[test]
fn qualified_batch_deduplicates_aliases_sorts_and_reads_one_cellar() {
    let root = tempfile::tempdir().unwrap();
    let active = root.path().join("Cellar/php@8.4/8.4.25");
    fs::create_dir_all(&active).unwrap();
    fs::write(
        active.join("INSTALL_RECEIPT.json"),
        r#"{"source":{"tap":"shivammathur/php"}}"#,
    )
    .unwrap();
    let result = query(
        root.path(),
        r#"
case "$1" in
 tap) echo shivammathur/php;;
 search) printf 'php@8.4\nphp@8.5\nshivammathur/php/php@8.4\nphp@8.4\n';;
 info) printf '[
 {"name":"php","full_name":"php","tap":"homebrew/core","versions":{"stable":"8.5.9"},"installed":[],"aliases":["php@8.5"]},
 {"name":"php","full_name":"php","tap":"homebrew/core","versions":{"stable":"8.5.9"},"installed":[]},
 {"name":"php","full_name":"shivammathur/php/php","tap":"shivammathur/php","versions":{"stable":"8.5.10"},"installed":[]},
 {"name":"php@8.4","full_name":"php@8.4","tap":"homebrew/core","versions":{"stable":"8.4.25"},"installed":[{"version":"8.4.25"}]},
 {"name":"php@8.4","full_name":"shivammathur/php/php@8.4","tap":"shivammathur/php","versions":{"stable":"8.4.25"},"installed":[{"version":"8.4.25"}]}]';;
 --cellar) echo "$PWD/Cellar";;
 *) exit 1;;
esac"#,
    ).unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    let names: Vec<_> = result.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "shivammathur/php/php",
            "php",
            "php@8.4",
            "shivammathur/php/php@8.4"
        ]
    );
    assert!(result.rows[2].installed.is_empty());
    assert_eq!(
        result.rows[2].conflicting_formula.as_deref(),
        Some("shivammathur/php/php@8.4")
    );
    assert_eq!(result.rows[3].installed, ["8.4.25"]);
    assert!(result.rows[3].conflicting_formula.is_none());
    let calls = fs::read_to_string(root.path().join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 4);
    assert_eq!(
        calls.lines().nth(1),
        Some(r"search -q --formula /^(php|shivammathur/php/php)@[\d\.]+$/")
    );
}

const READ_SOURCES: &str = r#"
case "$1" in
 tap) echo shivammathur/php;;
 search) exit 0;;
 info)
 active=$(cat active)
 printf '[
 {"name":"php","full_name":"php","tap":"homebrew/core","versions":{"stable":"8.5.9"},"installed":[{"version":"8.4.24"},{"version":"8.4.25"}],"linked_keg":"%s"},
 {"name":"php","full_name":"shivammathur/php/php","tap":"shivammathur/php","versions":{"stable":"8.5.9"},"installed":[{"version":"8.4.24"},{"version":"8.4.25"}],"linked_keg":"%s"}]' "$active" "$active";;
 --cellar) echo "$PWD/Cellar";;
 *) exit 2;;
esac"#;

fn receipt(path: &Path, tap: &str) -> std::io::Result<()> {
    fs::create_dir_all(path)?;
    fs::write(
        path.join("INSTALL_RECEIPT.json"),
        serde_json::json!({"source":{"tap":tap}}).to_string(),
    )
}

#[test]
fn linked_beats_opt_then_other_receipts_and_invalid_active_receipt_preserves_json() {
    let root = tempfile::tempdir().unwrap();
    let prefix = root.path();
    let active = prefix.join("active");
    let rack = prefix.join("Cellar/php");
    receipt(&rack.join("8.4.24"), "homebrew/core").unwrap();
    receipt(&rack.join("8.4.25"), "shivammathur/php").unwrap();
    fs::write(&active, "").unwrap();
    let both = |rows: Vec<PackageRow>| {
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .all(|r| !r.installed.is_empty() && r.conflicting_formula.is_none())
        );
    };
    both(query(prefix, READ_SOURCES).unwrap().rows);
    fs::create_dir(prefix.join("opt")).unwrap();
    symlink(rack.join("8.4.25"), prefix.join("opt/php")).unwrap();
    let rows = query(prefix, READ_SOURCES).unwrap().rows;
    assert_eq!(
        rows[0].conflicting_formula.as_deref(),
        Some("shivammathur/php/php")
    );
    fs::write(&active, "8.4.24").unwrap();
    let rows = query(prefix, READ_SOURCES).unwrap().rows;
    assert_eq!(rows[1].conflicting_formula.as_deref(), Some("php"));
    assert!(rows[1].active.is_none());
    fs::write(rack.join("8.4.24/INSTALL_RECEIPT.json"), "{broken").unwrap();
    both(query(prefix, READ_SOURCES).unwrap().rows);
    fs::write(&active, "missing").unwrap();
    both(query(prefix, READ_SOURCES).unwrap().rows);
}

#[test]
fn opt_and_receipts_cannot_escape_the_selected_rack() {
    let root = tempfile::tempdir().unwrap();
    let prefix = root.path();
    let rack = prefix.join("Cellar/php");
    let outside = prefix.join("Cellar/other/8.4.24");
    receipt(&outside, "elsewhere/php").unwrap();
    fs::create_dir_all(rack.join("8.4.25")).unwrap();
    symlink(&outside, rack.join("8.4.24")).unwrap();
    symlink(
        outside.join("INSTALL_RECEIPT.json"),
        rack.join("8.4.25/INSTALL_RECEIPT.json"),
    )
    .unwrap();
    fs::create_dir(prefix.join("opt")).unwrap();
    symlink(&outside, prefix.join("opt/php")).unwrap();
    for active in ["", "../other/8.4.24", "8.4.24", "8.4.25"] {
        fs::write(prefix.join("active"), active).unwrap();
        let rows = query(prefix, READ_SOURCES).unwrap().rows;
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| !r.installed.is_empty()), "{active}");
    }
    // A foreign opt target must not suppress legitimate local receipts.
    fs::remove_file(rack.join("8.4.24")).unwrap();
    receipt(&rack.join("8.4.24"), "homebrew/core").unwrap();
    fs::write(prefix.join("active"), "").unwrap();
    let rows = query(prefix, READ_SOURCES).unwrap().rows;
    assert_eq!(rows[1].conflicting_formula.as_deref(), Some("php"));
}

#[test]
fn mismatched_taps_and_out_of_family_rows_do_not_mask_a_valid_result() {
    let root = tempfile::tempdir().unwrap();
    let result = query(
        root.path(),
        r#"
case "$1" in
 tap) echo shivammathur/php;;
 search) exit 0;;
 info)
 printf '[
 {"name":"php","full_name":"php","tap":"homebrew/core","versions":{"stable":"8.5.1"},"installed":[]},
 {"name":"php","full_name":"shivammathur/php/php","tap":"unexpected/php","versions":{"stable":"8.5.5"},"installed":[]},
 {"name":"php","full_name":"other/php/php","tap":"other/php","versions":{"stable":"8.5.5"},"installed":[]}]';;
 *) exit 1;;
esac"#,
    ).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0].name, "php");
    assert!(!result.warnings.is_empty());
}

#[test]
fn unavailable_or_untrusted_tap_does_not_hide_independent_core_metadata() {
    for tap in ["exit 2", "echo shivammathur/php"] {
        let root = tempfile::tempdir().unwrap();
        let result = query(
            root.path(),
            &format!(
                r#"
case "$1" in
 tap) {tap};;
 search) echo shivammathur/php/php@8.4;;
 info)
 if [ "$2" = shivammathur/php/php@8.4 ]; then
  echo 'Error: Refusing to load formula shivammathur/php/php@8.4 from untrusted tap shivammathur/php.' >&2; exit 1
 fi
 if [ "$#" != 4 ] || [ "$2" = shivammathur/php/php ]; then
  echo 'Error: Refusing to load formula shivammathur/php/php-zts from untrusted tap shivammathur/php.' >&2; exit 1
 fi
 [ "$2" = homebrew/core/php ] || exit 9
 printf '[{{"full_name":"php","versions":{{"stable":"8.5.1"}},"installed":[]}}]';;
 *) exit 1;;
esac"#
            ),
        )
        .unwrap();
        assert!(result.missing_tap.is_none());
        let tapped = tap.starts_with("echo");
        assert_eq!(result.rows.len(), if tapped { 2 } else { 1 });
        assert_eq!(result.rows[0].name, "php");
        assert!(!result.warnings.is_empty());
        let calls = fs::read_to_string(root.path().join("calls")).unwrap();
        assert_eq!(calls.contains("info shivammathur/"), tapped);
        if tapped {
            assert_eq!(result.rows[1].name, "shivammathur/php/php@8.4");
            assert!(!result.rows[1].installation_known);
            assert!(result.warnings.iter().any(|w| w.contains("php-zts")));
        }
    }
}
