use serde_json::{Value, json};
use std::{collections::BTreeMap, fs};

pub(super) fn samples(
    common: &mut BTreeMap<&'static str, Value>,
    call: &impl Fn(&str, Value) -> Value,
) {
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("user.json");
    fs::write(&path, json!({"setup": {
        "lang": "zh-Hant", "theme": "dark", "appFont": 8, "codeFont": "Menlo", "trayMenuBarStyle": "classic",
        "editorConfig": {"theme":"hc-dark","fontSize":0,"lineHeight":1.5},
            "redis": {"dirs": []},
            "common": {"showItem": {"nginx": false, "redis": true, "Nginx": false}}
    }}).to_string()).unwrap();
    call(
        "settings.setVisibility",
        json!({"modules":["redis"], "visible":false}),
    );
    let args = json!({"path":path,"modules":["nginx","redis"]});
    let preview = call("settings.previewLegacyPreferences", args.clone());
    let cancelled = json!({"token":preview["token"]});
    assert_eq!(
        call("settings.cancelLegacyPreferences", cancelled.clone()),
        true
    );
    let accepted = call("settings.previewLegacyPreferences", args.clone());
    let applied = call(
        "settings.applyLegacyPreferences",
        json!({"token":accepted["token"]}),
    );
    common.insert("LegacyPreferenceSource", json!([args]));
    common.insert("LegacyPreferenceApproval", json!([cancelled]));
    common.insert("LegacyPreferenceWarning", preview["warnings"].clone());
    common.insert("LegacyPreferenceChange", preview["appearance"].clone());
    common.insert("LegacyPreferencePreview", json!([preview]));
    common.insert("LegacyPreferenceCommit", json!([applied]));

    let directory = source.path().join("scan directory");
    fs::create_dir(&directory).unwrap();
    fs::write(
        &path,
        json!({
            "setup":{"nginx":{"dirs":[directory]}},
            "server":{"nginx":{"current":{
                "version":"1.2.3","bin":directory.join("bin/nginx"),"path": directory
            }}}
        })
        .to_string(),
    )
    .unwrap();
    let args = json!({"preferences":path});
    let preview = call("settings.previewLegacyVersions", args.clone());
    let applied = call(
        "settings.applyLegacyVersions",
        json!({"token":preview["token"]}),
    );
    common.insert("LegacyVersionSources", json!([args]));
    common.insert(
        "LegacyVersionIdentity",
        json!([preview["modules"][0]["selection"]]),
    );
    common.insert("LegacyVersionCandidate", preview["modules"].clone());
    common.insert("LegacyVersionPreview", json!([preview]));
    common.insert("LegacyVersionOutcome", applied["modules"].clone());
    common.insert("LegacyVersionCommit", json!([applied]));
}
