use super::*;
use serde_json::json;
use std::net::TcpListener;

const TAG: &str = "b12400";
const FILE: &str = "Archive model's file.gguf";

struct Fixture {
    root: TempDir,
    destination: PathBuf,
    source: PathBuf,
    descriptor: PathBuf,
    source_bin: PathBuf,
}

#[cfg(test)]
impl Fixture {
    fn new(real: Option<(&Path, &Path)>) -> Result<Self> {
        let root = tempfile::tempdir()?;
        let base = root.path().canonicalize()?;
        let source = base.join("approved copy");
        fs::create_dir_all(source.join("models"))?;
        let file = source.join("models").join(FILE);
        if let Some((_, model)) = real {
            fs::copy(model, &file)?;
        } else {
            crate::service::tests::header_only_model(&file)?;
        }
        let runtime = runtime::target(&source, TAG)?;
        fs::create_dir_all(runtime.join("nested"))?;
        let bin = runtime.join("nested/llama-server");
        if let Some((original, _)) = real {
            fs::copy(original, &bin)?;
        } else {
            fs::write(&bin, "#!/bin/sh\nexit 67\n")?;
        }
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        fs::write(runtime.join("flyenv-runtime.json"), json!({
            "release":TAG,"platform":"macos","arch":"arm64","backend":"metal","executable":"nested/llama-server"
        }).to_string())?;
        let previous = Path::new("/removed original");
        let old_models = previous.join("models");
        let old_file = old_models.join(FILE);
        let repo = format!(
            "local/{}",
            &format!(
                "{:x}",
                Sha256::digest(old_file.to_str().unwrap().as_bytes())
            )[..20]
        );
        let old_key = json!([repo, "local", FILE]).to_string();
        let current = models::scan(&source.join("models"))?.models.remove(0);
        let mut saved =
            profiles::Settings::migrate(&Value::Null, std::slice::from_ref(&current))?.data;
        let service_socket = TcpListener::bind("127.0.0.1:0")?;
        saved["service"]["port"] = json!(service_socket.local_addr()?.port());
        saved["service"]["apiKeyFile"] = json!("/removed original/secrets/api-key");
        saved["service"]["modelsDirectory"] = json!(old_models);
        let profile = &mut saved["modelProfiles"][&current.key()];
        profile["modelKey"] = json!(old_key);
        profile["base"]["contextSize"] = json!(1024);
        saved["modelProfiles"] = json!({(old_key.clone()): profile.clone()});
        saved["selectedModelKey"] = json!(old_key);
        let descriptor = base.join("export.json");
        fs::write(&descriptor, json!({
            "format":"flyenv-llama-cpp-legacy","version":1,
            "sourceModelsRoot":old_models,"sourceRuntimesRoot":previous.join("runtimes"),
            "legacySettings":null,"settingsV2":saved,
            "selectedRuntime":{"path":previous.join("runtimes").join(runtime.file_name().unwrap()),"version":TAG},
            "models":[{"repoId":repo,"revision":"local","path":FILE,"localPath":old_file}]
        }).to_string())?;
        Ok(Self {
            root,
            destination: base.join("destination"),
            source,
            descriptor,
            source_bin: bin,
        })
    }

    fn preview(&self, app: &LlamaModule) -> Result<Preview> {
        app.plan_legacy_import(Request {
            snapshot: self.descriptor.clone(),
            data_directory: self.source.clone(),
            models_directory: None,
        })
    }
}

pub(crate) fn wire_samples() -> Result<serde_json::Map<String, Value>> {
    use crate::service::tests::invoke;
    let fixture = Fixture::new(None)?;
    let app = LlamaModule::new(&fixture.destination)?;
    let args = json!({"snapshot": fixture.descriptor, "dataDirectory": fixture.source});
    let plan = invoke(&app, "planLegacyImport", args.clone())?;
    let cancel_args = json!({"token": plan["token"]});
    let cancelled = invoke(&app, "cancelLegacyImport", cancel_args.clone())?;
    let approved = invoke(&app, "planLegacyImport", args.clone())?;
    let apply_args = json!({"token": approved["token"]});
    let imported = invoke(&app, "applyLegacyImport", apply_args.clone())?;
    Ok(serde_json::Map::from_iter([
        (
            "planLegacyImport".into(),
            json!({"args": args, "result": plan}),
        ),
        (
            "cancelLegacyImport".into(),
            json!({"args": cancel_args, "result": cancelled}),
        ),
        (
            "applyLegacyImport".into(),
            json!({"args": apply_args, "result": imported}),
        ),
    ]))
}

#[test]
fn approval_relocates_models_and_selected_runtime_and_survives_reopening() -> Result<()> {
    let fixture = Fixture::new(None)?;
    let app = LlamaModule::new(&fixture.destination)?;
    let source = fs::read(fixture.source.join("models").join(FILE))?;
    let original_runtime = fs::read(&fixture.source_bin)?;
    let preview = fixture.preview(&app)?;
    assert_eq!(
        (
            preview.result.models,
            preview.result.runtimes,
            preview.result.profiles
        ),
        (1, 1, 1)
    );
    assert!(preview.result.warnings.iter().any(|s| s.contains("key")));
    assert!(!app.owner.path.join("models").exists());
    assert!(app.cancel_legacy_import(&preview.token)?);
    assert!(app.apply_legacy_import(&preview.token).is_err());
    let accepted = fixture.preview(&app)?;
    let result = app.apply_legacy_import(&accepted.token)?;
    let bin = result.selected_runtime.expect("selected runtime");
    assert_eq!(app.get_preferences()?.selected, bin.to_string_lossy());
    assert_eq!(fs::read(&bin)?, original_runtime);
    let loaded = app.catalog.refresh(None)?.models;
    let new_key = loaded[0].key();
    let settings = app.settings()?;
    assert_eq!(settings["selectedModelKey"], new_key);
    assert_eq!(
        settings["modelProfiles"][&new_key]["base"]["contextSize"],
        1024
    );
    assert!(settings["service"].get("apiKeyFile").is_none());
    assert_eq!(fs::read(fixture.source.join("models").join(FILE))?, source);
    assert_eq!(fs::read(&fixture.source_bin)?, original_runtime);
    assert_eq!(app.status()?.state, flyenv_core::service::Phase::Stopped);
    drop(app);
    let reopened = LlamaModule::new(&fixture.destination)?;
    assert_eq!(reopened.settings()?, settings);
    assert!(
        fixture
            .preview(&reopened)
            .is_err_and(|e| e.code == "alreadyImported")
    );
    assert!(
        !reopened
            .owner
            .path
            .join("legacy-import.pending.json")
            .exists()
    );
    assert!(fixture.root.path().exists());
    Ok(())
}

