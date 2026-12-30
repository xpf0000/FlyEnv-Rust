use flyenv_core::{files, language_projects::LanguageProjects};
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

const CANDIDATES: [&str; 5] = [".rr.yaml", ".rr.yml", "rr.yaml", "rr.yml", "rr.json"];
const MISSING: &str = "missing";

// project.ts deliberately only recognizes YAML address lines, even when the
// discovery candidate was rr.json. Preserve indentation, quotes and comments.
static ADDRESS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"(?mR)^[ \t]*address:[ \t]*["']?(?:[^\s:"']*:)?([0-9]+)["']?(?:[ \t]+#.*)?[ \t]*$"#,
    )
    .ok()
});
static COMMAND: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?mR)^[ \t]*command:[ \t]*(.+)$").ok());

fn quoted(value: &str) -> String {
    if value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"_./:@%+=,-".contains(&c))
    {
        return value.to_owned();
    }
    let mut out = String::from("\"");
    for c in value.chars() {
        if matches!(c, '"' | '\\' | '$' | '`') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

fn primary(row: &Value, preset: &str) -> Option<String> {
    let configs = row["configPath"].as_array().map_or(&[][..], Vec::as_slice);
    row["launchScript"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| configs.iter().find(|entry| entry["name"] == "RoadRunner")?["path"].as_str())
        .or_else(|| {
            configs
                .iter()
                .filter_map(|entry| entry["path"].as_str())
                .find(|path| CANDIDATES.iter().any(|name| path.ends_with(name)))
        })
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            if matches!(preset, "custom" | "laravel-octane") {
                return None;
            }
            Some(format!(
                "{}/.rr.yaml",
                row["path"].as_str()?.trim_end_matches('/')
            ))
        })
}

