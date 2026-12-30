use flyenv_application::AppContext;
use serde_json::{Value, json};

pub fn samples(app: &AppContext) -> Value {
    let sample = |name: &str, args: Value| {
        let actual = app
            .request(&format!("tools.ext.{name}"), &args.to_string())
            .unwrap();
        json!({"args": args, "result": serde_json::from_str::<Value>(&actual).unwrap()})
    };
    let source = tempfile::NamedTempFile::new().unwrap();
    let stat = sample("fileStat", json!({"path": source.path()}));
    let inspect = sample("fileHashes", json!({"id":stat["result"]["id"]}));
    assert_eq!(inspect["result"]["md5"], "d41d8cd98f00b204e9800998ecf8427e");
    let again = sample("fileStat", stat["args"].clone());
    let cancel = sample("cancelFileInfo", json!({"id":again["result"]["id"]}));
    assert_eq!(cancel["result"], true);
    assert!(
        app.request("tools.ext.fileStat", r#"{"path":"/","extra":1}"#)
            .is_err()
    );
    let rsa = if cfg!(target_os = "macos") {
        assert!(
            app.request("tools.ext.startRsa", r#"{"bits":513}"#)
                .is_err()
        );
        let start = sample("startRsa", json!({"bits": 2048}));
        let job = start["result"].clone();
        let mut poll = sample("pollRsa", job.clone());
        for _ in 0..200 {
            if !poll["result"].is_null() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            poll = sample("pollRsa", job.clone());
        }
        // Never include generated keys in the exported wire samples.
        for field in ["publicKey", "privateKey"] {
            assert!(poll["result"][field].as_str().unwrap().ends_with("\r\n"));
            poll["result"][field] = json!("redacted");
        }
        let cancel = sample("cancelRsa", job);
        assert_eq!(cancel["result"], false);
        json!({"startRsa":start,"pollRsa":poll,"cancelRsa":cancel})
    } else {
        json!({
            "startRsa":{"args":{"bits":2048},"result":{"id":1}},
            "pollRsa":{"args":{"id":1},"result":null},
            "cancelRsa":{"args":{"id":1},"result":false}
        })
    };
    let qr = sample(
        "generateQr",
        json!({"text":"FlyEnv", "foreground":"#000000ff", "background":"#ffffffff", "level":"medium"}),
    );
    assert!(
        qr["result"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,iVBOR")
    );
    let favorites = sample("favorites", json!({}));
    let liked = sample(
        "setFavorite",
        json!({"id":"url-parse", "liked":true, "revision":favorites["result"]["revision"]}),
    );
    assert_eq!(liked["result"]["items"], json!(["url-parse"]));
    let base64 = sample(
        "convertBase64",
        json!({"direction":"encode","text":"😀","urlSafe":true}),
    );
    assert_eq!(base64["result"], json!({"text":"8J-YgA"}));
    let url = sample(
        "parseUrl",
        json!({"url":"https://user:pass@localhost:8080/path?tag=first&tag=last&blank="}),
    );
    assert_eq!(
        url["result"]["params"],
        json!([{"name":"tag","value":"last"},{"name":"blank","value":""}])
    );
    let uri = sample(
        "convertUriComponent",
        json!({"direction":"encode","text":"a b+"}),
    );
    assert_eq!(uri["result"], json!({"text":"a%20b%2B"}));
    let signed = sample(
        "jwtSign",
        json!({"algorithm":"none","secret":"","header":"{}","payload":"{}"}),
    );
    assert_eq!(signed["result"]["text"], "e30.e30.");
    let parsed = sample("jwtRead", json!({"header":"e30","payload":"e30"}));
    assert_eq!(parsed["result"]["payload"], "{}");
    let hashes = sample("hashText", json!({"text":"abc"}));
    assert_eq!(
        hashes["result"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["algorithm"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "MD5",
            "SHA1",
            "SHA256",
            "SHA224",
            "SHA512",
            "SHA384",
            "SHA3",
            "RIPEMD160"
        ]
    );
    assert_eq!(
        hashes["result"][0]["hex"],
        "900150983cd24fb0d6963f7d28e17f72"
    );
    assert_eq!(
        hashes["result"][6]["hex"],
        "18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96"
    );
    let unicode_text = "  中文🙂\n\0x  ";
    let encrypted = sample(
        "encryptText",
        json!({"algorithm":"AES","text":unicode_text,"secret":"my secret key"}),
    );
    let encrypted_again = sample(
        "encryptText",
        json!({"algorithm":"AES","text":unicode_text,"secret":"my secret key"}),
    );
    assert_ne!(
        encrypted["result"]["text"],
        encrypted_again["result"]["text"]
    );
    for algorithm in ["AES", "TripleDES", "Rabbit", "RC4"] {
        let encrypted = if algorithm == "AES" {
            encrypted.clone()
        } else {
            sample(
                "encryptText",
                json!({"algorithm":algorithm,"text":unicode_text,"secret":"my secret key"}),
            )
        };
        assert!(
            encrypted["result"]["text"]
                .as_str()
                .unwrap()
                .starts_with("U2FsdGVkX1")
        );
        let decrypted = sample(
            "decryptText",
            json!({"algorithm":algorithm,"text":encrypted["result"]["text"],"secret":"my secret key"}),
        );
        assert_eq!(decrypted["result"], json!({"text":unicode_text}));
    }
    let decrypted = sample(
        "decryptText",
        json!({"algorithm":"AES","text":encrypted["result"]["text"],"secret":"my secret key"}),
    );
    let mime = sample("mimeCatalog", json!({}));
    assert_eq!(mime["result"]["extensions"].as_array().unwrap().len(), 1015);
    assert_eq!(mime["result"]["types"].as_array().unwrap().len(), 1239);
    let custom = sample("customTools", json!({}));
    assert_eq!(custom["result"]["items"], json!([]));
    let custom_change = sample(
        "setCustom",
        json!({
            "id":"docs",
            "label":"Docs",
            "component":"https://example.com/docs",
            "revision":custom["result"]["revision"],
            "delete":false
        }),
    );
    assert_eq!(
        custom_change["result"]["items"][0],
        json!({
            "id":"docs",
            "label":"Docs",
            "component":"https://example.com/docs"
        })
    );
    let json_converter = sample(
        "convertJson",
        json!({"text":"{z:1,a:{y:2,b:3}}","target":"json","sort":"asc"}),
    );
    assert_eq!(json_converter["result"]["detected"], "JSON");
    assert!(
        json_converter["result"]["text"]
            .as_str()
            .unwrap()
            .find("\"b\"")
            .unwrap()
            < json_converter["result"]["text"]
                .as_str()
                .unwrap()
                .find("\"y\"")
                .unwrap()
    );
    let same_format = sample(
        "convertJson",
        json!({
            "text":"<?php return array('items'=>array(1,2),'name'=>'FlyEnv');",
            "target":"php",
            "sort":"none"
        }),
    );
    assert_eq!(same_format["result"]["detected"], "PHP");
    assert!(
        same_format["result"]["text"]
            .as_str()
            .unwrap()
            .contains("\"items\" => array(")
    );
    let integer_keys = sample(
        "convertJson",
        json!({
            "text":"{\"10\":10,\"2\":2,\"z\":1,\"a\":2}",
            "target":"json",
            "sort":"desc"
        }),
    );
    let sorted = integer_keys["result"]["text"].as_str().unwrap();
    assert!(sorted.find("\"2\": 2,").unwrap() < sorted.find("\"10\": 10,").unwrap());
    assert!(sorted.find("\"10\": 10,").unwrap() < sorted.find("\"z\": 1,").unwrap());
    let split = sample("jsonSplit", json!({"width": 430}));
    assert_eq!(split["result"]["width"], 430);
    assert_eq!(
        app.request("tools.ext.jsonSplit", r#"{}"#).unwrap(),
        r#"{"width":430,"hasSavedWidth":true}"#
    );
    let source = tempfile::NamedTempFile::new().unwrap();
    let legacy_id = "11112222333344445555666677778888";
    assert_eq!(legacy_id.len(), 32);
    let backup = json!({"custom":[{"id":legacy_id,"label":"Old docs","component":"https://example.com/old","isCustom":true}], "like":["url-parse",legacy_id,"JsonParse"]});
    std::fs::write(source.path(), backup.to_string()).unwrap();
    let preview = sample(
        "previewLegacyTools",
        json!({"path":source.path(), "builtInIds":["Timestamp","url-parse","url-encode","base64-string-converter"]}),
    );
    assert_eq!(preview["result"]["favorites"], 2);
    let apply = sample(
        "applyLegacyTools",
        json!({"path":source.path(), "revision":preview["result"]["revision"], "sourceRevision":preview["result"]["sourceRevision"], "builtInIds":["Timestamp","url-parse","url-encode","base64-string-converter"]}),
    );
    assert_eq!(
        apply["result"]["favoriteIds"],
        json!(["url-parse", legacy_id, "JsonParse"])
    );
    assert_eq!(apply["result"]["items"][1]["id"], legacy_id);
    let images = tempfile::tempdir().unwrap();
    let input = images.path().join("fixture.png");
    let bad = images.path().join("bad.png");
    let output = images.path().join("output");
    std::fs::create_dir(&output).unwrap();
    // One-pixel, opaque grayscale PNG.
    const PIXEL: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0,
        0, 0, 0, 58, 126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 248, 15, 0, 1, 1, 1,
        0, 177, 56, 246, 20, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    std::fs::write(&input, PIXEL).unwrap();
    std::fs::write(&bad, b"broken").unwrap();
    let config = json!({"format":"png"}).to_string();
    let image_settings = sample("imageCompressSettings", json!({}));
    let image_save = sample("imageCompressSaveSettings", json!({"config":config}));
    let image_list = sample("imageCompressList", json!({"paths":[input,bad,input]}));
    assert_eq!(image_list["result"].as_array().unwrap().len(), 2);
    assert!(image_list["result"][1]["error"].is_null());
    let image_progress = sample("imageCompressProgress", json!({}));
    assert_eq!(image_progress["result"], json!([]));
    let image_scan = sample("imageCompressScan", json!({"paths":[input,bad,input]}));
    assert_eq!(image_scan["result"].as_array().unwrap().len(), 2);
    assert_eq!(image_scan["result"][0]["info"]["width"], 1);
    assert!(image_scan["result"][1]["error"].is_string());
    let image_batch = sample(
        "imageCompressBatch",
        json!({"paths":[input,bad],"directory":output,"overwrite":false,"config":config}),
    );
    assert_eq!(image_batch["result"]["trial"], "started");
    assert!(image_batch["result"]["items"][1]["error"].is_string());
    assert!(output.join("fixture.png").is_file());
    assert_eq!(std::fs::read(&input).unwrap(), PIXEL);
    let image_preview = sample(
        "imageCompressPreview",
        json!({"path":input,"kind":"basic","format":"png","config":config}),
    );
    let exported = output.join("export.png");
    let image_export = sample(
        "imageCompressExport",
        json!({"path":exported,"previewId":image_preview["result"]["previewId"]}),
    );
    assert!(exported.is_file());
    let capture = sample(
        "capturer",
        json!({"action":"load","key":[],"dir":"","name":"","chinese":false}),
    );
    assert_eq!(capture["result"]["name"], "flyenv-capturer-{timestamp}");
    let mut operations = json!({"fileStat":stat,"fileHashes":inspect,"cancelFileInfo":cancel,"generateQr":qr,"capturer":capture,"favorites":favorites,"setFavorite":liked,"convertBase64":base64,"parseUrl":url,"convertUriComponent":uri,"jwtSign":signed,"jwtRead":parsed,"hashText":hashes,"encryptText":encrypted,"decryptText":decrypted,"convertJson":json_converter,"jsonSplit":split,"mimeCatalog":mime,"imageCompressSettings":image_settings,"imageCompressSaveSettings":image_save,"imageCompressList":image_list,"imageCompressProgress":image_progress,"imageCompressScan":image_scan,"imageCompressBatch":image_batch,"imageCompressPreview":image_preview,"imageCompressExport":image_export,"customTools":custom,"setCustom":custom_change,"previewLegacyTools":preview,"applyLegacyTools":apply});
    // Never open system properties or edit a machine environment in the
    // protocol suite. These are schema examples with actual rejection checks.
    let path = r"%SystemRoot%\system32";
    let update = json!({"paths":[path,""],"expectedPath":path});
    operations["envPathList"] = json!({"args":{},"result":{"rawPath":path,
        "list":[{"path":path,"raw":r"C:\Windows\system32","error":false}]}});
    operations["envPathUpdate"] = json!({"args":update,"result":true});
    operations["envPathCheck"] = json!({"args":{"path":path},"result":r"C:\Windows\system32"});
    operations["envPathOpen"] = json!({"args":{"path":path},"result":false});
    operations["openSysdmCpl"] = json!({"args":{},"result":true});
    #[cfg(not(windows))]
    for name in [
        "envPathList",
        "envPathUpdate",
        "envPathCheck",
        "envPathOpen",
        "openSysdmCpl",
    ] {
        let method = format!("tools.ext.{name}");
        assert_eq!(
            app.request(&method, &operations[name]["args"].to_string())
                .unwrap_err()
                .code,
            "platform"
        );
    }
    for payload in [
        r#"{"paths":[]}"#,
        r#"{"paths":[],"expectedPath":"","otherVars":{"KEY":"test"}}"#,
    ] {
        assert!(app.request("tools.ext.envPathUpdate", payload).is_err());
    }
    operations["portHistory"] = sample("portHistory", json!({"value":"8133"}));
    assert_eq!(operations["portHistory"]["result"][0], "8133");
    assert_eq!(
        app.request("tools.ext.getPortPids", r#"{"port":"65536"}"#)
            .unwrap_err()
            .code,
        "argument"
    );
    assert!(
        app.request(
            "tools.ext.stopPortProcesses",
            r#"{"id":0,"pids":[42],"confirmed":true}"#
        )
        .is_err()
    );
    #[cfg(target_os = "macos")]
    let stop;
    #[cfg(not(target_os = "macos"))]
    let stop = json!({"id":1,"pids":[42],"confirmed":true});
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::process::ExitStatusExt;
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut child = std::process::Command::new("/bin/sleep")
            .arg("15")
            .spawn()
            .unwrap();
        let mut result = sample(
            "getPortPids",
            json!({"port":socket.local_addr().unwrap().port().to_string()}),
        );
        let rows = result["result"]["rows"].as_array_mut().unwrap();
        assert!(rows.iter().any(|r| r["pid"] == std::process::id()));
        rows.retain(|r| r["pid"] == child.id());
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["command"].as_str().unwrap().contains("sleep"));
        // Emit just the fixture. Never include the test runner's other children.
        rows[0]["user"] = json!("fixture");
        stop = json!({"id":result["result"]["id"],"pids":[child.id()],"confirmed":true});
        let mut refused = stop.clone();
        refused["confirmed"] = json!(false);
        assert!(
            app.request("tools.ext.stopPortProcesses", &refused.to_string())
                .is_err()
        );
        assert!(child.try_wait().unwrap().is_none());
        operations["getPortPids"] = result;
        operations["stopPortProcesses"] = sample("stopPortProcesses", stop.clone());
        assert_eq!(child.wait().unwrap().signal(), Some(9));
    }
    #[cfg(not(target_os = "macos"))]
    {
        operations["getPortPids"] = json!({"args":{"port":"8133"},"result":{"id":1,"rows":[{"pid":42,"ppid":2,"user":"fixture","command":"fixture"}]}});
        operations["stopPortProcesses"] = json!({"args":stop,"result":true});
    }
    let args = json!({"stop":stop,"cols":80,"rows":24,"resumeOnly":true});
    assert!(
        app.request("tools.ext.portSudo", &args.to_string())
            .is_err()
    );
    operations["portSudo"] =
        json!({"args":args,"result":flyenv_terminal::Opened{id:1,pid:Some(42),resumed:true}});
    let ssl = json!({"domains":"*.mydomain.tld\nmydomain.tld","root":"","savePath":output});
    operations["sslMake"] = if cfg!(target_os = "macos") {
        sample("sslMake", ssl)
    } else {
        json!({"args":ssl,"result":"RootCA.crt"})
    };
    operations
        .as_object_mut()
        .unwrap()
        .extend(rsa.as_object().unwrap().clone());
    operations
        .as_object_mut()
        .unwrap()
        .extend(profile_samples().as_object().unwrap().clone());
    operations
}

// Isolate HOME without mutating the environment of the multi-threaded test runner.
#[cfg(target_os = "macos")]
fn profile_samples() -> Value {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tools::profile_child", "--ignored"])
        .env("HOME", &home)
        .env("FLYENV_TEST_PROFILE_HOME", &home)
        .status()
        .unwrap();
    assert!(status.success());
    serde_json::from_slice(&std::fs::read(home.join("samples.json")).unwrap()).unwrap()
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "called in a subprocess with a dedicated temporary HOME"]
fn profile_child() {
    let Some(dir) = std::env::var_os("FLYENV_TEST_PROFILE_HOME") else {
        return;
    };
    let home = std::path::PathBuf::from(dir);
    assert_eq!(std::env::home_dir().unwrap(), home);
    assert_eq!(home.read_dir().unwrap().count(), 0);
    let path = home.join(".zshrc");
    std::fs::write(&path, "# user\n").unwrap();
    let app = AppContext::open(home.join("data")).unwrap();
    let call = |name: &str, args: Value| {
        let response = app
            .request(&format!("tools.ext.{name}"), &args.to_string())
            .unwrap();
        json!({"args":args,"result":serde_json::from_str::<Value>(&response).unwrap()})
    };
    let files = call("systemEnvFiles", json!({}));
    assert_eq!(files["result"]["items"][0], json!(path));
    let read = call("systemEnvRead", json!({"path":path}));
    let doc = &read["result"];
    let save = call(
        "systemEnvSave",
        json!({"path":path,"text":"# changed\n","revision":doc["revision"],"identity":doc["identity"]}),
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "# changed\n");
    assert!(
        app.request("tools.ext.systemEnvRead", r#"{"path":"/etc/hosts"}"#)
            .is_err()
    );
    assert!(
        app.request("tools.ext.systemEnvReveal", r#"{"path":"/etc/hosts"}"#)
            .is_err()
    );
    assert!(
        app.request(
            "tools.ext.systemEnvSave",
            r#"{"path":"/etc/profile","text":""}"#
        )
        .is_err()
    );
    // Positive reveal opens Finder and belongs to the interactive test only.
    let data = json!({"systemEnvFiles":files,"systemEnvRead":read,"systemEnvSave":save,
        "systemEnvReveal":{"args":{"path":path},"result":true}});
    std::fs::write(home.join("samples.json"), data.to_string()).unwrap();
}

#[cfg(not(target_os = "macos"))]
fn profile_samples() -> Value {
    let doc = json!({"text":"","identity":"id","revision":"rev","readOnly":false});
    json!({
        "systemEnvFiles":{"args":{},"result":{"items":[]}},
        "systemEnvRead":{"args":{"path":".profile"},"result":doc},
        "systemEnvSave":{"args":{"path":".profile","text":"","identity":"id","revision":"rev"},"result":doc},
        "systemEnvReveal":{"args":{"path":".profile"},"result":true}
    })
}
