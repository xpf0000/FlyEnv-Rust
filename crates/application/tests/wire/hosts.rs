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
    let preset = "location / {\n\ttry_files $uri $uri/ /index.php$is_args$query_string;\n}";
    let args = json!({"revision":initial["revision"],"site":{
        "name":"wire.test","alias":"local.wire.test","root":root,"httpPort":18081,
        "details":{"url":"http://wire.test","mark":"test","bookmark":"","phpVersionFull":"8.3.1","envFile":"","projectName":"preview","projectPort":3000,"startCommand":"","tomcatPort":18080,"tomcatHttpsPort":18443},
        "httpsPort":18443,"apachePort":19081,"apacheHttpsPort":19443,"caddyPort":19082,"frankenphpPort":19083,"reverseProxy":[{"path":"/private*","url":"http://127.0.0.1:19084"}],"useSsl":false,"autoSsl":false,"cert":"","key":"","phpBin":null,"nginxRewrite":preset
    }});
    let saved = call("saveSite", &args);
    assert!(saved.get("hasLegacyWebSites").is_none());
    #[cfg(target_os = "macos")]
    let (templates, custom) = {
        let watch = json!({"site":{"id":saved["items"][0]["id"],"revision":saved["revision"]}});
        let empty = call("siteRewriteFiles", &watch);
        assert_eq!(empty["templates"], json!([]));
        let file = root.join("NginxRewriteTemplate/wire.conf");
        std::fs::write(&file, preset).unwrap();
        let files = call("siteRewriteFiles", &watch);
        assert_eq!(files["templates"][0]["path"], "wire.conf");
        let selection = json!({"path":"wire.conf"});
        let text = call("siteRewriteTemplate", &selection);
        assert_eq!(text, preset);
        assert!(
            app.request(
                "hosts.ext.siteRewriteTemplate",
                r#"{"path":"../hosts/host.json"}"#
            )
            .is_err()
        );
        std::fs::remove_file(file).unwrap();
        (
            json!({"args":watch,"result":files}),
            json!({"args":selection,"result":text}),
        )
    };
    #[cfg(target_os = "macos")]
    let first = {
        let revision = json!({"revision":saved["revision"]});
        let ready = call("siteServices", &revision);
        assert_eq!(ready, json!({"firstSiteReady":true,"tomcatRunning":false}));
        assert_eq!(
            call("siteServices", &json!({"revision":initial["revision"]}))["firstSiteReady"],
            false
        );
        json!({"args":revision,"result":ready})
    };
    assert_eq!(saved["items"][0]["name"], "wire.test");
    assert_eq!(saved["items"][0]["details"], args["site"]["details"]);
    assert_eq!(saved["items"][0]["nginxRewrite"], preset);
    assert_eq!(saved["items"][0]["apachePort"], 19081);
    assert_eq!(saved["items"][0]["caddyPort"], 19082);
    assert_eq!(saved["items"][0]["frankenphpPort"], 19083);
    assert_eq!(saved["items"][0]["reverseProxy"][0]["path"], "/private*");
    assert_eq!(saved["items"][0]["apacheHttpsPort"], 19443);
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let preview = {
        let mut data = call("systemHostsPreview", &json!({}));
        assert!(call("systemHostsPreview", &json!({"manual":false})) == data);
        for invalid in [
            json!({"manual":"yes"}),
            json!({"manual":true,"path":"/other"}),
        ] {
            assert_eq!(
                app.request("hosts.ext.systemHostsPreview", &invalid.to_string())
                    .unwrap_err()
                    .code,
                "argument"
            );
        }
        assert!(data["digest"].as_str().is_some_and(|v| v.len() == 64));
        assert!(
            data["entries"]
                .as_str()
                .is_some_and(|value| value.contains("wire.test"))
        );
        // Never export a developer's live system hosts mappings into wire samples.
        data["content"] = json!("fixture");
        if data["merged"].is_string() {
            data["merged"] = json!("fixture");
        }
        data["digest"] = json!("fixture");
        data
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let preview = json!({"path":"","content":"","digest":"","entries":null,"merged":null,"error":"unsupported_platform"});
    let status = call("systemHostsWriterStatus", &json!({}));
    assert!(status["available"].is_boolean());
    let invalid_ticket = json!({"id":"unknown-test-confirmation"});
    let cancelled = call("cancelSystemHosts", &invalid_ticket);
    assert_eq!(cancelled, false);
    assert!(
        app.request("hosts.ext.commitSystemHosts", &invalid_ticket.to_string())
            .is_err()
    );
    // Production is never enrolled or mutated by this sample. The wire gate obtains the two
    // successful write responses from the same handlers with a separate, unprivileged Unix peer.
    let qr = json!({"id":saved["items"][0]["id"],"revision":saved["revision"],"href":"http://wire.test:18081","export":false});
    let image = call("siteQr", &qr);
    assert!(
        image
            .as_str()
            .is_some_and(|s| s.starts_with("data:image/png;base64,"))
    );
    let target = json!({"id":"stale","revision":saved["revision"]});
    assert!(
        app.request("hosts.ext.revealSite", &target.to_string())
            .is_err()
    );
    let dns = call("siteDnsStatus", &json!({}));
    assert_eq!(dns["domains"], json!(["test"]));
    let resolver = json!({"revision":dns["revision"],"domain":"test"});
    // A renderer cannot pick a path or select a different registration.
    for invalid in [
        json!({"revision":dns["revision"],"domain":"test","path":"/tmp"}),
        json!({"revision":dns["revision"],"domain":"../hosts"}),
        json!({"revision":dns["revision"],"domain":"unrelated.invalid"}),
        json!({"revision":"stale","domain":"test"}),
    ] {
        assert!(
            app.request("hosts.ext.revealSiteResolver", &invalid.to_string())
                .is_err()
        );
    }
    assert!(!dns["available"].as_bool().unwrap());
    // A stale user action must never reach system authorization.
    assert!(
        app.request(
            "hosts.ext.installSiteHelper",
            r#"{"install":true,"revision":"stale"}"#
        )
        .is_err()
    );
    let probe = json!({"install":false});
    let helper = call("installSiteHelper", &probe);
    let request =
        json!({"enabled":false,"writeHosts":false,"ipv6":false,"revision":dns["revision"]});
    let configured = call("configureSiteDns", &request);
    assert_eq!(configured["ipv6"], false);
    assert!(
        app.request("hosts.ext.configureSiteDns", &request.to_string())
            .is_err()
    );
    let applied = call("applySites", &json!({}));
    assert_eq!(applied["revision"], saved["revision"]);
    assert_eq!(call("siteProject", &json!({})), "php");
    let project = call("siteProject", &json!({"project":"tomcat"}));
    assert_eq!(call("siteProject", &json!({})), project);
    let vhost = json!({"engine":"nginx","site":{"id":saved["items"][0]["id"],"revision":applied["revision"]}});
    let source = call("readSiteVhost", &vhost);
    let original = source["file"]["text"].as_str().unwrap();
    assert!(original.contains("server_name ") && original.contains("listen "));
    let text = original.replace("index index.php", "index home.html index.php");
    assert_ne!(text, original);
    let edit = json!({"target":vhost,"revision":source["file"]["revision"],"text":text});
    let updated = call("saveSiteVhost", &edit);
    assert_eq!(updated["file"]["text"], edit["text"]);
    assert!(
        app.request("hosts.ext.saveSiteVhost", &edit.to_string())
            .is_err()
    );
    assert!(
        app.request(
            "hosts.ext.revealSiteVhost",
            r#"{"engine":"nginx","path":"/tmp"}"#
        )
        .is_err()
    );
    let log_kind = call("siteLogKind", &json!({}));
    let request_log = json!({"id":saved["items"][0]["id"], "revision":applied["revision"], "kind":log_kind, "action":"read"});
    let log = call("siteLog", &request_log);
    assert_eq!(log["exists"], false);
    let position =
        json!({"id":saved["items"][0]["id"],"revision":applied["revision"],"isTop":true,"index":0});
    let moved = call("positionSite", &position);
    assert_eq!(moved["items"][0]["isTop"], true);
    assert!(
        app.request("hosts.ext.positionSite", &position.to_string())
            .is_err()
    );
    let copied = call("copySiteMappings", &json!({}));
    assert_eq!(copied, "127.0.0.1     wire.test local.wire.test");
    let exported = call("exportSites", &json!({}));
    let rows: Value = serde_json::from_str(exported.as_str().unwrap()).unwrap();
    assert_eq!(rows[0]["id"], moved["items"][0]["id"]);
    assert_eq!(rows[0]["isTop"], true);
    // No Finder windows in the wire suite. Only fixed destinations are legal.
    for method in ["revealSystemHosts", "revealSiteMappings"] {
        assert!(
            app.request(&format!("hosts.ext.{method}"), r#"{"path":"/tmp"}"#)
                .is_err()
        );
    }
    let remove = json!({"id":saved["items"][0]["id"],"revision":moved["revision"]});
    let removed = call("removeSite", &remove);
    assert_eq!(removed["items"], json!([]));
    let binding =
        json!({"engine":"caddy","protocol":"http","id":"stale","name":"example.test","port":18080});
    let bindings = call("siteBindings", &json!({}));
    assert_eq!(bindings, json!([]));
    let url = call("siteUrl", &binding);
    assert!(url.is_null());
    let authority = call("siteCertificateAuthority", &json!({}));
    let trust = call("siteCertificateTrust", &json!({}));
    assert!(authority.is_null());
    // There was no registration when the isolated app opened. A desktop
    // acknowledgement must not publish the site subsequently created above.
    #[cfg(target_os = "macos")]
    assert_eq!(call("syncSiteHosts", &json!({})), true);
    // This fixture never installs a Helper. An offline Mac has no successful
    // post-install response to serialize. Assert that real error (including
    // suppression of the global installer) and use the inactive wire example.
    let after_helper = if cfg!(target_os = "macos") && dns["helper"] != "otherRoot" {
        let error = app.request("hosts.ext.syncAfterHelper", "{}").unwrap_err();
        assert_eq!(error.code, "siteNetwork");
        json!(false)
    } else {
        call("syncAfterHelper", &json!({}))
    };
    let samples = json!({
        "siteCertificateAuthority":{"args":{},"result":authority},
        "siteCertificateTrust":{"args":{},"result":trust},
        "siteBindings":{"args":{},"result":bindings},
        "siteUrl":{"args":binding,"result":url},
        "systemHostsWriterStatus":{"args":{},"result":status},
        "cancelSystemHosts":{"args":invalid_ticket,"result":cancelled},
        "systemHostsPreview":{"args":{"manual":false},"result":preview},
        "siteQr":{"args":qr,"result":image},
        "openSiteTemplates":{"args":{},"result":true},
        "revealSite":{"args":target,"result":true},
        "syncSiteHosts":{"args":{},"result":true},
        "syncAfterHelper":{"args":{},"result":after_helper},
        "siteDnsStatus":{"args":{},"result":dns},
        "revealSiteResolver":{"args":resolver,"result":true},
        "installSiteHelper":{"args":probe,"result":helper},
        "configureSiteDns":{"args":request,"result":configured},
        "sites":{"args":{},"result":initial},
        "applySites":{"args":{},"result":applied},
        "siteProject":{"args":{"project":"tomcat"},"result":project},
        "readSiteVhost":{"args":vhost,"result":source},
        "saveSiteVhost":{"args":edit,"result":updated},
        "revealSiteVhost":{"args":vhost,"result":true},
        "siteLogKind":{"args":{},"result":log_kind},
        "siteLog":{"args":request_log,"result":log},
        "positionSite":{"args":position,"result":moved},
        "copySiteMappings":{"args":{},"result":copied},
        "exportSites":{"args":{},"result":exported},
        "revealSiteMappings":{"args":{},"result":true},
        "revealSystemHosts":{"args":{},"result":true},
        "saveSite":{"args":args,"result":saved},
        "removeSite":{"args":remove,"result":removed}
    });
    #[cfg(target_os = "macos")]
    let samples = {
        let mut samples = samples;
        assert_eq!(
            call("siteServices", &first["args"])["firstSiteReady"],
            false
        );
        samples["siteServices"] = first;
        samples["siteRewriteFiles"] = templates;
        samples["siteRewriteTemplate"] = custom;
        let inspection = call("siteCertificateStatus", &json!({}));
        assert_eq!(inspection, json!({"trust":"missing","keychain":null}));
        samples["siteCertificateStatus"] = json!({"args":{},"result":inspection});
        samples
    };
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    let samples = {
        let mut samples = samples;
        let revealed = call("revealSiteAuthority", &json!({}));
        assert_eq!(revealed, false);
        assert!(
            app.request("hosts.ext.revealSiteAuthority", r#"{"path":"/tmp"}"#)
                .is_err()
        );
        samples["revealSiteAuthority"] = json!({"args":{},"result":revealed});
        #[cfg(windows)]
        {
            let cancel = json!({"ticket":"unissued","cancel":true});
            assert!(
                app.request("hosts.ext.trustSiteCertificate", &cancel.to_string())
                    .is_err()
            );
            assert!(
                app.request(
                    "hosts.ext.trustSiteCertificate",
                    r#"{"ticket":"x","path":"C:/foreign"}"#
                )
                .is_err()
            );
            samples["trustSiteCertificate"] = json!({"args":cancel,"result":false});
        }
        samples
    };
    samples
}
