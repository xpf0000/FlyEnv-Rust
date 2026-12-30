#![cfg(unix)]
use super::*;
use flyenv_module_api::package_catalog::OfficialBrew;
use std::{fs, os::unix::fs::PermissionsExt};

#[cfg(test)]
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
    port_package: None,
    brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
    row_actions: false,
    official_brew: None,
    port_description: "Example port",
    port_version: None,
    port_companions: None,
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
                brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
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
                brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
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

#[test]
fn official_tap_only_queries_registered_family_and_marks_trust_rows() {
    let spec = CatalogSpec {
        package: "mongodb",
        port_package: None,
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
        row_actions: true,
        official_brew: Some(OfficialBrew {
            tap: "mongodb/brew",
            families: &["mongodb-community", "mongodb-enterprise"],
        }),
        port_description: "document-oriented",
        port_version: None,
        port_companions: None,
    };
    let (_tmp, bin) = fake(
        r#"
case "$1" in
 tap) echo mongodb/brew;;
 search) printf 'mongodb/brew/mongodb-community@7.0\nother/tap/mongodb-community\nmongodb/brew/mongodb-enterprise\nmongodb/brew/mongosh\n';;
 info)
  [ "$#" = 5 ] && [ "$4" = mongodb/brew/mongodb-community@7.0 ] && [ "$5" = mongodb/brew/mongodb-enterprise ] || exit 8
  printf '[{"full_name":"%s","versions":{"stable":"7"},"installed":[]},{"full_name":"%s","versions":{"stable":"8"},"installed":[]}]' "$4" "$5";;
 *) exit 3;;
esac"#,
    );
    let rows = brew::catalog(&spec, &reader(&bin)).unwrap().rows;
    assert_eq!(rows.len(), 2);
    let (_tmp, bin) = fake("case \"$1\" in tap) echo elsewhere/repo;; *) exit 10;; esac");
    assert_eq!(
        brew::catalog(&spec, &reader(&bin)).unwrap_err().code,
        "tapMissing"
    );
    let (_tmp, bin) = fake(
        "case \"$1\" in tap) echo mongodb/brew;; search) echo mongodb/brew/mongodb-community;; info) echo 'Error: Refusing to load formula mongodb/brew/mongodb-community from untrusted tap mongodb/brew.' >&2; exit 9;; esac",
    );
    let custom_bin = bin.with_file_name("test (copy): brew");
    fs::rename(&bin, &custom_bin).unwrap();
    let result = brew::catalog(&spec, &reader(&custom_bin)).unwrap();
    assert!(result.warnings.is_empty());
    assert_eq!(result.rows.len(), 1);
    assert!(!result.rows[0].installation_known);
    assert!(result.rows[0].trust_required);
    assert!(result.rows[0].version.is_empty());

    let (_tmp, bin) = fake(
        r#"
case "$1" in
 tap) echo mongodb/brew;;
 search) echo 'mongodb/brew/mongodb-community mongodb/brew/mongodb-enterprise other/tap/mongodb-community';;
 info)
  if [ "$#" = 4 ] && [ "$4" = mongodb/brew/mongodb-enterprise ]; then
   printf '[{"full_name":"%s","versions":{"stable":"8.2"},"installed":[]}]' "$4"
  else
   echo 'Error: Refusing to load formula mongodb/brew/mongodb-community from untrusted tap mongodb/brew.' >&2; exit 1
  fi;;
 *) exit 3;;
esac"#,
    );
    let result = brew::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(result.rows.len(), 2);
    assert!(result.warnings.is_empty());
    assert!(!result.rows[0].installation_known);
    assert!(result.rows[0].trust_required);
    assert_eq!(result.rows[1].version, "8.2");
    assert!(result.rows[1].installation_known);
}

#[test]
fn macports_override_uses_the_port_name_for_search_and_rows() {
    let (_root, bin) = fake(
        r#"
case "$1" in
 search) [ "$5" = '^rabbitmq-server[0-9]*$' ] || exit 8
         printf 'rabbitmq-server\t4.3.5\tnet\tThe RabbitMQ AMQP Server\n';;
 installed) printf 'None of the specified ports are installed.\n';;
 *) exit 9;;
