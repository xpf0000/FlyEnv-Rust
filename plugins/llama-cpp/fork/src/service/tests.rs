//! Loopback lifecycle tests for LCP28–32. The ignored integration uses a
//! pre-existing native llama-server and a SHA-verified public GGUF fixture.
use super::*;
use serde_json::json;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};

const VERSION: &str = "b4000";
const KEY: &str = "temporary-fixture-secret-0123456789";

struct Fixture {
    module: LlamaModule,
    _root: tempfile::TempDir,
}

#[cfg(test)]
impl Fixture {
    fn open() -> Result<Self> {
        let root = tempfile::tempdir()?;
        Ok(Self {
            module: LlamaModule::new(&root.path().canonicalize()?)?,
            _root: root,
        })
    }

    fn settings(&self, service_port: u16, use_key: bool) -> Result<()> {
        let current = invoke(&self.module, "loadSettings", json!({}))?;
        let mut service = current["service"].clone();
        service["host"] = json!("127.0.0.1");
        service["port"] = json!(service_port);
        if use_key {
            service["apiKeyFile"] = invoke(&self.module, "createApiKeyFile", json!({"key":KEY}))?;
        }
        invoke(
            &self.module,
            "saveService",
            json!({
                "value":service, "expected":current["service"]["revision"]
            }),
        )?;
        Ok(())
    }

    fn runtime(&self, original: &Path, release: &str) -> Result<PathBuf> {
        let root = runtime::target(&self.module.owner.path, release)?;
        fs::create_dir_all(&root)?;
        let bin = root.join("llama-server");
        fs::copy(original, &bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        fs::write(
            root.join("flyenv-runtime.json"),
            json!({
                "release":release,"platform":"macos","arch":"arm64","backend":"metal"
            })
            .to_string(),
        )?;
        let verified = runtime::verify(&self.module.owner.path, &bin)?;
        assert_eq!(verified.bin, bin);
        self.module.save_preferences(VersionPreferences {
            selected: bin.to_string_lossy().into_owned(),
            ..VersionPreferences::default()
        })?;
        Ok(bin)
    }

    fn fetch_model(&self) -> Result<models::LocalModel> {
        let root = models::resolve_root(&self.module.owner.path, None, true)?;
        let proxy = std::env::var("FLYENV_LLAMA_HUB_PROXY").ok();
        self.module.download.start(
            self.module.hub.clone(),
            self.module.catalog.clone(),
            &root,
            "lifecycle-fixture",
            hub::Selection {
                repo_id: "ggml-org/models".into(),
                revision: "main".into(),
                path: "tinyllamas/stories260K.gguf".into(),
            },
            proxy.as_deref(),
        )?;
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let task = self.module.download.progress()?;
            match task.state {
                TransferState::Installed => {
                    assert!(task.warning.is_none(), "{task:?}");
                    let model = self
                        .module
                        .download
                        .record("lifecycle-fixture")?
                        .expect("download receipt");
                    assert!(model.standalone);
                    assert_eq!(
                        model.sha256.as_deref(),
                        Some("270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d")
                    );
                    return Ok(model);
                }
                TransferState::Error | TransferState::Cancelled => {
                    return Err(Error::new("testModelDownload", format!("{task:?}")));
                }
                _ if Instant::now() >= deadline => {
                    return Err(Error::new(
                        "testModelDownload",
                        "Timed out downloading the public fixture",
                    ));
                }
                _ => thread::sleep(Duration::from_millis(20)),
            }
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = self.module.shutdown() {
            eprintln!("llama.cpp test cleanup: {error}");
        }
    }
}

#[cfg(test)]
pub(crate) fn invoke(module: &LlamaModule, operation: &str, payload: Value) -> Result<Value> {
    let actions = module.operations();
    let endpoint = actions
        .iter()
        .find(|item| item.name == operation)
        .expect("registered plugin operation");
    serde_json::from_str(&endpoint.invoke(&payload.to_string())?)
        .map_err(|error| Error::new("testResponse", error))
}

fn endpoint() -> std::io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
}

