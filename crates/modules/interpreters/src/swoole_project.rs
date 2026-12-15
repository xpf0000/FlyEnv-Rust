use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InspectProject {
    path: PathBuf,
    script: PathBuf,
}

#[derive(Serialize)]
pub(super) struct ProjectMarkers {
    preset: &'static str,
    files: Vec<PathBuf>,
}

pub(super) fn inspect(request: InspectProject) -> Result<ProjectMarkers> {
    if !request.path.is_absolute() {
        return Err(Error::new("path", "Choose an absolute project directory"));
    }
    let root = request.path.canonicalize()?;
    let exists = |relative: &Path| {
        root.join(relative)
            .canonicalize()
            .is_ok_and(|path| path.starts_with(&root) && path.is_file())
    };
    let preset = [
        ("bin/hyperf.php", "hyperf"),
        ("artisan", "laravel-octane"),
        ("easyswoole", "easyswoole"),
        ("server.php", "native"),
    ]
    .into_iter()
    .find_map(|(marker, preset)| exists(Path::new(marker)).then_some(preset))
    .unwrap_or("");
    let script = request
        .script
        .strip_prefix(&request.path)
        .unwrap_or(&request.script);
    let files = [
        Path::new("config/autoload/server.php"),
        Path::new("config/routes.php"),
        Path::new("config/octane.php"),
        Path::new("dev.php"),
        Path::new("produce.php"),
        script,
    ]
    .into_iter()
    .filter(|path| exists(path))
    .map(Path::to_owned)
    .collect();
    Ok(ProjectMarkers { preset, files })
}

pub(super) fn defaults(
    bin: &Path,
    vars: &mut std::collections::BTreeMap<String, String>,
) -> Result<()> {
    let root = bin
        .parent()
        .ok_or_else(|| Error::new("path", bin.display()))?;
    let cert = root.join("cacert.pem");
    for (name, value, present) in [
        ("PHPRC", root, root.join("php.ini").is_file()),
        ("CURL_CA_BUNDLE", cert.as_path(), cert.is_file()),
        ("SSL_CERT_FILE", cert.as_path(), cert.is_file()),
    ] {
        if present && vars.get(name).is_none_or(String::is_empty) {
            vars.insert(name.to_owned(), value.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

pub(super) fn prepare(row: &mut serde_json::Value) {
    prepare_stored(row);
}

fn prepare_stored(row: &mut serde_json::Value) -> bool {
    let Some(path) = row["path"].as_str().filter(|value| !value.is_empty()) else {
        return false;
    };
    let original = row["runCommand"].as_str().unwrap_or_default();
    let preset = row["launchPreset"]
        .as_str()
        .or_else(|| row["swooleCliPreset"].as_str())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            if original.contains("bin/hyperf.php") {
                "hyperf"
            } else if original.contains("easyswoole") {
                "easyswoole"
            } else if original.contains("octane:start") {
                "laravel-octane"
            } else if original.contains("swoole-cli") {
                "php-script"
            } else {
                "native"
            }
        })
        .to_owned();
    let script = row["launchScript"]
        .as_str()
        .or_else(|| row["swooleCliScriptPath"].as_str())
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("{}/server.php", path.trim_end_matches('/')));
    let port = row["projectPort"]
        .as_f64()
        .filter(|port| (1.0..=65535.0).contains(port) && port.fract() == 0.0)
        .map(|port| port as u32)
        .unwrap_or(3000);
    let command = match preset.as_str() {
        "hyperf" => "swoole-cli bin/hyperf.php start".to_owned(),
        "easyswoole" => "swoole-cli easyswoole server start".to_owned(),
        "laravel-octane" => format!(
            "swoole-cli artisan octane:start --server=swoole --host=127.0.0.1 --port={port}"
        ),
        "native" | "php-script" => {
            let prefix = format!("{}/", path.trim_end_matches('/'));
            let relative = script.strip_prefix(&prefix).unwrap_or(&script);
            let literal = if relative
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_./:@%+=,-".contains(&byte))
            {
                relative.to_owned()
            } else {
                let escaped = relative
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('$', "\\$")
                    .replace('`', "\\`");
                format!("\"{escaped}\"")
            };
            if preset == "native" {
                format!("swoole-cli {literal} {port}")
            } else {
                format!("swoole-cli {literal}")
            }
        }
        "custom" => original.to_owned(),
        _ => return false,
    };
    let changed = row["launchPreset"] != preset
        || row["launchScript"] != script
        || row["runCommand"] != command
        || row["commandType"] != "command"
        || row.get("swooleCliPreset").is_some()
        || row.get("swooleCliScriptPath").is_some();
    if changed {
        let fields = row
            .as_object_mut()
            .expect("path belongs to a project object");
        fields.remove("swooleCliPreset");
        fields.remove("swooleCliScriptPath");
        row["launchPreset"] = preset.into();
        row["launchScript"] = script.into();
        row["commandType"] = "command".into();
        row["runCommand"] = command.into();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn startup_migration_is_idempotent_and_preserves_custom_and_unknown_fields() {
        let mut row = json!({"path":"/tmp/应用", "runCommand":"stale", "projectPort":3456.0,
            "swooleCliPreset":"native","swooleCliScriptPath":"/tmp/应用/入口 $x.php", "other":true});
        assert!(prepare_stored(&mut row));
        assert_eq!(row["runCommand"], r#"swoole-cli "入口 \$x.php" 3456"#);
        assert_eq!(row["other"], true);
        assert!(!prepare_stored(&mut row));
        let mut custom = json!({"path":"/tmp/x", "swooleCliPreset":"custom", "runCommand":"swoole-cli bin/hyperf.php start --custom"});
        assert!(prepare_stored(&mut custom));
        assert_eq!(
            custom["runCommand"],
            "swoole-cli bin/hyperf.php start --custom"
        );
        let mut inferred = json!({"path":"/tmp/x","runCommand":"swoole-cli bin/hyperf.php start"});
        assert!(prepare_stored(&mut inferred));
        assert_eq!(inferred["launchPreset"], "hyperf");
    }
}
