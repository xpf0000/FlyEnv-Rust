use flyenv_application::AppContext;
use serde_json::{Value, json};

#[cfg(unix)]
pub(super) fn samples(app: &AppContext) -> Value {
    let bin = "/fixture/bin/catalina.sh";
    let args = json!({"bin":bin});
    let error = app
        .request("tomcat.ext.documentTarget", &args.to_string())
        .unwrap_err();
    assert_eq!(error.code, "selection");
    let error = app
        .request("tomcat.packageCatalog", r#"{"source":"port"}"#)
        .unwrap_err();
    assert_eq!(error.code, "unsupported_capability");
    let documents = flyenv_tomcat::Documents {
        directory: "/fixture/tomcat9".into(),
        server: "fixture:server.xml".into(),
        web: "fixture:web.xml".into(),
        access_log: "fixture:access".into(),
        console_log: "fixture:console".into(),
    };
    json!({"documentTarget":{"args":args,"result":documents}})
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext) -> Value {
    json!({"documentTarget":{"args":{"bin":"fixture"},"result":{
        "directory":"fixture", "server":"server.xml", "web":"web.xml", "accessLog":"access", "consoleLog":"console"
    }}})
}
