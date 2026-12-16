use flyenv_shared::{Error, Result};
use serde_json::{Value, json};

const PORTS: [(&str, &str, u16); 8] = [
    ("nginx", "httpPort", 80),
    ("nginx_ssl", "httpsPort", 443),
    ("apache", "apachePort", 80),
    ("apache_ssl", "apacheHttpsPort", 443),
    ("caddy", "caddyPort", 80),
    ("caddy_ssl", "caddyHttpsPort", 443),
    ("frankenphp", "frankenphpPort", 80),
    ("frankenphp_ssl", "frankenphpHttpsPort", 443),
];
const TOMCAT: [(&str, &str, u16); 2] = [
    ("tomcat", "tomcatPort", 80),
    ("tomcat_ssl", "tomcatHttpsPort", 443),
];
const DETAILS: [&str; 8] = [
    "url",
    "projectName",
    "projectPort",
    "startCommand",
    "envFile",
    "phpVersionFull",
    "mark",
    "bookmark",
];

pub(super) fn required<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Error::new("argument", format!("Missing {key}")))
}

fn normalize(name: &str) -> Result<String> {
    let url = if name.contains("http") {
        name.to_owned()
    } else {
        format!("https://{name}")
    };
    url::Url::parse(&url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .ok_or_else(|| Error::new("host", format!("Invalid site name: {name}")))
}

fn copy(from: &Value, field: &str, to: &mut Value, key: &str) {
    if let Some(value) = from.get(field) {
        to[key] = value.clone();
    }
}

pub(super) fn draft(current: Option<&Value>, args: &Value) -> Result<Value> {
    let mut site = if let Some(existing) = current {
        let mut site = existing.clone();
        let fields = site
            .as_object_mut()
            .ok_or_else(|| Error::new("host", "Invalid site record"))?;
        fields.remove("id");
        // Send only metadata explicitly patched. The provider retains legacy fields in place.
        fields.remove("details");
        if let Some(name) = args.get("name") {
            site["name"] = json!(normalize(name.as_str().unwrap_or_default())?);
        }
        for field in DETAILS {
            copy(args, field, &mut site["details"], field);
        }
        site
    } else {
        let name = required(args, "name")?;
        let root = required(args, "root")?;
        json!({
            "name":name, "alias":"", "root":root, "httpPort":80, "httpsPort":443,
            "useSsl":true, "autoSsl":true, "cert":"", "key":"", "phpBin":null,
            "reverseProxy":[], "nginxRewrite":"",
            "details":{
                "url":args.get("url").filter(|v| !v.is_null()).cloned().unwrap_or_else(||json!(format!("http://{name}"))),
                "mark":"","bookmark":"","envFile":"","projectName":"","projectPort":0,
                "phpVersionFull":"","startCommand":"","tomcatPort":80,"tomcatHttpsPort":443
            }
        })
    };
    for field in ["root", "alias", "phpVersion", "reverseProxy"] {
        copy(args, field, &mut site, field);
    }
    if args.get("phpVersion").is_some() {
        site["phpBin"] = Value::Null;
    }
    copy(args, "useSSL", &mut site, "useSsl");
    copy(args, "autoSSL", &mut site, "autoSsl");
    copy(&args["ssl"], "cert", &mut site, "cert");
    copy(&args["ssl"], "key", &mut site, "key");
    copy(&args["nginx"], "rewrite", &mut site, "nginxRewrite");
    for (source, dest, _) in PORTS {
        copy(&args["port"], source, &mut site, dest);
    }
    for (source, dest, _) in TOMCAT {
        copy(&args["port"], source, &mut site["details"], dest);
    }
    Ok(site)
}

pub(super) fn serialize(site: &Value, mask: bool, full: bool) -> Value {
    let details = &site["details"];
    let mut host = json!({
        "id":site["id"],"name":site["name"],"alias":site["alias"],"type":"php",
        "root":site["root"],"useSSL":site["useSsl"],"port":{},
        "ssl":{"cert":site["cert"],"key":if mask{json!("******")}else{site["key"].clone()}}
    });
    for (source, dest, default) in PORTS {
        host["port"][source] = site.get(dest).cloned().unwrap_or_else(|| json!(default));
    }
    for (source, dest, default) in TOMCAT {
        host["port"][source] = details.get(dest).cloned().unwrap_or_else(|| json!(default));
    }
    copy(site, "phpVersion", &mut host, "phpVersion");
    copy(site, "autoSsl", &mut host, "autoSSL");
    for field in DETAILS {
        if full || !matches!(field, "phpVersionFull" | "mark" | "bookmark") {
            copy(details, field, &mut host, field);
        }
    }
    if full {
        host["nginx"] = json!({"rewrite":site["nginxRewrite"].as_str().unwrap_or_default()});
        copy(site, "reverseProxy", &mut host, "reverseProxy");
    }
    host
}

// MCPTools.serializeSite exposes only these metadata fields, even for
// projects that carry additional runtime state in host.json.
pub(super) fn listed(site: &Value, mask: bool) -> Value {
    let mut out = json!({});
    for field in [
        "id",
        "name",
        "alias",
        "type",
        "phpVersion",
        "useSSL",
        "autoSSL",
        "url",
        "root",
        "projectName",
        "projectPort",
        "startCommand",
        "port",
        "envFile",
    ] {
        copy(site, field, &mut out, field);
    }
    if !mask {
        copy(site, "ssl", &mut out, "ssl");
    } else if site["ssl"].is_object() {
        out["ssl"] = json!({"key":"******"});
        copy(&site["ssl"], "cert", &mut out["ssl"], "cert");
    }
    out
}