// Legacy rows are prepared in the snapshot only. Preserve user overrides and
// extension data, including private metadata attached to existing file entries.
pub(super) fn prepare(row: &mut Value) {
    let Some(fields) = row.as_object_mut() else {
        return;
    };
    for (old, new) in [
        ("roadRunnerPreset", "launchPreset"),
        ("roadRunnerConfigPath", "launchScript"),
        ("roadRunnerConfigManaged", "launchManaged"),
        ("roadRunnerPHPBin", "launchPhpBin"),
        ("roadRunnerPHPVersion", "launchPhpVersion"),
    ] {
        if let Some(value) = fields.remove(old) {
            fields.entry(new).or_insert(value);
        }
    }
    fields.remove("launchRevision");
    let Some(path) = row["path"].as_str().filter(|path| !path.is_empty()) else {
        return;
    };
    let command = row["runCommand"].as_str().unwrap_or_default();
    let preset = row["launchPreset"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if command.contains("octane:start") {
                "laravel-octane"
            } else if command.contains("rr serve") {
                "existing"
            } else {
                "php-worker"
            }
        })
        .to_owned();
    let config = primary(row, &preset);
    if command.is_empty() {
        let file = config.as_deref().unwrap_or(".rr.yaml");
        let prefix = format!("{}/", path.trim_end_matches('/'));
        row["runCommand"] = format!(
            "rr serve -c {} -w .",
            quoted(file.strip_prefix(&prefix).unwrap_or(file))
        )
        .into();
        row["commandType"] = "command".into();
    }
    row["launchPreset"] = preset.into();
    if let Some(file) = config {
        if row["configPath"].is_null() {
            row["configPath"] = json!([]);
        }
        if let Some(list) = row["configPath"].as_array_mut()
            && !list.iter().any(|entry| entry["path"] == file)
        {
            list.insert(0, json!({"name":"RoadRunner","path":file}));
        }
        row["launchScript"] = file.into();
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InspectProject {
    path: PathBuf,
    script: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ConfigChange {
    path: PathBuf,
    script: PathBuf,
    preset: String,
    managed: bool,
    php_bin: String,
    port: u16,
    revision: String,
}

#[derive(Serialize)]
pub(super) struct ConfigState {
    path: PathBuf,
    port: u32,
    revision: String,
}

struct Target {
    root: PathBuf,
    path: PathBuf,
    doc: Option<(ConfigFile, String)>,
}

impl Target {
    fn open(projects: &LanguageProjects, directory: &Path, script: &Path) -> Result<Self> {
        if !directory.is_absolute() || !directory.is_dir() {
            return Err(Error::new("path", "Choose an absolute project directory"));
        }
        let root = directory.canonicalize()?;
        let mut path = root.join(".rr.yaml");
        if script.as_os_str().is_empty() {
            for name in CANDIDATES {
                let candidate = root.join(name);
                if candidate.is_symlink() || candidate.try_exists()? {
                    path = candidate;
                    break;
                }
            }
        } else {
            path = root.join(script.strip_prefix(directory).unwrap_or(script));
        }
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing config directory"))?;
        if !parent.starts_with(&root)
            || path.components().any(|c| matches!(c, Component::ParentDir))
            || parent.canonicalize()? != parent
            || path.is_symlink()
        {
            return Err(Error::new(
                "ownership",
                "Choose a project-local RoadRunner config",
            ));
        }
        projects.permit_user_file(&path, true)?;
        let doc = if path.try_exists()? {
            files::checked_private_file(&path, &root)?;
            let id = files::file_id(&path.metadata()?)?;
            let doc = files::read_config(&path, &root)?;
            if files::file_id(&path.metadata()?)? != id {
                return Err(conflict());
            }
            Some((doc, id))
        } else {
            None
        };
        Ok(Self { root, path, doc })
    }

    fn state(&self) -> ConfigState {
        let (port, revision) = match &self.doc {
            Some((doc, id)) => {
                let port = ADDRESS
                    .as_ref()
                    .and_then(|re| re.captures(&doc.text))
                    .and_then(|c| c[1].parse().ok())
                    .unwrap_or(0);
                (port, format!("{id}:{}", doc.revision))
            }
            None => (0, MISSING.into()),
        };
        ConfigState {
            path: self.path.clone(),
            port,
            revision,
        }
    }
}

fn conflict() -> Error {
    Error::new(
        "conflict",
        "RoadRunner configuration changed. Reload before saving",
    )
}

pub(super) fn inspect(projects: &LanguageProjects, query: InspectProject) -> Result<ConfigState> {
    Ok(Target::open(projects, &query.path, &query.script)?.state())
}

fn worker_command(bin: &str) -> Result<String> {
    if bin.contains(['\r', '\n', '\0']) {
        return Err(Error::new("argument", "Invalid PHP path"));
    }
    let php = if bin.is_empty() {
        "php".to_owned()
    } else {
        quoted(bin)
    };
    Ok(format!(
        "'{} -d display_startup_errors=0 -d display_errors=stderr worker.php'",
        php.replace('\'', "''")
    ))
}

fn template(change: &ConfigChange) -> Result<Option<String>> {
    let port = change.port;
    Ok(Some(match change.preset.as_str() {
        "fileserver" => format!(
            r#"version: "3"

fileserver:
  address: 127.0.0.1:{port}
  calculate_etag: true
  weak: false
  stream_request_body: true
  serve:
    - prefix: "/"
      root: "."
      compress: false
      cache_duration: 10
      max_age: 10
      bytes_range: true
"#
        ),
        "php-worker" => format!(
            r#"version: "3"

server:
  command: {}
  relay: pipes

http:
  address: 127.0.0.1:{port}
  pool:
    num_workers: 2
    max_jobs: 64
"#,
            worker_command(&change.php_bin)?
        ),
        _ => return Ok(None),
    }))
}

fn apply(projects: &LanguageProjects, change: ConfigChange, full: bool) -> Result<ConfigState> {
    if change.port == 0 || change.script.as_os_str().is_empty() {
        return Err(Error::new(
            "argument",
            "Choose a RoadRunner configuration and a valid port",
        ));
    }
    let target = Target::open(projects, &change.path, &change.script)?;
    let state = target.state();
    if full && state.revision != change.revision {
        return Err(conflict());
    }
    if let Some((doc, id)) = &target.doc {
        let mut text = doc.text.clone();
        if let Some(port) = ADDRESS
            .as_ref()
            .ok_or_else(conflict)?
            .captures(&text)
            .and_then(|c| c.get(1))
        {
            text.replace_range(port.range(), &change.port.to_string());
        }
        if full
            && change.preset == "php-worker"
            && change.managed
            && let Some(command) = COMMAND
                .as_ref()
                .ok_or_else(conflict)?
                .captures(&text)
                .and_then(|c| c.get(1))
        {
            text.replace_range(command.range(), &worker_command(&change.php_bin)?);
        }
        if text == doc.text {
            return Ok(state);
        }
        files::save_private_config_bound(&target.path, &target.root, &text, &doc.revision, id)?;
    } else if full && let Some(text) = template(&change)? {
        let parent = target
            .path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing config directory"))?;
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        if parent.canonicalize()? != parent {
            return Err(conflict());
        }
        staged
            .persist_noclobber(&target.path)
            .map_err(|e| e.error)?;
    } else {
        return Ok(state);
    }
    Ok(Target::open(projects, &target.root, &target.path)?.state())
}

pub(super) fn create(projects: &LanguageProjects, change: ConfigChange) -> Result<ConfigState> {
    if !matches!(
        change.preset.as_str(),
        "php-worker" | "fileserver" | "existing"
    ) {
        return Err(Error::new("argument", "Choose a configuration preset"));
    }
    apply(projects, change, true)
}

pub(super) fn save(
    projects: &LanguageProjects,
    row: &Value,
    full_edit: bool,
    revision: Option<&str>,
) -> Result<()> {
    let preset = row["launchPreset"].as_str().unwrap_or("existing");
    let Some(script) = primary(row, preset) else {
        return Ok(());
    };
    let path = row["path"]
        .as_str()
        .ok_or_else(|| Error::new("path", "Missing project directory"))?;
    let port = row["projectPort"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .unwrap_or(0);
    apply(
        projects,
        ConfigChange {
            path: path.into(),
            script: script.into(),
            preset: preset.into(),
            managed: row["launchManaged"].as_bool().unwrap_or(false),
            php_bin: row["launchPhpBin"].as_str().unwrap_or_default().to_owned(),
            port,
            revision: revision.unwrap_or_default().to_owned(),
        },
        full_edit && matches!(preset, "existing" | "php-worker" | "fileserver"),
    )?;
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use flyenv_shared::managed::ManagedDirectory;
    use std::{fs, os::unix::fs::symlink};

    fn fixture() -> (tempfile::TempDir, LanguageProjects, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap().join("demo");
        fs::create_dir(&root).unwrap();
        let projects = LanguageProjects::new(
            ManagedDirectory::open(&tmp.path().join("app"), "roadrunner").unwrap(),
        );
        (tmp, projects, root)
    }

    fn query(root: &Path) -> InspectProject {
        InspectProject {
            path: root.to_owned(),
            script: PathBuf::new(),
        }
    }

    #[test]
    fn legacy_fields_and_bindings_survive_repeated_reads() {
        let mut row = json!({"path":"/tmp/demo","runCommand":"rr serve -c alt.yaml -d",
            "configPath":[{"name":"RoadRunner","path":"/tmp/demo/alt.yaml","tag":true}],
            "roadRunnerPreset":"custom","roadRunnerConfigManaged":false,"roadRunnerPHPBin":"/PHP 8/php",
            "roadRunnerPHPVersion":"8.4.1","other":42});
        prepare(&mut row);
        assert_eq!(row["launchScript"], "/tmp/demo/alt.yaml");
        assert_eq!(row["launchPreset"], "custom");
        assert_eq!(row["launchManaged"], false);
        assert_eq!(row["launchPhpBin"], "/PHP 8/php");
        assert_eq!(row["launchPhpVersion"], "8.4.1");
        assert_eq!(row["configPath"][0]["tag"], true);
        assert_eq!(row["runCommand"], "rr serve -c alt.yaml -d");
        assert_eq!(row["other"], 42);
        let once = row.clone();
        prepare(&mut row);
        assert_eq!(once, row);
        let mut old = json!({"path":"/tmp/demo", "roadRunnerConfigPath":"/tmp/demo/a $x.yml"});
        prepare(&mut old);
        assert_eq!(old["runCommand"], r#"rr serve -c "a \$x.yml" -w ."#);
        assert_eq!(old["configPath"][0]["path"], "/tmp/demo/a $x.yml");
    }

    #[test]
    fn discovery_and_quick_edit_preserve_unrelated_config() {
        let (_tmp, projects, root) = fixture();
        fs::write(root.join("rr.json"), r#"{"address":1234}"#).unwrap();
        assert_eq!(inspect(&projects, query(&root)).unwrap().port, 0);
        let file = root.join(".rr.yml");
        let text = "  address: '127.0.0.1:8090' # HTTP\r\n  command: old\r\n  address: 9000\r\n";
        fs::write(&file, text).unwrap();
        let state = inspect(&projects, query(&root)).unwrap();
        assert_eq!(state.path, file);
        assert_eq!(state.port, 8090);
        let row = json!({"path":root,"launchScript":file,"launchPreset":"php-worker",
            "launchManaged":true,"launchPhpBin":"/PHP O'Neil/php","projectPort":8001});
        save(&projects, &row, false, None).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            text.replace("8090", "8001")
        );
        assert!(save(&projects, &row, true, Some(&state.revision)).is_err());
        let new = inspect(&projects, query(&root)).unwrap();
        save(&projects, &row, true, Some(&new.revision)).unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("O''Neil/php"));
        let current = inspect(&projects, query(&root)).unwrap();
        save(&projects, &row, true, Some(&current.revision)).unwrap();
        assert_eq!(
            inspect(&projects, query(&root)).unwrap().revision,
            current.revision
        );
        fs::rename(&file, root.join("backup")).unwrap();
        fs::copy(root.join("backup"), &file).unwrap();
        assert!(save(&projects, &row, true, Some(&current.revision)).is_err());
    }

    #[test]
    fn create_only_generates_explicit_templates_and_never_clobbers() {
        let (_tmp, projects, root) = fixture();
        let file = root.join(".rr.yaml");
        let state = inspect(&projects, query(&root)).unwrap();
        assert_eq!(state.revision, MISSING);
        let change = |preset: &str| ConfigChange {
            path: root.clone(),
            script: file.clone(),
            preset: preset.into(),
            managed: true,
            php_bin: String::new(),
            port: 38765,
            revision: MISSING.into(),
        };
        create(&projects, change("existing")).unwrap();
        assert!(!file.exists());
        let created = create(&projects, change("fileserver")).unwrap();
        assert_eq!(created.port, 38765);
        assert!(create(&projects, change("php-worker")).is_err());
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("bytes_range: true")
        );
        fs::remove_file(&file).unwrap();
        create(&projects, change("php-worker")).unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("display_errors=stderr worker.php")
        );
        assert!(!root.join("worker.php").exists());
    }

    #[test]
    fn legacy_custom_config_syncs_port_without_taking_ownership() {
        let (_tmp, projects, root) = fixture();
        let file = root.join(".rr.yaml");
        fs::write(&file, "address: 127.0.0.1:3100\ncommand: my-command\n").unwrap();
        for preset in ["custom", "laravel-octane"] {
            let row =
                json!({"path":root,"launchScript":file,"launchPreset":preset,"projectPort":4111});
            save(&projects, &row, true, None).unwrap();
            assert_eq!(
                fs::read_to_string(&file).unwrap(),
                "address: 127.0.0.1:4111\ncommand: my-command\n"
            );
        }
    }

    #[test]
    fn config_cannot_escape_the_project_or_replace_linked_files() {
        let (_tmp, projects, root) = fixture();
        let outside = root.parent().unwrap().join("outside.yml");
        fs::write(&outside, "address: 5000").unwrap();
        let file = root.join(".rr.yaml");
        for script in [outside.clone(), PathBuf::from("../outside.yml")] {
            assert!(
                inspect(
                    &projects,
                    InspectProject {
                        path: root.clone(),
                        script
                    }
                )
                .is_err()
            );
        }
        symlink(&outside, &file).unwrap();
        assert!(inspect(&projects, query(&root)).is_err());
        fs::remove_file(&file).unwrap();
        fs::hard_link(&outside, &file).unwrap();
        assert!(inspect(&projects, query(&root)).is_err());
        assert!(inspect(&projects, query(projects.root())).is_err());
    }
}