#[test]
fn runtime_observation_reports_capabilities_and_falls_back_to_models() -> Result<()> {
    for (reported, modalities) in [
        (json!(["text", "image"]), json!(["text", "image"])),
        (json!({"vision":true, "audio":false}), json!(["image"])),
        (json!({"vision":false}), json!([])),
    ] {
        let observed = runtime_observation(|endpoint| {
            assert_eq!(endpoint, "props");
            Ok(json!({"modalities":reported,"chat_template_caps":{"supports_tools":true}}))
        });
        assert_eq!(
            serde_json::to_value(observed).map_err(|e| Error::new("testResponse", e))?,
            json!({
                "modalities":modalities, "templateCaps":{"supports_tools":true}
            })
        );
    }
    let observed = runtime_observation(|endpoint| match endpoint {
        "props" => Err(Error::new("http", "No props")),
        "v1/models" => Ok(json!({"data":[{"architecture":{"input_modalities":["text","audio"]}}]})),
        other => panic!("unexpected endpoint: {other}"),
    });
    assert_eq!(
        observed.modalities,
        Some(vec!["text".into(), "audio".into()])
    );
    assert!(observed.reason.is_none());

    let observed = runtime_observation(|endpoint| {
        assert_eq!(endpoint, "props");
        Ok(json!({"modalities":{"vision":"yes"},"chat_template_caps":{"supports_tools":false}}))
    });
    assert!(observed.modalities.is_none());
    assert_eq!(
        observed.template_caps,
        Some(json!({"supports_tools":false}))
    );
    assert!(observed.reason.is_some());

    let failed = runtime_observation(|_| Err(Error::new("http", "Connection unavailable")));
    assert!(failed.modalities.is_none() && failed.template_caps.is_none());
    assert_eq!(failed.reason.as_deref(), Some("Connection unavailable"));
    Ok(())
}

#[test]
fn logs_stay_bound_to_the_listed_runtime_and_require_a_current_file() -> Result<()> {
    let fixture = Fixture::open()?;
    let module = &fixture.module;
    let first = fixture.runtime(Path::new("/bin/sh"), VERSION)?;
    let listed = invoke(module, "listLogFiles", json!({"bin":first}))?;
    let root = &module.owner.path;
    let stdout = log_file(root, VERSION, "stdout")?;
    let stderr = log_file(root, VERSION, "stderr")?;
    assert_eq!(
        listed,
        json!([
            {"name":"stdout", "kind":"b4000:stdout", "path":stdout, "exists":false},
            {"name":"stderr", "kind":"b4000:stderr", "path":stderr, "exists":false}
        ])
    );

    fs::write(&stdout, "first\n")?;
    std::os::unix::fs::symlink(&stdout, &stderr)?;
    let listed = invoke(module, "listLogFiles", json!({"bin":first}))?;
    assert_eq!(listed[0]["exists"], true);
    assert_eq!(listed[1]["exists"], false);
    assert!(module.read_log("b4000:stderr", None).is_err());
    assert!(module.read_log("../escape:stdout", None).is_err());
    assert!(invoke(module, "listLogFiles", json!({"bin":"/bin/sh"})).is_err());

    let kind = listed[0]["kind"].as_str().expect("listed log identifier");
    let log = module.read_log(kind, None)?;
    let cursor = log.cursor.expect("first log cursor");
    assert_eq!(log.text, "first\n");
    let second = fixture.runtime(Path::new("/bin/sh"), "b4001")?;
    let other = log_file(root, "b4001", "stdout")?;
    fs::write(&other, "second\n")?;
    let listed = invoke(module, "listLogFiles", json!({"bin":second}))?;
    assert_eq!(listed[0]["path"], json!(other));
    assert_eq!(module.read_log("stdout", None)?.text, "second\n");
    let mut writer = files::append_log_handle(&stdout, root)?;
    writer.write_all(b"appended\n")?;
    assert_eq!(module.read_log(kind, Some(&cursor))?.text, "appended\n");
    assert_eq!(module.clear(kind).unwrap_err().code, "conflict");
    fs::rename(&stdout, stdout.with_extension("previous"))?;
    fs::write(&stdout, "replacement\n")?;
    assert_eq!(
        module.clear_confirmed(kind, &cursor.id).unwrap_err().code,
        "conflict"
    );
    let current = module.read_log(kind, Some(&cursor))?;
    assert!(current.reset);
    assert_eq!(current.text, "replacement\n");
    module.clear_confirmed(kind, &current.cursor.expect("replacement cursor").id)?;
    assert_eq!(fs::read_to_string(&stdout)?, "");
    assert_eq!(fs::read_to_string(&other)?, "second\n");
    Ok(())
}