#[test]
fn a_change_after_preview_cannot_overwrite_settings_or_use_a_stale_token() -> Result<()> {
    let fixture = Fixture::new(None)?;
    let app = LlamaModule::new(&fixture.destination)?;
    let preview = fixture.preview(&app)?;
    let mut new_service = app.settings()?["service"].clone();
    new_service["port"] = json!(18094);
    app.profiles.commit_service(new_service, 0)?;
    assert!(
        app.apply_legacy_import(&preview.token)
            .is_err_and(|e| e.code == "importConflict")
    );
    assert_eq!(app.settings()?["service"]["port"], 18094);
    assert!(!app.owner.path.join("models").exists());
    assert!(!app.owner.path.join("runtimes").exists());
    Ok(())
}

#[test]
fn a_replaced_source_directory_invalidates_the_preview() -> Result<()> {
    let fixture = Fixture::new(None)?;
    let app = LlamaModule::new(&fixture.destination)?;
    let preview = fixture.preview(&app)?;
    let models = fixture.source.join("models");
    fs::rename(&models, fixture.source.join("prior"))?;
    fs::create_dir(&models)?;
    assert!(
        app.apply_legacy_import(&preview.token)
            .is_err_and(|error| error.code == "importConflict")
    );
    assert!(!app.owner.path.join("models").exists());
    Ok(())
}

#[test]
fn imported_startup_arguments_round_trip_and_lan_still_requires_a_key() -> Result<()> {
    let fixture = Fixture::new(None)?;
    let mut backup: Value = serde_json::from_slice(&fs::read(&fixture.descriptor)?)
        .map_err(|error| Error::new("fixture", error))?;
    let key = backup["settingsV2"]["selectedModelKey"]
        .as_str()
        .unwrap()
        .to_owned();
    backup["settingsV2"]["service"]["host"] = json!("0.0.0.0");
    backup["settingsV2"]["modelProfiles"][key]["extraArgsText"] = json!(format!(
        r#"--mmproj="/removed original/models/{FILE}" --prompt "a\"b" --alias 'a\b' --chat-template-file --jinja"#
    ));
    fs::write(&fixture.descriptor, backup.to_string())?;
    let app = LlamaModule::new(&fixture.destination)?;
    app.apply_legacy_import(&fixture.preview(&app)?.token)?;
    let settings = app.settings()?;
    let current_key = settings["selectedModelKey"].as_str().unwrap();
    let args = settings["modelProfiles"][current_key]["extraArgsText"]
        .as_str()
        .unwrap();
    let parsed = options::argument_values(args).expect("round-tripped launch arguments");
    assert_eq!(parsed[0], "--mmproj");
    assert_eq!(
        parsed[1],
        app.owner.path.join("models").join(FILE).to_str().unwrap()
    );
    assert_eq!(
        &parsed[2..],
        &[
            "--prompt",
            "a\"b",
            "--alias",
            r"a\b",
            "--chat-template-file",
            "--jinja"
        ]
    );
    let capabilities = options::parse_help(concat!(
        "--mmproj FILE  projector\n",
        "--prompt TEXT  prompt\n",
        "--alias NAME  alias\n",
        "--chat-template-file FILE  template\n",
        "--jinja  enable Jinja\n",
    ))
    .map_err(|error| Error::new("fixture", error))?;
    assert!(
        capabilities
            .parse_extra(args)
            .is_err_and(|error| error == "Missing value for --chat-template-file")
    );
    assert!(
        profiles::validate_endpoint(&settings["service"])
            .is_err_and(|error| error.code == "apiKeyRequired")
    );
    Ok(())
}

#[test]
#[ignore = "Uses an existing real llama-server and small SHA-verified GGUF"]
fn imported_private_runtime_can_serve_the_imported_model() -> Result<()> {
    let env_path = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| Error::new("fixture", name))
    };
    let server = env_path("FLYENV_LLAMA_TEST_BIN")?;
    let model = env_path("FLYENV_LLAMA_TEST_MODEL")?;
    assert_eq!(
        format!("{:x}", Sha256::digest(fs::read(&model)?)),
        "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d"
    );
    let fixture = Fixture::new(Some((&server, &model)))?;
    let app = LlamaModule::new(&fixture.destination)?;
    let plan = fixture.preview(&app)?;
    let imported = app.apply_legacy_import(&plan.token)?;
    let bin = imported
        .selected_runtime
        .expect("imported selected runtime");
    let started = app.control(flyenv_module_api::service::ServiceAction::Start, Some(&bin))?;
    assert_eq!(started.state, flyenv_core::service::Phase::Running);
    let stopped = app.control(flyenv_module_api::service::ServiceAction::Stop, Some(&bin))?;
    assert_eq!(stopped.state, flyenv_core::service::Phase::Stopped);
    Ok(())
}