esac"#,
    );
    let spec = CatalogSpec {
        package: "rabbitmq",
        port_package: Some("rabbitmq-server".into()),
        port_description: "The RabbitMQ AMQP Server",
        ..SPEC
    };
    let catalog = port::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(catalog.rows[0].name, "rabbitmq-server");
    assert!(catalog.warnings.is_empty());
}

#[test]
fn single_formula_with_required_tap_queries_a_bare_name_without_search() {
    let spec = CatalogSpec {
        official_brew: Some(OfficialBrew {
            tap: "acme/tap",
            families: &["sample"],
        }),
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
        ..SPEC
    };
    let (_dir, missing) = fake("test \"$*\" = tap || exit 8");
    assert_eq!(
        brew::catalog(&spec, &reader(&missing)).unwrap_err().code,
        "tapMissing"
    );
    for (name, tap, allowed) in [
        ("acme/tap/sample", "acme/tap", true),
        ("sample", "homebrew/core", true),
        ("other/tap/sample", "other/tap", false),
        ("sample", "other/tap", false),
        ("acme/tap/sample@1", "acme/tap", false),
    ] {
        let (_dir, bin) = fake(&format!(
            r#"
case "$*" in
 tap) echo acme/tap;;
 'info --json --formula sample') echo '[{{"full_name":"{name}","tap":"{tap}","versions":{{"stable":"2.1"}},"installed":[{{"version":"2.0"}}]}}]';;
 *) exit 8;;
esac"#
        ));
        let result = brew::catalog(&spec, &reader(&bin));
        assert_eq!(result.is_ok(), allowed, "{name}: {result:?}");
        if let Ok(result) = result {
            assert_eq!(result.rows[0].name, name);
            assert_eq!(result.rows[0].installed, ["2.0"]);
        }
    }
}

#[test]
fn executable_probe_matches_the_exact_port_version_and_isolates_failures() {
    let spec = CatalogSpec {
        port_version: Some(|name, remaining| {
            assert!(!remaining.is_zero());
            match name {
                "sample" => Ok(Some("1.2".into())),
                "sample2" => Err(Error::new("version", "invalid banner")),
                _ => panic!("unexpected port probe"),
            }
        }),
        ..SPEC
    };
    let (_dir, bin) = fake(
        r#"
test "$*" = 'search --name --line --regex ^sample[0-9]*$' || exit 9
printf 'sample\t1.2\tnet\tExample port\nsample\t1.11\tnet\tExample port\nsample2\t2.0\tnet\tExample port\nsample3\t2.0\tnet\tunrelated\nsample-other\t3\tnet\tExample port\n'
"#,
    );
    let result = port::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(result.rows.len(), 3);
    assert!(!result.rows[0].installation_known);
    assert!(result.rows[1].installation_known && result.rows[1].installed.is_empty());
    assert_eq!(result.rows[2].installed, ["1.2"]);
    assert_eq!(result.warnings.len(), 2);
}

#[test]
fn exact_formula_lookup_requires_the_declared_name_before_info() {
    let spec = CatalogSpec {
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::ExactSearch,
        ..SPEC
    };
    for name in ["", "sample@3", "acme/tap/sample", "sample"] {
        let (dir, bin) = fake(&format!(
            r#"
case "$1" in
    search) [ "$*" = 'search -q --formula /^sample$/' ] || exit 70
            echo '{name}' ;;
    info) [ "$*" = "info --json --formula sample" ] || exit 72
          touch "$0.info"
          echo '[{{"full_name":"sample","versions":{{"stable":"3"}},"installed":[]}}]' ;;
    *) exit 71 ;;
esac"#
        ));
        let result = brew::catalog(&spec, &reader(&bin));
        assert_eq!(dir.path().join("manager.info").exists(), name == "sample");
        match name {
            "" => assert!(result.unwrap().rows.is_empty()),
            "sample" => assert_eq!(result.unwrap().rows[0].name, "sample"),
            _ => assert!(result.is_err()),
        }
    }
}