#[cfg(test)]
fn assert_running(
    fixture: &Fixture,
    bin: &Path,
    port: u16,
    model: &models::LocalModel,
) -> Result<u32> {
    let status = fixture.module.status()?;
    assert_eq!(status.state, Phase::Running, "{status:?}");
    assert_eq!(status.bin.as_deref(), Some(bin));
    let pid = status.pid.expect("running service PID");
    let (actual_bin, args) = process_arguments(pid)?;
    assert_eq!(actual_bin, bin.as_os_str());
    assert!(
        args.windows(2)
            .any(|pair| pair[0] == "--model" && pair[1] == model.local_path.as_os_str())
    );
    assert!(
        args.windows(2)
            .any(|pair| pair[0] == "--port" && pair[1] == port.to_string().as_str())
    );
    let state = fixture.module.launch_state()?;
    let plan = state.current.expect("active launch plan");
    assert_eq!(plan.model_key, model.key());
    assert_eq!(plan.peer, SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
    let health = get(&plan, pid, "health")?;
    assert_eq!(health["status"], "ok", "{health:?}");
    let props = get(&plan, pid, "props")?;
    assert!(props.is_object(), "{props:?}");
    let observed = invoke(&fixture.module, "observeEndpoint", json!({}))?;
    let models = get(&plan, pid, "v1/models")?;
    let rows = models["data"].as_array().expect("live /v1/models list");
    assert!(!rows.is_empty(), "{observed:?}");
    assert!(
        rows[0]["id"]
            .as_str()
            .is_some_and(|id| { Path::new(id).file_name() == model.local_path.file_name() }),
        "{models:?}"
    );
    let expected = runtime_observation(|resource| match resource {
        "props" => Ok(props.clone()),
        "v1/models" => Ok(models.clone()),
        other => Err(Error::new("testEndpoint", other)),
    });
    assert_eq!(
        observed,
        serde_json::to_value(expected).map_err(|e| Error::new("testResponse", e))?
    );
    Ok(pid)
}

#[test]
#[ignore = "Requires FLYENV_LLAMA_TEST_BIN pointing to an existing macOS arm64 llama-server and downloads the tiny public GGUF"]
fn real_owned_launch_observes_switches_and_stops_without_leaking_keys() -> Result<()> {
    let bin = std::env::var_os("FLYENV_LLAMA_TEST_BIN")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Error::new(
                "fixture",
                "Set FLYENV_LLAMA_TEST_BIN to the native llama-server",
            )
        })?
        .canonicalize()?;
    let fixture = Fixture::open()?;
    let bin = fixture.runtime(&bin, VERSION)?;
    let initial = invoke(&fixture.module, "loadSettings", json!({}))?;
    assert_eq!(initial["selectedModelKey"], Value::Null);
    let model = fixture.fetch_model()?;
    let peer = endpoint()?;
    let port = peer.local_addr()?.port();
    assert_eq!(
        invoke(&fixture.module, "loadSettings", json!({}))?["selectedModelKey"],
        Value::Null
    );
    drop(peer);
    fixture.settings(port, true)?;
    invoke(&fixture.module, "ensureProfile", json!({"key":model.key()}))?;
    invoke(&fixture.module, "selectModel", json!({"key":model.key()}))?;
    let preview = invoke(&fixture.module, "prepareLaunch", json!({"bin":bin}))?;
    let display = preview["prepared"]["display"]
        .as_str()
        .expect("prepared command");
    assert!(display.contains("<private key file>") && !display.contains(KEY));
    fixture.module.control(ServiceAction::Start, None)?;
    let first_pid = assert_running(&fixture, &bin, port, &model)?;
    assert_eq!(
        fixture.module.control(ServiceAction::Start, None)?.pid,
        Some(first_pid)
    );

    let active_delete = invoke(&fixture.module, "deleteModel", json!({"model":model})).unwrap_err();
    assert_eq!(active_delete.code, "serviceInUse");
    assert!(model.local_path.exists());

    // Use the exact same public file under a second local identity. This
    // exercises the two-model transition without another network download.
    let other_path = model.managed_root.join("Second model O'Brien.gguf");
    fs::copy(&model.local_path, &other_path)?;
    let refreshed = invoke(&fixture.module, "localModels", json!({}))?;
    let rows: Vec<models::LocalModel> = serde_json::from_value(refreshed["models"].clone())
        .map_err(|e| Error::new("testResponse", e))?;
    let other = rows
        .into_iter()
        .find(|file| file.local_path == other_path)
        .expect("second model");
    let select = invoke(&fixture.module, "selectModel", json!({"key":other.key()})).unwrap_err();
    assert_eq!(select.code, "serviceInUse");
    let first_generation = fixture.module.status()?.generation;
    assert_eq!(
        invoke(&fixture.module, "restoreLastLaunch", json!({"bin":bin}))
            .unwrap_err()
            .code,
        "serviceInUse"
    );
    let applied = invoke(
        &fixture.module,
        "applyLaunch",
        json!({"bin":bin,"modelKey":other.key(),"expectedServiceGeneration":first_generation}),
    )?;
    assert!(applied.get("warning").is_none(), "{applied:?}");
    let second_pid = assert_running(&fixture, &bin, port, &other)?;
    assert_ne!(second_pid, first_pid);
    assert!(process_arguments(first_pid).is_err());
    assert_eq!(
        invoke(&fixture.module, "loadSettings", json!({}))?["selectedModelKey"],
        other.key()
    );

    assert_eq!(
        invoke(
            &fixture.module,
            "observeEndpoint",
            json!({"generation":first_generation})
        )
        .unwrap_err()
        .code,
        "superseded"
    );
    let stopped = fixture.module.control(ServiceAction::Stop, Some(&bin))?;
    assert_eq!(stopped.state, Phase::Stopped, "{stopped:?}");
    assert!(stopped.pid.is_none() && process_arguments(second_pid).is_err());
    assert!(
        TcpStream::connect_timeout(
            &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            Duration::from_millis(500)
        )
        .is_err()
    );
    assert_eq!(
        invoke(&fixture.module, "observeEndpoint", json!({}))?,
        json!({"reason":"llama.cpp is not running"})
    );
    assert_eq!(
        invoke(
            &fixture.module,
            "applyLaunch",
            json!({"bin":bin,"modelKey":model.key(),
            "expectedServiceGeneration":stopped.generation})
        )
        .unwrap_err()
        .code,
        "superseded"
    );
    let logs = invoke(&fixture.module, "listLogFiles", json!({"bin":bin}))?;
    let logs = logs.as_array().expect("listed logs");
    assert_eq!(logs.len(), LOG_STREAMS.len());
    for (file, stream) in logs.iter().zip(LOG_STREAMS) {
        assert_eq!(file["name"], stream);
        assert_eq!(file["exists"], true);
        let kind = file["kind"].as_str().expect("listed log identifier");
        let log = fixture.module.read_log(kind, None)?;
        assert!(log.exists && !log.text.contains(KEY), "{kind}");
        assert_eq!(file["path"], json!(log.path));
    }
    assert_eq!(
        fs::read_dir(fixture.module.owner.path.join("run"))?.count(),
        0
    );
    invoke(&fixture.module, "restoreLastLaunch", json!({"bin":bin}))?;
    let restored_pid = assert_running(&fixture, &bin, port, &other)?;
    assert!(
        fixture
            .module
            .remove_runtime(VERSION, Some("stale"))
            .is_err()
    );
    assert_eq!(fixture.module.status()?.pid, Some(restored_pid));
    let identity = runtime::verify(&fixture.module.owner.path, &bin)?.identity;
    fixture.module.remove_runtime(VERSION, Some(&identity))?;
    assert!(!bin.exists() && process_arguments(restored_pid).is_err());
    Ok(())
}

