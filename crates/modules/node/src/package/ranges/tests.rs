use super::{preferred, suggestion, target};
use serde_json::json;

#[test]
fn preserves_precision_operators_and_aliases_from_the_original_probe() {
    let data = json!({
        "dist-tags":{"latest":"2.3.4"},
        "versions":{"2.3.4":{"version":"2.3.4"},"2.7.3":{"version":"2.7.3"}}
    });
    for (old, expected) in [
        ("1.2.3", "2.3.4"),
        ("^2.0.0", "^2.3.4"),
        ("~1.2.3", "~2.3.4"),
        ("1", "2"),
        ("1.2", "2.3"),
        ("1.x", "2.x"),
        ("1.2.*", "2.3.*"),
        ("v1.2.3", "v2.3.4"),
        ("~v1.2.3", "~v2.3.4"),
        (">1.2.3", ">=2.3.4"),
        ("<=1.2.3", "^2.3.4"),
        ("<2.3.4", "^2.3.4"),
        ("^1.0.0 || ^2.0.0", "^2.3.4"),
        ("npm:@org/data@~1.0.1", "npm:@org/data@~2.3.4"),
        ("1.0.0 - 2.0.0", "2.3.4"),
        ("~1.2 || ~1.3.0", "~2.3"),
        (">= 1.0.0 < 2.0.0", "^2.3.4"),
        ("2.3.4-beta.2", "2.3.4"),
        ("~1.0.0", "~2.3.4"),
    ] {
        assert_eq!(
            suggestion(old, &data, "^").as_deref(),
            Some(expected),
            "{old}"
        );
    }
    for old in [
        "2.x",
        "2.3",
        "2.3.x",
        "2.3.4",
        "<=2.3.4",
        "2.3.4+meta",
        "^3.0.0",
        "2.4.0-beta.1",
    ] {
        assert_eq!(target("data", old).as_deref(), Some("data"));
        assert_eq!(suggestion(old, &data, "^"), None, "{old}");
    }
}

#[test]
fn registry_lookups_exclude_unsupported_or_invalid_declarations() {
    assert_eq!(
        target("alias", "npm:@org/data@^1.0.0").as_deref(),
        Some("@org/data")
    );
    assert_eq!(target("@org/a", "1.x").as_deref(), Some("@org/a"));
    for name in [
        "",
        "..",
        "@scope/..",
        "@scope/a/b",
        "@org",
        "a/b",
        "a?x",
        "a%2fb",
        "bad\nname",
    ] {
        assert_eq!(target(name, "1"), None, "{name}");
    }
    for old in [
        "*",
        "x",
        "x.x",
        "^*",
        "",
        "latest",
        "next",
        "file:../a",
        "workspace:*",
        "github:a/b",
        "npm:foo",
        "npm:../x@1",
        "npm:@org/data@latest",
        "01.2.3",
        "1.2.3.",
        "1..3",
        "1.2.3.4",
        "1.2.x.3",
        "1.2-rc",
        "1.2.3 - ^2.0.0",
        "^1 ||",
        ">= 1.0.0 <",
    ] {
        assert_eq!(target("package", old), None, "{old}");
    }
}

#[test]
fn prereleases_deprecations_and_compact_registry_metadata() {
    let data = json!({
        "dist-tags":{"latest":"3.0.0-beta.2"},
        "versions":{
            "3.0.0-beta.2":null, "2.7.3":null, "2.4.0":null,
            "2.9.0":{"deprecated":"unsupported"}, "4.0.0":{"deprecated":true},
            "9.0.0":{"version":"8.0.0"}, "bad":null
        }
    });
    // NCU 18.3.1 includes deprecated releases by default, even during
    // the fallback from a prerelease tag to the greatest stable release.
    assert_eq!(suggestion("1.0.0", &data, "").as_deref(), Some("4.0.0"));
    let mut tagged = data.clone();
    tagged["dist-tags"]["latest"] = json!("2.9.0");
    assert_eq!(suggestion("1.0.0", &tagged, "").as_deref(), Some("2.9.0"));
    assert_eq!(
        suggestion("3.0.0-beta.1", &data, "").as_deref(),
        Some("3.0.0-beta.2")
    );
    // NCU can downgrade across unrelated prerelease labels. Keep the
    // registered declaration if the replacement would have lower precedence.
    assert_eq!(suggestion("4.0.0-alpha.1", &data, ""), None);
    assert_eq!(suggestion("3.0.0-rc.1", &data, ""), None);
    let data = json!({"versions":{"1.0.1":null, "1.0.21":null, "1.0.4":null}});
    assert_eq!(suggestion("1.0.0", &data, "").as_deref(), Some("1.0.21"));
    assert_eq!(
        suggestion("1", &json!({"dist-tags":{"latest":"file:invalid"}}), ""),
        None
    );
}

#[test]
fn preferred_wildcard_counts_first_match_per_spec_and_breaks_ties_by_discovery() {
    assert_eq!(preferred(["1.0.0", "*"].into_iter()), "^");
    assert_eq!(preferred(["~1.0.0", "^2.0.0"].into_iter()), "~");
    assert_eq!(preferred(["1.x", "^2.0.0", "3.x"].into_iter()), ".x");
    let data = json!({"dist-tags":{"latest":"2.3.4"}});
    assert_eq!(suggestion("<1.0.0", &data, ".x").as_deref(), Some("2.x"));
    assert_eq!(
        suggestion(">=1.0.0 <2.0.0", &data, "~").as_deref(),
        Some("~2.3.4")
    );
}