#[test]
fn exact_search_rejects_info_for_a_different_formula_or_tap() {
    let spec = CatalogSpec {
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::ExactSearch,
        ..SPEC
    };
    for (name, tap) in [
        ("other/tap/sample", "other/tap"),
        ("sample", "other/tap"),
        ("unrelated", "homebrew/core"),
    ] {
        let (_tmp, bin) = fake(&format!(
            r#"case "$1" in
    search) echo sample ;;
    info) echo '[{{"full_name":"{name}","tap":"{tap}","versions":{{"stable":"3"}},"installed":[]}}]' ;;
    *) exit 71 ;;
esac"#
        ));
        assert!(brew::catalog(&spec, &reader(&bin)).is_err(), "{name} {tap}");
    }
}

#[test]
fn macports_integer_ports_match_category_and_description_before_checking_installation() {
    let spec = CatalogSpec {
        package: "ruby",
        port_package: Some(flyenv_module_api::package_catalog::PortQuery {
            category: "lang ruby",
            .."ruby".into()
        }),
        port_description: "Powerful and clean object-oriented scripting language",
        ..SPEC
    };
    let (_temp, bin) = fake(&format!(
        r#"
case "$*" in
 'search --name --line --regex ^ruby[0-9]*$')
    printf 'ruby\t1.8.7\tlang ruby\t{desc}\nruby33\t3.3.5\tlang ruby devel\t{desc}\n'
    printf 'ruby34\t3.4.0\tlang rubyish\t{desc}\nruby3.5\t3.5.0\tlang ruby\t{desc}\n'
    printf 'ruby31\t3.1.0\tlang ruby\tunrelated\nruby32\t3.2.0\tlang\tlang ruby {desc}\n';;
 'installed ruby ruby33') printf 'The following ports are currently installed:\n  ruby33 @3.3.5_0 (active)\n';;
 *) exit 8;;
esac"#,
        desc = spec.port_description
    ));
    let result = port::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(result.rows.len(), 2);
    assert_eq!(result.rows[0].name, "ruby33");
    assert_eq!(result.rows[0].active.as_deref(), Some("3.3.5_0"));
    assert_eq!(result.rows[1].name, "ruby");
    assert!(result.rows[1].installation_known && result.rows[1].installed.is_empty());
    assert_eq!(result.warnings.len(), 1);
}

#[test]
fn macports_dotted_ports_require_nonempty_digits_in_each_component() {
    let spec = CatalogSpec {
        package: "perl",
        port_package: Some(flyenv_module_api::package_catalog::PortQuery {
            category: "lang",
            dotted_version: true,
            .."perl".into()
        }),
        port_description: "Practical Extraction and Report Language",
        ..SPEC
    };
    let (_temp, bin) = fake(&format!(
        r#"
case "$*" in
 'search --name --line --regex ^perl[0-9.]+$')
    for name in perl perl5..1 perl5. perl.5 perl5.38x perl5.38 perl5.34; do
        printf '%s\t%s.0\tlang perl\t{desc}\n' "$name" "${{name#perl}}"
    done
    printf 'perl5\t5.38\tlang\twrapper\nperl5.40\t5.40.0\totherlang\t{desc}\n';;
 'installed perl5.38 perl5.34') printf 'None of the specified ports are installed.\n';;
 *) exit 8;;
esac"#,
        desc = spec.port_description
    ));
    let result = port::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(
        result.rows.iter().map(|r| &*r.name).collect::<Vec<_>>(),
        ["perl5.38", "perl5.34"]
    );
    assert!(result.rows.iter().all(|row| row.installation_known));
    assert_eq!(result.warnings.len(), 1);
    let (_temp, bin) = fake("echo 'No match for ^perl[0-9.]+$ found'");
    assert!(port::catalog(&spec, &reader(&bin)).unwrap().rows.is_empty());
}