pub(crate) fn header_only_model(path: &Path) -> Result<()> {
    fn put(data: &mut Vec<u8>, value: &str) {
        data.extend_from_slice(&(value.len() as u64).to_le_bytes());
        data.extend_from_slice(value.as_bytes());
    }
    // The lightweight GGUF inspection can classify this main-model header,
    // but a real llama-server cannot load it without tokenizer/tensor data.
    let mut data = b"GGUF".to_vec();
    data.extend_from_slice(&3u32.to_le_bytes());
    data.extend_from_slice(&2u64.to_le_bytes());
    data.extend_from_slice(&1u64.to_le_bytes());
    put(&mut data, "general.architecture");
    data.extend_from_slice(&8u32.to_le_bytes());
    put(&mut data, "llama");
    for tensor in ["token_embd.weight", "blk.0.attn.weight"] {
        put(&mut data, tensor);
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&1u64.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
    }
    fs::write(path, data)?;
    Ok(())
}

#[test]
fn first_settings_select_preexisting_models_but_do_not_select_later_arrivals() -> Result<()> {
    let fixture = Fixture::open()?;
    let root = models::resolve_root(&fixture.module.owner.path, None, true)?;
    header_only_model(&root.join("Preexisting test model.gguf"))?;
    let settings = invoke(&fixture.module, "loadSettings", json!({}))?;
    let rows = fixture.module.catalog.records()?;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].standalone);
    assert_eq!(settings["selectedModelKey"], rows[0].key());

    let empty = Fixture::open()?;
    assert_eq!(
        invoke(&empty.module, "loadSettings", json!({}))?["selectedModelKey"],
        Value::Null
    );
    let root = models::resolve_root(&empty.module.owner.path, None, true)?;
    header_only_model(&root.join("Later model.gguf"))?;
    invoke(&empty.module, "localModels", json!({}))?;
    assert_eq!(
        invoke(&empty.module, "loadSettings", json!({}))?["selectedModelKey"],
        Value::Null
    );
    Ok(())
}

