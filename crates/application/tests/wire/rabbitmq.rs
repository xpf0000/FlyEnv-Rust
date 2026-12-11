use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let fixture = root.join("rabbit-wire");
    let tools = fixture.join("sbin");
    fs::create_dir_all(&tools).unwrap();
    fs::create_dir(fixture.join("plugins")).unwrap();
    for name in ["erl", "epmd", "rabbitmq-server", "rabbitmqctl"] {
        let bin = tools.join(name);
        fs::write(
            &bin,
            format!(
                "#!/bin/sh\nPATH=\"{}:${{PATH}}\"\nprintf '4.3.5\\n'\n",
                tools.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::write(tools.join("epmd"),"#!/usr/bin/python3\nimport socket,sys\ns=socket.socket();s.bind(('127.0.0.1',int(sys.argv[-1])));s.listen()\nwhile True:\n c,_=s.accept();c.recv(1);c.close()\n").unwrap();
    let bin = tools.join("rabbitmq-server").canonicalize().unwrap();
    app.request("rabbitmq.scan", &json!({"dirs":[tools]}).to_string())
        .unwrap();
    let args = json!({"bin":bin});
    let target: Value = serde_json::from_str(
        &app.request("rabbitmq.ext.documentTarget", &args.to_string())
            .unwrap(),
    )
    .unwrap();
    let web: Value =
        serde_json::from_str(&app.request("rabbitmq.ext.webUrl", "{}").unwrap()).unwrap();
    json!({"documentTarget":{"args":args,"result":target},"webUrl":{"args":{},"result":web}})
}
#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({"documentTarget":{"args":{"bin":"fixture"},"result":{"kind":"fixture","logKind":"fixture:out"}},"webUrl":{"args":{},"result":null}})
}
