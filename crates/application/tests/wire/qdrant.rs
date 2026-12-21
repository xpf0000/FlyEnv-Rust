use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[cfg(target_os = "macos")]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    let dir = root.join("qdrant-wire");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("qdrant");
    fs::write(
        &path,
        "#!/bin/sh\n[ \"$1\" = --version ] || exit 2\necho 'qdrant 1.18.3'\n",
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = path.canonicalize().unwrap();
    let call = |name: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(name, &args.to_string()).unwrap()).unwrap()
    };
    assert!(
        call("qdrant.scan", json!({"dirs":[dir]}))
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    call(
        "qdrantPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let args = json!({"bin":bin});
    let result = call("qdrant.ext.dashboardUrl", args.clone());
    assert!(result.is_null());
    assert!(
        app.request("qdrant.configRead", &json!({"target":bin}).to_string())
            .is_err()
    );
    assert!(!dir.join("config").exists());
    assert!(
        app.request(
            "qdrant.ext.dashboardUrl",
            &json!({"bin":bin,"url":"file:///"}).to_string()
        )
        .is_err()
    );
    let preview = "qdrant.ext.storagePreview";
    let register = "qdrant.ext.registerStorage";
    assert!(call(preview, args.clone()).is_null());
    for name in [
        "config",
        "snapshots",
        "storage/aliases",
        "storage/collections",
    ] {
        fs::create_dir_all(dir.join(name)).unwrap();
    }
    let config = dir.join("config/config.yaml");
    fs::write(&config, "{}").unwrap();
    fs::write(dir.join(".qdrant-initialized"), "").unwrap();
    let raft = dir.join("storage/raft_state.json");
    fs::write(&raft, r#"{"this_peer_id":17}"#).unwrap();
    let revision = call(preview, args.clone());
    assert!(revision.is_string());
    let request = json!({"bin":bin,"revision":revision});
    let reject = || assert!(app.request(register, &request.to_string()).is_err());
    for unsafe_config in [
        "cluster: {enabled: true}",
        "storage.storage_path: ./other",
        "Storage: {storage_path: ./other}",
        "storage: {STORAGE_PATH: ./other}",
        "storage: {snapshots_config.snapshots_storage: s3}",
        "cluster.enabled: true",
        "service.http_port: 9999",
    ] {
        fs::write(&config, unsafe_config).unwrap();
        assert!(app.request(preview, &args.to_string()).is_err());
        reject();
    }
    fs::write(&config, "service: {http_port: 7333}").unwrap();
    reject();
    fs::write(&config, "{}").unwrap();
    fs::write(&raft, r#"{"this_peer_id":18}"#).unwrap();
    reject();
    fs::write(&raft, r#"{"this_peer_id":17}"#).unwrap();
    let link = dir.join("snapshots/link");
    std::os::unix::fs::symlink(&config, &link).unwrap();
    reject();
    fs::remove_file(link).unwrap();
    let handle = fs::File::open(&bin).unwrap();
    reject();
    drop(handle);
    let registered = call(register, request.clone());
    assert_eq!(registered, revision);
    reject();
    assert!(call(preview, args.clone()).is_null());
    assert_eq!(fs::read_to_string(raft).unwrap(), r#"{"this_peer_id":17}"#);
    json!({"dashboardUrl":{"args":args,"result":result},
        "storagePreview":{"args":args,"result":revision},
        "registerStorage":{"args":request,"result":registered}})
}
