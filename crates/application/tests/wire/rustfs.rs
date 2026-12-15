use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

#[cfg(target_os = "macos")]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};

    let directory = root.join("rustfs-wire");
    fs::create_dir(&directory).unwrap();
    let bin = directory.join("rustfs");
    fs::write(
        &bin,
        "#!/bin/sh\n[ \"$1\" = --version ] || exit 64\nprintf 'rustfs 1.0.7\\n'\n",
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    app.request("rustfs.scan", &json!({"dirs": [directory]}).to_string())
        .unwrap();
    let bin = bin.canonicalize().unwrap();
    let read = |operation: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("rustfs.ext.{operation}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        json!({"args": args, "result": result})
    };
    let args = json!({"bin": bin});
    let default = read("getDataDir", args.clone());
    assert_eq!(
        default["result"],
        json!(root.canonicalize().unwrap().join("rustfs/data"))
    );
    let path = root.join("RustFS volume 目录 '");
    fs::create_dir(&path).unwrap();
    let path = path.canonicalize().unwrap();
    assert_eq!(
        app.picked_service_data_directory("rustfs", &bin, &path)
            .unwrap(),
        path
    );
    assert_eq!(read("getDataDir", args)["result"], json!(path));
    assert!(
        app.request(
            "rustfs.ext.getDataDir",
            &json!({"bin": bin, "path": path}).to_string()
        )
        .is_err()
    );
    assert!(
        app.request(
            "rustfs.ext.setDataDir",
            &json!({"bin": bin, "path": path}).to_string()
        )
        .is_err()
    );
    let web = read("webUrl", json!({}));
    assert!(web["result"].is_null());
    json!({"getDataDir": default, "webUrl": web})
}
