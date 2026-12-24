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
    let catalog: Value =
        serde_json::from_str(&app.request("tomcat.ext.sites", "{}").unwrap()).unwrap();
    let mut site = flyenv_tomcat::site::Site {
        id: 1,
        name: "example.test".into(),
        root: "/fixture".into(),
        ..Default::default()
    };
    site.tomcat.contexts.push(flyenv_tomcat::site::Context {
        id: "one".into(),
        path: "/".into(),
        doc_base: "/fixture/ROOT".into(),
    });
    let change = flyenv_tomcat::site::Change {
        revision: catalog["revision"].as_str().unwrap().into(),
        action: flyenv_tomcat::site::Action::Add,
        site,
    };
    assert!(
        app.request(
            "tomcat.ext.saveSite",
            &serde_json::to_string(&change).unwrap()
        )
        .is_err()
    );
    assert!(
        app.request("tomcat.ext.sites", r#"{"foreign":true}"#)
            .is_err()
    );
    let base = tempfile::tempdir().unwrap();
    std::fs::create_dir(base.path().join("ROOT")).unwrap();
    let request = json!({"root":base.path()});
    let contexts: Value = serde_json::from_str(
        &app.request("tomcat.ext.appBaseContexts", &request.to_string())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(contexts[0]["path"], "/");
    let target = json!({"id":1,"revision":"missing"});
    let position = json!({"id":1,"revision":"missing","index":0,"isTop":true});
    assert!(
        app.request("tomcat.ext.revealSite", &target.to_string())
            .is_err()
    );
    assert!(
        app.request("tomcat.ext.positionSite", &position.to_string())
            .is_err()
    );
    let qr = json!({"id":1,"revision":"missing","export":false});
    assert!(app.request("tomcat.ext.siteQr", &qr.to_string()).is_err());
    json!({"siteQr":{"args":qr,"result":"data:image/png;base64,fixture"},"revealSite":{"args":target,"result":true},"positionSite":{"args":position,"result":catalog},"appBaseContexts":{"args":request,"result":contexts},"documentTarget":{"args":args,"result":documents},"sites":{"args":{},"result":catalog},"saveSite":{"args":change,"result":catalog}})
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext) -> Value {
    json!({"documentTarget":{"args":{"bin":"fixture"},"result":{
        "directory":"fixture", "server":"server.xml", "web":"web.xml", "accessLog":"access", "consoleLog":"console"
    }}})
}
