#[cfg(target_os = "macos")]
pub(super) fn samples(
    app: &flyenv_application::AppContext,
    root: &std::path::Path,
) -> serde_json::Value {
    use serde_json::{Value, json};
    use std::fs;

    let path = root.canonicalize().unwrap().join("Http Serve 样本");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("index.html"), b"private wire fixture").unwrap();
    let op = |name: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("httpserver.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        json!({"args": args, "result": result})
    };
    let uri = url::Url::from_directory_path(&path).unwrap();
    assert!(
        app.request(
            "httpserver.ext.addDropped",
            &json!({"uris": [uri.as_str()]}).to_string(),
        )
        .is_err()
    );
    assert_eq!(op("list", json!({}))["result"], json!([]));
    app.add_selected_directories("httpserver", std::slice::from_ref(&path))
        .unwrap();
    let target = json!({"path": path});
    let list = op("list", json!({}));
    assert_eq!(list["result"][0]["path"], json!(path));
    assert_eq!(list["result"][0]["run"], true);
    let reveal = op("rootPath", target.clone());
    assert_eq!(reveal["result"], json!(path));
    let url = list["result"][0]["host"][0].clone();
    let png = op("qr", json!({"path": path, "url": url}));
    assert!(
        png["result"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    assert!(
        app.request(
            "httpserver.ext.qr",
            r#"{"path":"missing","url":"https://example.invalid"}"#
        )
        .is_err()
    );
    let stop = op("stop", target.clone());
    assert!(stop["result"][0]["host"].is_null());
    let start = op("start", target.clone());
    assert_eq!(start["result"][0]["run"], true);
    let remove = op("remove", target);
    assert_eq!(remove["result"], json!([]));
    assert!(path.join("index.html").is_file());
    json!({
        "list": list, "start": start, "stop": stop, "remove": remove,
        "qr": png, "rootPath": reveal,
    })
}
