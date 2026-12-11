use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    let call = |name, args: &Value| -> Value {
        serde_json::from_str(
            &app.request(&format!("hosts.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap()
    };
    let initial = call("sites", &json!({}));
    assert_eq!(initial["items"], json!([]));
    let args = json!({"revision":initial["revision"],"site":{
        "name":"wire.test","alias":"local.wire.test","root":root,"httpPort":18081,
        "httpsPort":18443,"useSsl":false,"cert":"","key":"","phpBin":null
    }});
    let saved = call("saveSite", &args);
    assert_eq!(saved["items"][0]["name"], "wire.test");
    let applied = call("applySites", &json!({}));
    assert_eq!(applied["revision"], saved["revision"]);
    let remove = json!({"id":saved["items"][0]["id"],"revision":applied["revision"]});
    let removed = call("removeSite", &remove);
    assert_eq!(removed["items"], json!([]));
    json!({
        "sites":{"args":{},"result":initial},
        "applySites":{"args":{},"result":applied},
        "saveSite":{"args":args,"result":saved},
        "removeSite":{"args":remove,"result":removed}
    })
}