#[test]
#[ignore = "Requires FLYENV_LLAMA_TEST_BIN and a tiny public GGUF download"]
fn occupied_port_keeps_running_pid_and_failed_model_restores_last_launch() -> Result<()> {
    let bin = std::env::var_os("FLYENV_LLAMA_TEST_BIN")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Error::new(
                "fixture",
                "Set FLYENV_LLAMA_TEST_BIN to the native llama-server",
            )
        })?
        .canonicalize()?;
    let fixture = Fixture::open()?;
    let bin = fixture.runtime(&bin, VERSION)?;
    let _ = invoke(&fixture.module, "loadSettings", json!({}))?;
    let model = fixture.fetch_model()?;
    let reserve = endpoint()?;
    let port = reserve.local_addr()?.port();
    drop(reserve);

    fixture.settings(port, false)?;
    invoke(&fixture.module, "ensureProfile", json!({"key":model.key()}))?;
    invoke(&fixture.module, "selectModel", json!({"key":model.key()}))?;
    fixture.module.control(ServiceAction::Start, None)?;
    let original_pid = assert_running(&fixture, &bin, port, &model)?;

    let occupied = endpoint()?;
    let occupied_port = occupied.local_addr()?.port();
    fixture.settings(occupied_port, false)?;
    let rejected = invoke(
        &fixture.module,
        "applyLaunch",
        json!({"bin":bin,"modelKey":model.key()}),
    )
    .unwrap_err();
    assert_eq!(rejected.code, "portInUse", "{rejected:?}");
    assert_eq!(assert_running(&fixture, &bin, port, &model)?, original_pid);
    assert_eq!(occupied.local_addr()?.port(), occupied_port);
    drop(occupied);
    fixture.settings(port, false)?;

    let invalid = model.managed_root.join("Header-only model.gguf");
    header_only_model(&invalid)?;
    let snapshot = fixture.module.catalog.refresh(None)?;
    let broken = snapshot
        .models
        .iter()
        .find(|m| m.local_path == invalid)
        .expect("header inspection yields a main-model candidate");
    assert!(broken.standalone, "{broken:?}");
    let result = invoke(
        &fixture.module,
        "applyLaunch",
        json!({"bin":bin,"modelKey":broken.key()}),
    )
    .unwrap_err();
    assert_eq!(result.code, "restored", "{result:?}");
    let restored = assert_running(&fixture, &bin, port, &model)?;
    assert_ne!(restored, original_pid);
    assert_eq!(
        invoke(&fixture.module, "loadSettings", json!({}))?["selectedModelKey"],
        model.key()
    );
    assert!(process_arguments(original_pid).is_err());
    assert_eq!(
        fixture.module.control(ServiceAction::Stop, None)?.state,
        Phase::Stopped
    );
    assert!(process_arguments(restored).is_err());
    Ok(())
}
