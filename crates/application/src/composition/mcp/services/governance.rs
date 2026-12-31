//! Runs through the same MCP adapters as the command transport, with the
//! disposable production profile created by tests/ui/verify-governance-mcp.py.
use super::*;
use crate::AppContext;
use std::{env, fs, net::TcpListener};

fn verify_files(result: Value, root: &Path, names: &[(&str, &str)]) {
    let expected = names
        .iter()
        .map(|&(name, file)| {
            let path = root.join(file);
            json!({"name":name,"path":path,"exists":path.is_file()})
        })
        .collect();
    assert_eq!(result, Value::Array(expected));
}

#[test]
#[ignore = "Isolated profiles with official distributions, see verify-governance-mcp.py"]
fn service_governance() -> Result<()> {
    let base = env::current_dir()?.canonicalize()?;
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-profile-")
    );
    assert_eq!(base.parent().unwrap(), env::temp_dir().canonicalize()?);
    assert_eq!(Path::new(&env::var_os("HOME").unwrap()), base);
    let legacy = base.join("legacy");
    assert_eq!(Path::new(&env::var_os("FLYENV_DATA_ROOT").unwrap()), legacy);
    let root = base.join("Library/Application Support/FlyEnv");
    let spec: Value =
        serde_json::from_str(&fs::read_to_string(base.join("governance.json"))?).unwrap();
    let flag = spec["flag"].as_str().unwrap();
    let requested = spec["requested"].as_str().unwrap();
    let executable = PathBuf::from(spec["bin"].as_str().unwrap());
    let other = spec["other"].as_str().unwrap();
    let server = legacy.join("server").join(flag);
    assert!(executable.canonicalize()?.starts_with(legacy.join("app")));
    let app = AppContext::open(root.clone())?;
    let allowed = executable.clone();
    let tools = Services::new(
        root,
        Arc::new(move |bin, start| {
            assert_eq!(bin, allowed);
            start()
        }),
    );
    let run = |name: &str, v: &str| {
        tools.invoke(&app.modules, name, &json!({"flag":flag,"version":v}), false)
    };
    let online = run("list_online_versions", "")?;
    assert!(
        online
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["version"] == requested)
    );
    assert!(run("install_service", "0.0.0").is_err());
    assert!(run("list_config_files", "../untrusted").is_err());
    assert!(run("list_log_files", "bad\\directory").is_err());
    let status = run("service_status", "")?;
    assert!(status["installed"].as_u64().unwrap() >= 2);
    let module = app.modules.get(flag)?;
    let provider = module.service().unwrap();
    let preferences = module.preferences().unwrap();
    let mut choice = preferences.get_preferences()?;
    choice.selected = other.into();
    preferences.save_preferences(choice)?;
    let desktop = base.join("chosen desktop directory");
    if flag == "consul" {
        fs::create_dir(&desktop)?;
        app.picked_service_data_directory(flag, &executable, &desktop)?;
    }
    assert!(run("start_service", "0.0.0").is_err());
    assert!(provider.status()?.pid.is_none());
    assert_eq!(run("start_service", requested)?, format!("{flag} started"));
    let first = provider.status()?;
    assert_eq!(first.bin.as_deref(), Some(executable.as_path()));
    let pid = first.pid.unwrap();
    assert_eq!(
        run("service_status", "")?["runningVersions"],
        json!([requested])
    );
    assert_eq!(preferences.get_preferences()?.selected, other);
    let config = run("list_config_files", "")?;
    let logs = run("list_log_files", "")?;
    assert_eq!(run("list_config_files", requested)?, config);
    assert_eq!(run("list_log_files", requested)?, logs);
    match flag {
        "consul" => {
            verify_files(
                config,
                &server,
                &[("config", "consul-2.json"), ("default", "consul-2.default")],
            );
            verify_files(logs, &server, &[("log", "consul.log")]);
            assert_eq!(app.service_data_directory(flag, &executable)?, desktop);
            assert!(
                server.join("consul-2-data/node-id").is_file()
                    && desktop.read_dir()?.next().is_none()
            );
        }
        "rnacos" => {
            verify_files(config, &server, &[("R-Nacos Env", "rnacos.env")]);
            let mut logs = logs;
            logs.as_array_mut()
                .unwrap()
                .sort_by_key(|row| row["name"].as_str().unwrap().to_string());
            verify_files(
                logs,
                &server,
                &[
                    ("rnacos-0.8.6-start-error", "rnacos-0.8.6-start-error.log"),
                    ("rnacos-0.8.6-start-out", "rnacos-0.8.6-start-out.log"),
                    ("rnacos-manual", "rnacos-manual.log"),
                ],
            );
        }
        "etcd" => {
            verify_files(
                config,
                &server,
                &[
                    ("etcd.yaml", "etcd.yaml"),
                    ("etcd.yaml.default", "etcd.yaml.default"),
                ],
            );
            verify_files(
                logs,
                &server,
                &[
                    ("start-out", "etcd-3.6.14-start-out.log"),
                    ("start-error", "etcd-3.6.14-start-error.log"),
                ],
            );
        }
        "temporal" => {
            verify_files(
                config,
                &server,
                &[
                    ("config", "config/temporal-v1.30.6.yaml"),
                    ("default", "config/temporal-v1.30.6.yaml.default"),
                    ("ui", "config/temporal-ui.yaml"),
                    ("ui-default", "config/temporal-ui.yaml.default"),
                ],
            );
            verify_files(
                logs,
                &server,
                &[
                    ("start-out", "temporal-1.30.6-start-out.log"),
                    ("start-error", "temporal-1.30.6-start-error.log"),
                    ("ui-start-out", "temporal-ui-start-out.log"),
                    ("ui-start-error", "temporal-ui-start-error.log"),
                ],
            );
        }
        "temporal-cli" => {
            verify_files(
                config,
                &server,
                &[
                    ("config", "temporal-cli-v1.7.3.conf"),
                    ("default", "temporal-cli-v1.7.3.conf.default"),
                ],
            );
            verify_files(
                logs,
                &server,
                &[
                    ("start-out", "temporal-cli-1.7.3-start-out.log"),
                    ("start-error", "temporal-cli-1.7.3-start-error.log"),
                ],
            );
        }
        _ => unreachable!(),
    }
    assert!(run("stop_service", "0.0.0").is_err());
    assert_eq!(provider.status()?.pid, Some(pid));
    assert_eq!(
        run("restart_service", requested)?,
        format!("{flag} restarted")
    );
    let next = provider.status()?.pid.unwrap();
    assert_ne!(next, pid);
    assert_eq!(
        fs::read_to_string(server.join(format!("{flag}.pid")))?.trim(),
        next.to_string()
    );
    run("stop_service", requested)?;
    assert_eq!(provider.status()?.state, Phase::Stopped);
    assert_eq!(preferences.get_preferences()?.selected, other);
    for port in spec["ports"].as_array().unwrap() {
        let port = u16::try_from(port.as_u64().unwrap()).unwrap();
        assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
    }
    eprintln!(
        "{flag} {requested} MCP projections, stop guard, restart {pid} -> {next}, preferred executable unchanged, ports released"
    );
    Ok(())
}
