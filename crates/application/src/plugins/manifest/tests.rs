use super::super::disk::Anchor;
use super::*;
use serde_json::json;

fn capability() -> Value {
    json!({"audit":"metadata-volatile","tools":[{
        "name":"sample_read","method":"read","description":"Read a sample",
        "readOnly":true,"risky":false,
        "inputSchema":{"type":"object","properties":{},"additionalProperties":false}
    }]})
}

#[test]
fn api_one_stays_supported_and_only_dedicated_forks_can_declare_tools() -> Result<()> {
    let temp = tempfile::tempdir()?;
    std::fs::write(temp.path().join("entry.js"), "fixture")?;
    let anchor = Anchor::new(temp.path());
    let parse = |candidate: &Value| {
        anchor.inspect(|scope| {
            Manifest::parse(&candidate.to_string(), scope, Path::new(""))?;
            Ok(())
        })
    };
    let mut manifest = json!({"apiVersion":1,"id":"sample","name":"Sample","version":"1.0.0","module":{"typeFlag":"sample"},"entry":{"fork":"entry.js"}});
    parse(&manifest)?;
    for key in ["runtime", "mcp"] {
        let mut invalid = manifest.clone();
        invalid[key] = Value::Null;
        assert!(parse(&invalid).is_err());
    }
    manifest["mcp"] = capability();
    assert!(parse(&manifest).is_err());
    manifest["apiVersion"] = json!(2);
    assert!(parse(&manifest).is_err());
    manifest["runtime"] = json!({"mode":"dedicated","dataAccess":"exclusive"});
    parse(&manifest)?;
    manifest["mcp"]["tools"][0]["inputSchema"]["properties"]["value"] =
        json!({"$ref":"#/$defs/missing"});
    assert!(parse(&manifest).is_err());
    manifest["mcp"] = capability();
    manifest["entry"] = json!({"render":"entry.js"});
    assert!(parse(&manifest).is_err());
    Ok(())
}

#[test]
fn rejects_worker_lifecycle_methods_invalid_metadata_and_duplicate_tools() {
    let check = |value| serde_json::from_value::<Mcp>(value).is_ok_and(|m| m.validate().is_ok());
    for method in [
        "initialize",
        "init",
        "constructor",
        "close",
        "prototype",
        "__proto__",
        "1bad",
    ] {
        let mut candidate = capability();
        candidate["tools"][0]["method"] = json!(method);
        assert!(!check(candidate), "{method}");
    }
    for (key, value) in [
        ("name", json!("list_services")),
        ("readOnly", json!("true")),
        ("risky", Value::Null),
        ("descriptionI18n", Value::Null),
        ("descriptionI18n", json!({"zh":" "})),
        ("description", json!("😀".repeat(2049))),
    ] {
        let mut candidate = capability();
        candidate["tools"][0][key] = value;
        assert!(!check(candidate), "{key}");
    }
    let mut duplicates = capability();
    let row = duplicates["tools"][0].clone();
    duplicates["tools"].as_array_mut().unwrap().push(row);
    assert!(!check(duplicates));
}

#[test]
fn schema_compiles_patterns_and_checks_nested_keywords() -> Result<()> {
    schema::validate(
        &json!({"type":"object","patternProperties":{"^\\p{L}+$":{"type":"string","pattern":"^你好"}}}),
    )?;
    for invalid in [
        json!({"pattern":"["}),
        json!({"patternProperties":{"(":{"type":"string"}}}),
        json!({"format":42}),
        json!({"contains":3}),
        json!({"uniqueItems":"true"}),
        json!({"enum":[]}),
        json!({"required":"id"}),
        json!({"minLength":9007199254740992u64}),
        json!({"prefixItems":[]}),
        json!({"propertyNames":{"pattern":"*"}}),
        json!({"dependencies":{"foo":{"$ref":"https://example.invalid/schema"}}}),
    ] {
        assert!(
            schema::validate(&json!({"type":"object","properties":{"v":invalid}})).is_err(),
            "{invalid}"
        );
    }
    Ok(())
}

#[test]
fn local_pointers_support_escaped_names_and_recursive_children() -> Result<()> {
    let schema = json!({
        "type":"object","properties":{"node":{"$ref":"#/$defs/a~1b~0c%20d"}},
        "$defs":{"a/b~c d":{"type":"object","properties":{
            "child":{"$ref":"#/$defs/a%2Fb~0c%20d"},
            "list":{"type":"array","items":{"$ref":"#/allOf/0"}}
        }}},
        "allOf":[true]
    });
    schema::validate(&schema)?;
    for invalid in [
        json!({"type":"object","$ref":"#/$defs/absent"}),
        json!({"type":"object","$ref":"#/type"}),
        json!({"type":"object","$ref":"#/bad%xx"}),
        json!({"type":"object","$ref":"#/alias","alias":{"$ref":"#/alias"}}),
        json!({"type":"object","$ref":"#/x","x":{"allOf":[{"$ref":"#/x"}]}}),
        json!({"type":"object","$ref":"#/other","other":{"$ref":"https://example.invalid"}}),
    ] {
        assert!(schema::validate(&invalid).is_err(), "{invalid}")
    }
    Ok(())
}

#[test]
fn size_is_in_utf8_bytes_and_depth_counts_schema_nodes() -> Result<()> {
    let mut root = json!({"type":"object"});
    for _ in 0..32 {
        root = json!({"type":"object","properties":{"item":root}})
    }
    schema::validate(&root)?;
    assert!(schema::validate(&json!({"type":"object","properties":{"item":root}})).is_err());
    let mut text = json!({"type":"object","description":""});
    let budget = 64 * 1024 - text.to_string().len();
    text["description"] = json!("x".repeat(budget));
    schema::validate(&text)?;
    text["description"] = json!("界".repeat(budget / 3 + 1));
    assert!(schema::validate(&text).is_err());
    Ok(())
}
