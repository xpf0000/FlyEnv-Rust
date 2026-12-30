use super::*;
use std::collections::BTreeSet;

// Only aliases used by the original Unix scanners. This converts a saved
// identity, never a grant, an executable probe or a new service selection.
fn executable(flag: &str, path: &str) -> String {
    let bin = Path::new(path);
    if !cfg!(unix) || !bin.is_absolute() {
        return path.into();
    }
    let name = match (flag, bin.file_name().and_then(|s| s.to_str())) {
        ("golang", _) => {
            return flyenv_golang::original_executable(bin)
                .to_string_lossy()
                .into_owned();
        }
        ("mysql", Some("mysqld_safe")) => "mysqld",
        ("mariadb", Some("mariadbd-safe" | "mysqld_safe")) => "mariadbd",
        _ => return path.into(),
    };
    bin.with_file_name(name).to_string_lossy().into_owned()
}

// StartupGroupRuntime matched the installation by versionPath. Only groups
// need this mapping. Tomcat selections and notes use the exact launcher.
fn group_executable(flag: &str, path: &str) -> String {
    let bin = Path::new(path);
    if flag == "tomcat" && bin.is_absolute() && flyenv_tomcat::is_legacy_launcher(bin) {
        return bin
            .with_file_name("catalina.sh")
            .to_string_lossy()
            .into_owned();
    }
    executable(flag, path)
}

#[cfg(windows)]
fn project_paths(row: &mut serde_json::Map<String, Value>, keys: &[&str]) {
    for name in keys {
        if let Some(Value::String(path)) = row.get_mut(*name)
            && let Some(native) = flyenv_platform::discovery::windows::stored_path(path)
        {
            *path = native;
        }
    }
}

