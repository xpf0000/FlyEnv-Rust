//! Run only with a disposable root explicitly registered to the v51 test Helper.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, net::ToSocketAddrs, path::PathBuf};

#[test]
#[ignore = "requires explicit authorization and a temporary macOS Helper installation"]
fn live_site_network() {
    let root = PathBuf::from(std::env::var_os("FLYENV_TEST_SITE_NETWORK").unwrap())
        .canonicalize()
        .unwrap();
    assert!(root.starts_with("/private/tmp") && root.join(".disposable-site-network").is_file());
    let host = format!("fe-{}.invalid", std::process::id());
    let alias = format!("alias.{host}");
    let route = PathBuf::from("/private/etc/resolver").join(&host);
    assert!(!route.exists());
    let app = AppContext::open(root.clone()).unwrap();
    let call = |name: &str, args: Value| -> Value {
        serde_json::from_str(
            &app.request(&format!("hosts.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap()
    };
    let status = || call("siteDnsStatus", json!({}));
    let change = |dns: bool, write: bool| {
        let next = call(
            "configureSiteDns",
            json!({"revision":status()["revision"],"enabled":dns,"writeHosts":write,"ipv6":true}),
        );
        assert!(next["error"].is_null(), "{next}");
        next
    };
    assert_eq!(status()["available"], true);
    assert_eq!(status()["writeHosts"], true);
    let sites = call("sites", json!({}));
    let mut args = json!({"revision":sites["revision"],"site":{"root":root,"name":host,"alias":alias,"httpPort":18081,"httpsPort":18443,"useSsl":false,"cert":"","key":"","phpBin":null}});
    let saved = call("saveSite", args.clone());
    let content = || fs::read_to_string("/private/etc/hosts").unwrap();
    assert!(content().contains(&alias));
    let started = change(true, false);
    assert!(!content().contains(&alias));
    assert_eq!(started["running"], true);
    assert!(route.is_file());
    let resolves = |name: &str| {
        (0..40).any(|_| {
            let ok = (name, 18081)
                .to_socket_addrs()
                .is_ok_and(|mut a| a.any(|v| v.ip().is_loopback()));
            if !ok {
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            ok
        })
    };
    assert!(resolves(&host) && resolves(&alias));
    println!("system resolver: primary + alias OK");
    change(true, true);
    let other = tempfile::tempdir().unwrap();
    let isolated = AppContext::open(other.path().to_owned()).unwrap();
    let other_status: Value =
        serde_json::from_str(&isolated.request("hosts.ext.siteDnsStatus", "{}").unwrap()).unwrap();
    assert_eq!(other_status["available"], false);
    let enable =
        json!({"revision":other_status["revision"],"enabled":true,"writeHosts":true,"ipv6":true});
    assert!(
        isolated
            .request("hosts.ext.configureSiteDns", &enable.to_string())
            .is_err()
    );
    isolated.shutdown().unwrap();
    assert!(route.is_file());
    println!("default hosts, DNS only and unrelated root isolation OK");
    assert!(content().contains(&alias));
    args["id"] = saved["items"][0]["id"].clone();
    args["revision"] = saved["revision"].clone();
    args["site"]["alias"] = json!(format!("new.{host}"));
    let updated = call("saveSite", args.clone());
    assert!(!content().contains(&alias) && content().contains(&format!("new.{host}")));
    assert_eq!(status()["installed"], json!([host, format!("new.{host}")]));
    println!("automatic rename and original hosts block OK");
    let replace = |text: String| {
        let preview = call("systemHostsPreview", json!({}));
        let ticket = call(
            "prepareSystemHosts",
            json!({"action":"replace","content":text,"digest":preview["digest"]}),
        );
        let result = call("commitSystemHosts", json!({"id":ticket["id"]}));
        assert_eq!(result["changed"], true);
        assert!(result["warning"].is_null());
    };
    let original = content();
    let extra = format!("{original}\n# FlyEnv test {host}\n");
    replace(extra.clone());
    assert_eq!(content(), extra);
    replace(original.clone());
    assert_eq!(content(), original);
    let preview = call("systemHostsPreview", json!({}));
    let request = call(
        "prepareSystemHosts",
        json!({"action":"sync","digest":preview["digest"]}),
    );
    let receipt = call("commitSystemHosts", json!({"id":request["id"]}));
    assert_eq!(receipt["changed"], false);
    assert!(receipt["warning"].is_null());
    assert!(
        app.request(
            "hosts.ext.commitSystemHosts",
            &json!({"id":request["id"]}).to_string()
        )
        .is_err()
    );
    println!("manual confirmation + consumed ticket OK");
    call(
        "removeSite",
        json!({"id":args["id"],"revision":updated["revision"]}),
    );
    assert!(!route.exists() && !content().contains(&host));
    assert_eq!(status()["running"], false);
    change(false, false);
    println!("remove and stop OK");
    let mut added = args.clone();
    added.as_object_mut().unwrap().remove("id");
    added["revision"] = call("sites", json!({}))["revision"].clone();
    let final_site = call("saveSite", added.clone());
    let both = call(
        "configureSiteDns",
        json!({"enabled":true,"writeHosts":true,"ipv6":false,"revision":status()["revision"]}),
    );
    assert_eq!(both["running"], true);
    assert!(!content().contains(&format!("::1     {host}")));
    assert!(
        !call("systemHostsPreview", json!({}))["entries"]
            .as_str()
            .unwrap()
            .contains("::1")
    );
    let foreign = PathBuf::from("/private/etc/resolver/test");
    if foreign.is_file() {
        let before = fs::read(&foreign).unwrap();
        added["id"] = final_site["items"][0]["id"].clone();
        added["revision"] = final_site["revision"].clone();
        added["site"]["alias"] = json!(format!("{host}.test"));
        call("saveSite", added);
        assert!(status()["error"].is_string());
        assert!(content().contains(&format!("{host}.test")));
        assert_eq!(fs::read(&foreign).unwrap(), before);
        println!("foreign .test preserved and independent hosts publication OK");
    }
    app.shutdown().unwrap();
    assert!(!route.exists() && !content().contains(&host));
    println!("IPv4 only and active cleanup after partial success OK");
}
