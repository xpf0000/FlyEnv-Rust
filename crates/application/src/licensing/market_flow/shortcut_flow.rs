//! The archived JS is never executed. Use the production parser and registry,
//! an isolated application home and no Finder or Terminal side effects.
use super::*;

pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    const KEY: &str = "command-shortcuts";
    let root = base.join("data");
    let app = open(&root)?;
    let package = fs::read(base.join("shortcuts-package"))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    let artifact = format!("{url}/demo.flyenv-plugin");
    let catalog = json!({"plugins":[{"id":KEY,"name":"Command Shortcuts","apiVersion":1,"version":"0.1.3",
      "artifact":{"url":artifact,"sha256":digest}}]});
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"), catalog.to_string())?;
    let request = json!({"id":KEY,"version":"0.1.3","apiVersion":1,"source":"official","sha256":digest,"artifactUrl":artifact});
    let read = |app: &AppContext| {
        call(
            app,
            "plugins.shortcuts",
            json!({"method":"read","input":null}),
        )
    };
    let write = |app: &AppContext, input: &Value| {
        call(
            app,
            "plugins.shortcuts",
            json!({"method":"write","input":input}),
        )
    };
    assert!(read(&app).is_err());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    assert_eq!(call(&app, "plugins.install", request.clone())?, true);
    assert_eq!(
        call(&app, "plugins.catalog", json!({}))?["items"][0]["executable"],
        true
    );
    assert_eq!(read(&app)?, json!({"version":1,"folders":[]}));
    let saved = json!({"version":1,"folders":[{"id":"one","name":"test","path":base,"commands":[{"id":"two","description":"sample","command":"pwd\nls"}]}]});
    write(&app, &saved)?;
    assert!(write(&app, &json!({"version":1,"folders":[null]})).is_err());
    assert_eq!(read(&app)?, saved);
    assert_eq!(
        call(
            &app,
            "plugins.shortcuts",
            json!({"method":"validateDirectory","input":{"path":base}})
        )?,
        true
    );
    for method in ["openTerminal", "openPath"] {
        let e = call(
            &app,
            "plugins.shortcuts",
            json!({"method":method,"input":{"path":base.join("missing")}}),
        )
        .unwrap_err();
        assert_eq!(e.code, "invalidDirectory");
    }
    assert!(call(&app, "plugins.shortcuts", json!({"method":"unknown"})).is_err());
    assert_eq!(
        call(&app, "plugins.toggle", json!({"id":KEY,"enabled":false}))?,
        true
    );
    assert!(read(&app).is_err() && write(&app, &saved).is_err());
    app.shutdown()?;
    drop(app);
    let app = open(&root)?;
    assert!(read(&app).is_err());
    assert_eq!(
        call(&app, "plugins.toggle", json!({"id":KEY,"enabled":true}))?,
        true
    );
    assert_eq!(read(&app)?, saved);
    assert_eq!(call(&app, "plugins.install", request)?, true);
    assert_eq!(read(&app)?, saved);
    let file = root.join("flyenv-plugin-command-shortcuts-v1.json");
    fs::write(&file, b"{")?;
    assert!(read(&app).is_err() && write(&app, &saved).is_err());
    assert_eq!(fs::read(&file)?, b"{");
    fs::write(&file, saved.to_string())?;
    let manifest = root.join("plugins/command-shortcuts/0.1.3/plugin.json");
    let raw = fs::read_to_string(&manifest)?;
    fs::write(&manifest, format!("{raw} "))?;
    assert!(read(&app).is_err());
    fs::write(&manifest, raw)?;
    assert_eq!(call(&app, "plugins.uninstall", json!({"id":KEY}))?, true);
    assert!(read(&app).is_err());
    assert_eq!(fs::read_to_string(file)?, saved.to_string());
    app.shutdown()
}
