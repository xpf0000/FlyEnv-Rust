// Execute only in a new process with a temporary application home. No real
// account, registry request, or global npm command is involved.
use super::*;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

pub(super) fn samples() -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "n8n::isolated", "--ignored"])
        .env_clear()
        .env("HOME", &root)
        .env("CFFIXED_USER_HOME", &root)
        .env("PATH", "/usr/bin:/bin")
        .env("FLYENV_POC_HOME", &root)
        .env("FLYENV_N8N_WIRE", &root)
        .status()
        .unwrap();
    assert!(status.success());
    serde_json::from_slice(&fs::read(root.join("wire.json")).unwrap()).unwrap()
}

#[test]
#[ignore = "Run in an isolated child process"]
fn isolated() {
    let root = PathBuf::from(std::env::var_os("FLYENV_N8N_WIRE").unwrap());
    assert_eq!(std::env::var_os("FLYENV_POC_HOME").unwrap(), root);
    assert_eq!(std::env::var_os("HOME").unwrap(), root);
    assert!(!root.join("n8n").exists());
    let app = AppContext::open(root.clone()).unwrap();
    let mut data = json!({});
    let mut call = |method: &str, args: Value| -> Value {
        let result: Value = serde_json::from_str(
            &app.request(&format!("n8n.ext.{method}"), &args.to_string())
                .unwrap_or_else(|e| panic!("{method}: {e:?}")),
        )
        .unwrap();
        data[method] = json!({"args":args,"result":result});
        result
    };
    let dir = root.join("n8n/home/.n8n");
    assert_eq!(call("getDataDir", json!({})), dir.to_str().unwrap());
    fs::create_dir_all(&dir).unwrap();
    let db = dir.join("database.sqlite");
    assert!(Command::new("/usr/bin/sqlite3").arg(&db).arg("CREATE TABLE user(id TEXT PRIMARY KEY, email TEXT, firstName TEXT,lastName TEXT,roleSlug TEXT,password TEXT,disabled INT,updatedAt TEXT);INSERT INTO user VALUES ('id','member@example.invalid','Member','Test','global:member',NULL,0,NULL);").status().unwrap().success());
    assert_eq!(call("scanDataDir", json!({})), json!([dir]));
    assert_eq!(call("setDataDir", json!({"path":dir})), true);
    let snapshot = call("userList", json!({}));
    assert_eq!(snapshot["rows"][0]["isPending"], true);
    assert_eq!(
        call(
            "userChange",
            json!({"revision":snapshot["revision"],"action":"name","id":"id","email":"","firstName":"Changed","lastName":"Name","roleSlug":"","password":"","disabled":false})
        ),
        true
    );
    let target = call("resetOwnerTarget", json!({}));
    assert_eq!(
        call("resetOwnerDB", json!({"target":target,"confirmed":true})),
        true
    );
    assert!(!db.exists());
    assert!(call("webUrl", json!({})).is_null());
    let home = dir.parent().unwrap();
    fs::create_dir_all(home.join("bin")).unwrap();
    let npm = home.join("bin/npm");
    fs::write(&npm, "#!/bin/sh\ntest \"$*\" = 'install -g n8n@2.3.0'\n").unwrap();
    fs::set_permissions(npm, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(home.join("catalog.json"), r#"{"versions":{"2.3.0":{}}}"#).unwrap();
    assert_eq!(
        call("fetchAllOnlineVersion", json!({}))[0]["version"],
        "2.3.0"
    );
    let opened = call(
        "openTerminal",
        json!({"version":"2.3.0","installed":false,"confirmed":true,"resumeOnly":false,"cols":80,"rows":24}),
    );
    let until = std::time::Instant::now() + std::time::Duration::from_secs(8);
    loop {
        let reply: Value = serde_json::from_str(
            &app.request(
                "terminal.read",
                &json!({"id":opened["id"],"after":0}).to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        if reply["finished"] == true {
            assert_eq!(reply["code"], 0);
            break;
        }
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    app.request("terminal.close", &json!({"id":opened["id"]}).to_string())
        .unwrap();
    app.shutdown().unwrap();
    fs::write(root.join("wire.json"), serde_json::to_vec(&data).unwrap()).unwrap();
}
