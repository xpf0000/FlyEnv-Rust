use super::*;

fn display(value: &Value) -> Result<String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        Value::Mapping(_) | Value::Sequence(_) => {
            serde_json::to_string(value).map_err(|e| Error::new("pubspec", e))
        }
        _ => Ok(String::new()),
    }
}

const GROUPS: [(&str, bool); 2] = [("dependencies", false), ("dev_dependencies", true)];

pub(super) fn dependencies(yaml: &Value) -> Result<Vec<Dependency>> {
    let mut rows = Vec::new();
    for (group, is_dev) in GROUPS {
        if yaml[group].is_null() {
            continue;
        }
        let deps = yaml[group]
            .as_mapping()
            .ok_or_else(|| Error::new("pubspec", group))?;
        for (key, value) in deps {
            let name = key
                .as_str()
                .ok_or_else(|| Error::new("pubspec", "Invalid dependency key"))?;
            if name != "flutter" {
                rows.push(Dependency {
                    name: name.to_owned(),
                    version: display(value)?,
                    is_dev,
                });
            }
        }
    }
    Ok(rows)
}

fn sync_dependencies(yaml: &mut Value, rows: &[Dependency]) -> Result<()> {
    for (group, dev) in GROUPS {
        let mut deps = Mapping::new();
        if let Some(flutter) = yaml[group].get("flutter") {
            deps.insert("flutter".into(), flutter.clone());
        }
        for row in rows.iter().filter(|d| d.is_dev == dev) {
            let name = row.name.trim();
            if name.is_empty() || name == "flutter" {
                continue;
            }
            let version = row.version.trim();
            let value = match yaml[group].get(name) {
                Some(old) if display(old)?.trim() == version => old.clone(),
                _ if version.starts_with(['{', '[']) => serde_json::from_str::<Value>(version)
                    .map_err(|e| Error::new("pubspec", format!("{name}: {e}")))?,
                _ if version.is_empty() => "any".into(),
                _ => version.into(),
            };
            deps.insert(name.into(), value);
        }
        if !deps.is_empty() || yaml.get(group).is_some() {
            yaml[group] = Value::Mapping(deps);
        }
    }
    Ok(())
}

fn relative(dir: &Path, path: &Path) -> Result<String> {
    let base = dir
        .ancestors()
        .find(|p| path.starts_with(p))
        .ok_or_else(|| Error::new("path", path.display()))?;
    let mut rel = PathBuf::new();
    for _ in dir.components().skip(base.components().count()) {
        rel.push("..");
    }
    rel.push(path.strip_prefix(base).map_err(|e| Error::new("path", e))?);
    Ok(rel.to_string_lossy().into_owned())
}

fn icons(dir: &Path, inputs: &PlatformFiles, yaml: &mut Value, result: &mut Applied) -> Result<()> {
    let mut cfg = json!({});
    for (platform, raw) in inputs.entries() {
        if raw.is_empty() {
            continue;
        }
        if platform == "linux" {
            result.warnings.push("Linux icon auto-generation is limited; launcher config was not applied for linux specifically".into());
            continue;
        }
        let path = match source(dir, raw).and_then(|p| relative(dir, &p)) {
            Ok(p) => p,
            Err(e) => {
                result.warnings.push(format!("Icon {platform}: {e}"));
                continue;
            }
        };
        match platform {
            "android" | "ios" => {
                cfg[platform] = json!(true);
                cfg[format!("image_path_{platform}")] = json!(path);
            }
            "web" => {
                cfg[platform] = json!({"generate":true,"image_path":path,"background_color":"#ffffff","theme_color":"#ffffff"})
            }
            "windows" => cfg[platform] = json!({"generate":true,"image_path":path,"icon_size":48}),
            _ => cfg[platform] = json!({"generate":true,"image_path":path}),
        }
        result.has_icon_config = true;
    }
    if result.has_icon_config {
        let dep = &mut yaml["dev_dependencies"]["flutter_launcher_icons"];
        if !dep.is_mapping() {
            *dep = "^0.14.4".into();
        }
        yaml["flutter_launcher_icons"] =
            serde_yaml_ng::to_value(cfg).map_err(|e| Error::new("pubspec", e))?;
        result.logs.push("App icon configuration added".into());
    }
    Ok(())
}

pub(super) fn save(
    dir: &Path,
    snapshot: &Snapshot,
    settings: &Settings,
    result: &mut Applied,
) -> Result<String> {
    let mut yaml = snapshot.yaml.clone();
    let fallback = yaml["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("my_app");
    let raw = settings.project_name.trim();
    let name = native::sanitize(if raw.is_empty() { fallback } else { raw });
    yaml["name"] = Value::String(name.clone());
    let old = dependencies(&snapshot.yaml)?;
    sync_dependencies(&mut yaml, &settings.dependencies)?;
    icons(dir, &settings.app_icons, &mut yaml, result)?;
    result.requires_pub_get =
        result.has_icon_config || !old.is_empty() || !settings.dependencies.is_empty();
    if yaml != snapshot.yaml {
        let next = serde_yaml_ng::to_string(&yaml).map_err(|e| Error::new("pubspec", e))?;
        let file = &snapshot.files[Path::new(PUBSPEC)];
        save_private_config(&file.path, dir, &next, &file.revision)?;
    }
    result.logs.push(format!("Project name set to {name}"));
    result.logs.push(format!(
        "Dependencies synced: {}",
        settings.dependencies.len()
    ));
    Ok(name)
}