impl Targets<'_> {
    pub(super) fn projects(&self, flag: &str, data: &Value) -> Result<Outcome> {
        let mut rows = data.as_array().ok_or_else(invalid)?.clone();
        let mut ids = BTreeSet::new();
        for row in &mut rows {
            let fields = row.as_object_mut().ok_or_else(invalid)?;
            if let Some(id) = fields.get("id").and_then(Value::as_str)
                && !id.is_empty()
                && !ids.insert(id.to_owned())
            {
                return Err(invalid());
            }
            #[cfg(windows)]
            project_paths(fields, &["path", "binBin", "binPath"]);
            if !fields
                .get("path")
                .and_then(Value::as_str)
                .is_some_and(|p| Path::new(p).is_absolute())
            {
                return Err(invalid());
            }
            // Project.ts overrides typeFlag from the owning key. The native
            // reader also uses that flag to recognize records predating IDs.
            fields.insert("typeFlag".into(), Value::from(flag));
            if let Some(Value::String(bin)) = fields.get_mut("binBin") {
                *bin = executable(flag, bin);
            }
            for key in ["configPath", "logPath"] {
                if let Some(items) = fields.get_mut(key).and_then(Value::as_array_mut) {
                    for item in items {
                        if let Some(file) = item.as_object_mut() {
                            #[cfg(windows)]
                            project_paths(file, &["path"]);
                            file.remove("selectedForProject");
                            file.remove("selection");
                        }
                    }
                }
            }
        }
        flyenv_core::language_projects::prepare_desktop_projects(flag, &mut rows)?;
        writer::module(self.root, flag, "projects.json", &Value::Array(rows))
    }

    pub(super) fn groups(&self, data: &Value) -> Result<Outcome> {
        let mut out = data.clone();
        let mut ids = BTreeSet::new();
        for group in out
            .get_mut("groups")
            .and_then(Value::as_array_mut)
            .ok_or_else(invalid)?
        {
            let id = group["id"]
                .as_str()
                .filter(|v| !v.is_empty())
                .ok_or_else(invalid)?;
            if !ids.insert(id.to_owned())
                || !group["name"].is_string()
                || !group["createdAt"].is_u64()
                || !group["updatedAt"].is_u64()
            {
                return Err(invalid());
            }
            for item in group
                .get_mut("items")
                .and_then(Value::as_array_mut)
                .ok_or_else(invalid)?
            {
                let names: &[&str] = match item["type"].as_str() {
                    Some("service-version") => {
                        &["type", "id", "module", "versionBin", "versionPath"]
                    }
                    Some("language-project") => {
                        &["type", "id", "module", "projectId", "projectPath"]
                    }
                    _ => return Err(invalid()),
                };
                if names.iter().any(|k| !item[*k].is_string()) {
                    return Err(invalid());
                }
                *item = fields(item, names)?;
                #[cfg(windows)]
                project_paths(
                    item.as_object_mut().ok_or_else(invalid)?,
                    &["projectPath", "versionBin", "versionPath"],
                );
                if let (Some(module), Some(bin)) =
                    (item["module"].as_str(), item["versionBin"].as_str())
                {
                    item["versionBin"] = json!(group_executable(module, bin));
                }
            }
        }
        flyenv_startup_group::validate_desktop_groups(&out)?;
        writer::module(
            self.root,
            "startup-group",
            "flyenv-startup-groups.json",
            &out,
        )
    }

    pub(super) fn notes(
        &self,
        source: &str,
        data: &Value,
        progress: &mut Progress<'_>,
    ) -> Result<Outcome> {
        let mut modules = BTreeMap::<String, serde_json::Map<String, Value>>::new();
        let mut deferred = serde_json::Map::new();
        for (key, note) in data.as_object().ok_or_else(invalid)? {
            let Ok([flag, version, mut bin, path]) = serde_json::from_str::<[String; 4]>(key)
            else {
                deferred.insert(key.clone(), note.clone());
                continue;
            };
            if !self.registered(&flag, "installations")
                || matches!(flag.as_str(), "php" | "php-fpm")
                || (flag == "tomcat" && flyenv_tomcat::is_legacy_launcher(Path::new(&bin)))
                || !note.is_string()
                || !Path::new(&bin).is_absolute()
                || !Path::new(&path).is_absolute()
            {
                deferred.insert(key.clone(), note.clone());
                continue;
            }
            bin = executable(&flag, &bin);
            let identity = json!([flag, version, bin, path]).to_string();
            modules
                .entry(flag)
                .or_default()
                .insert(identity, note.clone());
        }
        let mut imported = false;
        let mut failed = false;
        for (flag, notes) in modules {
            let step = progress.step(&format!("{source}/{flag}"), || {
                self.module_notes(&flag, notes)
            })?;
            imported |= step == Outcome::Imported;
            failed |= step == Outcome::Failed;
        }
        if failed {
            return Ok(Outcome::Failed);
        }
        if !deferred.is_empty() {
            return self.preserve(source, &Value::Object(deferred));
        }
        Ok(if imported {
            Outcome::Imported
        } else {
            Outcome::Existing
        })
    }

    fn module_notes(&self, flag: &str, notes: serde_json::Map<String, Value>) -> Result<Outcome> {
        let name = if flag == "nginx" {
            "nginx-preferences.json"
        } else {
            "preferences.json"
        };
        let owner = if flag == "nginx" {
            None
        } else {
            Some(ManagedDirectory::open(self.root, flag)?)
        };
        let target = owner.as_ref().map_or(self.root, |x| x.path.as_path());
        if let Some((mut saved, revision)) = writer::read(target, name)? {
            let existing = saved
                .get_mut("notes")
                .and_then(Value::as_object_mut)
                .ok_or_else(invalid)?;
            let mut changed = false;
            for (identity, text) in notes {
                let parts: [String; 4] = serde_json::from_str(&identity).map_err(|_| invalid())?;
                if !existing.contains_key(&identity) && !existing.contains_key(&parts[2]) {
                    existing.insert(identity, text);
                    changed = true;
                }
            }
            if !changed {
                return Ok(Outcome::Existing);
            }
            writer::update(target, name, &saved, &revision)?;
            Ok(Outcome::Imported)
        } else {
            writer::create(
                target,
                name,
                &json!({"dirs":[],"selected":"","notes":notes}),
            )
        }
    }
}