#[test]
fn exact_port_ignores_numbered_siblings_and_checks_the_declared_binary() {
    let spec = CatalogSpec {
        package: "sample",
        port_package: Some(flyenv_module_api::package_catalog::PortQuery {
            exact: true,
            installed: Some(|name| name == "sample"),
            .."sample".into()
        }),
        port_description: "Sample CLI",
        ..SPEC
    };
    let (_temp, bin) = fake(
        r#"
case "$*" in
 'search --name --line --regex ^sample$')
    printf 'sample\t1.2.3\tlang\tSample CLI\nsample12\t1.2.0\tlang\tSample CLI\n';;
 *) exit 8;;
esac"#,
    );
    let result = port::catalog(&spec, &reader(&bin)).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0].installed, ["1.2.3"]);
    assert_eq!(result.warnings.len(), 1);
}

#[test]
fn versioned_search_never_invents_a_base_formula() {
    let spec = CatalogSpec {
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::VersionedSearch,
        ..SPEC
    };
    for (response, count) in [
        ("exit 1", None),
        ("exit 0", Some(0)),
        ("echo sample@2", Some(1)),
        ("echo other", None),
        ("echo other/tap/sample@2", None),
    ] {
        let (_temp, bin) = fake(&format!(
            r#"
echo "$*" >> "$0.calls"
case "$1" in
 search) {response};;
 info) echo '[{{"full_name":"sample@2","versions":{{"stable":"2"}},"installed":[]}}]';;
 *) exit 5;;
esac"#
        ));
        let result = brew::catalog(&spec, &reader(&bin));
        assert_eq!(result.ok().map(|r| r.rows.len()), count);
        let calls = fs::read_to_string(bin.with_extension("calls")).unwrap();
        let mut expected = String::from("search -q --formula /^sample(@[0-9.]+)?$/\n");
        if count == Some(1) {
            expected.push_str("info --json --formula sample@2\n");
        }
        assert_eq!(calls, expected);
    }
}

#[test]
fn independent_versions_still_queries_the_base_even_when_search_fails() {
    let spec = CatalogSpec {
        package: "mariadb",
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::IndependentVersions,
        ..SPEC
    };
    for (response, names) in [
        ("echo mariadb@11.8", "mariadb mariadb@11.8"),
        ("exit 0", "mariadb"),
        ("exit 7", "mariadb"),
    ] {
        let (_temp, bin) = fake(&format!(
            r#"
echo "$*" >> "$0.calls"
case "$1" in
 search) {response};;
 info)
    shift 3
    sep=""
    printf '['
    for item in "$@"; do
        printf '%s{{"full_name":"%s","versions":{{"stable":"11.8"}},"installed":[]}}' "$sep" "$item"
        sep=","
    done
    printf ']';;
 *) exit 5;;
esac"#
        ));
        let result = brew::catalog(&spec, &reader(&bin)).unwrap();
        let calls = fs::read_to_string(bin.with_extension("calls")).unwrap();
        println!("{response}: {calls}warnings: {:?}", result.warnings);
        assert_eq!(
            calls,
            format!("search -q --formula /^mariadb@[0-9.]+$/\ninfo --json --formula {names}\n")
        );
        assert_eq!(
            result
                .rows
                .iter()
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join(" "),
            names
        );
        assert_eq!(result.warnings.len(), usize::from(response == "exit 7"));
    }
}

#[test]
fn versioned_search_rejects_unrequested_taps() {
    let spec = CatalogSpec {
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::VersionedSearch,
        ..SPEC
    };
    let (_temp, bin) = fake(
        r#"
case "$1" in
 search) echo sample@2;;
 info) echo '[{"full_name":"sample@2","tap":"other/tap","versions":{"stable":"2"},"installed":[]}]';;
 *) exit 5;;
esac"#,
    );
    let error = brew::catalog(&spec, &reader(&bin)).unwrap_err();
    assert_eq!(error.code, "catalogFormat");
    assert!(error.message.contains("Unexpected formula tap"));
}

