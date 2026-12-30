//! Defaults for a view of an existing ProjectItem. The Save DTO and the
//! original JSON kept by Snapshot have a separate, deliberately strict role.
use super::{LanguageProject, ProjectPortInputs};
use crate::files;
use flyenv_shared::{Error, Result};
use serde_json::Value;

pub(super) fn identify(rows: &mut [Value], module: &str) -> Result<()> {
    for (index, row) in rows.iter_mut().enumerate() {
        // Only assign an identity to an identifiable original record.
        // A fresh random ID for each read would invalidate the next action.
        if row["typeFlag"].as_str() == Some(module)
            && (row.get("id").is_none() || row["id"].as_str() == Some(""))
        {
            let encoded = serde_json::to_vec(&row).map_err(|e| Error::new("projects", e))?;
            let digest = files::config_revision(&encoded);
            row["id"] = Value::String(format!("legacy-{index}-{digest}"));
        }
    }
    Ok(())
}

pub(super) fn defaults(row: &mut Value, module: &str) {
    if let Some(fields) = row.as_object_mut() {
        // An unmarked partial Native record may be damaged. Retain the
        // invalid-port warning for it, as well as for any explicit bad value.
        if fields.get("typeFlag").and_then(Value::as_str) == Some(module) {
            fields.entry("projectPort").or_insert(Value::from(3000));
        }
        for key in [
            "comment",
            "binBin",
            "binVersion",
            "binPath",
            "runCommand",
            "runFile",
            "pidPath",
            "envVar",
            "envFile",
        ] {
            fields
                .entry(key)
                .or_insert_with(|| Value::String(String::new()));
        }
        for key in ["configPath", "logPath"] {
            fields
                .entry(key)
                .or_insert_with(|| Value::Array(Vec::new()));
        }
        for key in ["isService", "isSudo"] {
            fields.entry(key).or_insert(Value::Bool(false));
        }
        fields
            .entry("commandType")
            .or_insert_with(|| Value::from("command"));
        fields
            .entry("envVarType")
            .or_insert_with(|| Value::from("none"));
    }
}

pub(super) fn view(
    mut row: Value,
    module: Option<&str>,
) -> Result<(LanguageProject, Option<ProjectPortInputs>)> {
    if let Some(module) = module {
        defaults(&mut row, module);
    }
    LanguageProject::from_stored(row)
}