#[test]
fn versioned_families_validate_search_info_and_port_rows_independently() {
    use flyenv_module_api::package_catalog::{BrewLookup, PortQuery};
    let spec = CatalogSpec {
        brew_lookup: BrewLookup::VersionedFamilies(&["sample", "other"]),
        port_package: Some(PortQuery {
            family: Some(("^(sample|other)[0-9.]*$", |name| {
                matches!(name, "other" | "sample7.1")
            })),
            description: Some(|line| line.starts_with("Example ") || line.starts_with("Another ")),
            installed: Some(|name| name == "other"),
            .."sample".into()
        }),
        ..SPEC
    };
    for accepted in ["sample", "other", "other@7.1", "sample@11"] {
        assert!(brew::allowed(accepted, &spec));
    }
    for rejected in [
        "other@",
        "unrelated",
        "bad/tap/other@7",
        "other@7..1",
        "sample-x",
    ] {
        assert!(!brew::allowed(rejected, &spec));
    }
    let (_temp, bin) = fake(
        r#"
case "$1 $2" in
    "search -q") test "$4" = '/^(sample|other)(@[0-9.]+)?$/' || exit 4; echo 'other@7.1';;
    "info --json") echo '[{"full_name":"other@7.1","versions":{"stable":"7.1.1"},"installed":[]}]';;
    "search --name")
        test "$5" = '^(sample|other)[0-9.]*$' || exit 5
        printf 'other\t7.1\tlang\tAnother port\nsample7.1\t7.1\tlang\tExample port\nsample7.1\t5\tlang\tWrong description\n';;
    *) exit 6;;
esac
"#,
    );
    assert_eq!(
        brew::catalog(&spec, &reader(&bin)).unwrap().rows[0].name,
        "other@7.1"
    );
    let rows = port::catalog(&spec, &reader(&bin)).unwrap().rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].installed, ["7.1"]);
    assert!(rows[1].installed.is_empty());
}

#[test]
fn tapped_versions_query_the_base_and_siblings_even_with_a_missing_tap() {
    let spec = CatalogSpec {
        package: "example/tap/sample",
        brew_lookup: flyenv_module_api::package_catalog::BrewLookup::TappedVersions {
            tap_command: "example/homebrew-tap",
        },
        official_brew: Some(OfficialBrew {
            tap: "example/tap",
            families: &["sample"],
        }),
        row_actions: true,
        port_description: "",
        ..SPEC
    };
    for missing in [true, false] {
        let (_temp, bin) = fake(&format!(
            r#"
case "$1" in
tap) echo '{}';;
search) test "$4" = '/^(example\/tap\/sample)@[\d\.]+$/' || exit 30
        echo other/tap/sample@3
        echo example/tap/sample@2
        echo example/tap/sample@bad;;
info) [ "$4" = example/tap/sample ] && [ "$5" = example/tap/sample@2 ] && [ "$#" = 5 ] || exit 31
      echo '[{{"full_name":"example/tap/sample","tap":"example/tap","versions":{{"stable":"3"}},"installed":[]}},{{"full_name":"example/tap/sample@2","tap":"example/tap","versions":{{"stable":"2"}},"installed":[]}}]';;
*) exit 32;;
esac
"#,
            if missing { "" } else { "example/tap" }
        ));
        let result = brew::catalog(&spec, &reader(&bin)).unwrap();
        assert_eq!(result.rows.len(), 2, "{:?}", result.warnings);
        assert_eq!(
            result.missing_tap.as_deref(),
            missing.then_some("example/tap")
        );
        assert_eq!(result.warnings.len(), 1);
        assert!(result.warnings[0].contains("Unexpected Homebrew search result"));
    }
    for name in [
        "other/tap/sample",
        "sample",
        "example/tap/sample@bad",
        "sample@2",
        "example/tap/not-sample",
    ] {
        assert!(!brew::allowed(name, &spec));
    }
}
