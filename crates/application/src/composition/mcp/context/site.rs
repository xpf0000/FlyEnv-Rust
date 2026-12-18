use super::*;

const WEB: [&str; 5] = ["caddy", "nginx", "apache", "frankenphp", "tomcat"];
type Batch = BTreeMap<String, Versions>;

fn raw_site(root: &Path, name: &str) -> Result<Value> {
    // Sites::list deliberately projects only editable Web rows. Context also
    // needs the stored Java and direct-runtime rows, without editing the store.
    let dir = root.join("hosts");
    let missing = || Error::new("missing", format!("Site {name} not found"));
    let path = dir.join("host.json");
    if !path.try_exists()? {
        return Err(missing());
    }
    let file = flyenv_core::files::checked_private_file(&path, &dir)?;
    let document = flyenv_core::files::read_config(&file, &dir)?;
    let rows: Vec<Value> = serde_json::from_str(&document.text)
        .map_err(|_| Error::new("sites", "Invalid site document"))?;
    let site = rows
        .into_iter()
        .find(|site| site["legacyReview"] != true && site["name"] == name)
        .ok_or_else(missing)?;
    if !site["id"].is_u64()
        && !site["id"].as_str().is_some_and(|id| {
            !id.is_empty()
                && id.len() <= 64
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err(Error::new("sites", "Invalid site ID"));
    }
    Ok(site)
}

fn direct(site: &Value) -> bool {
    matches!(site["type"].as_str(), Some("node" | "go" | "python"))
        || site["type"] == "java" && site["subType"] == "springboot"
}
fn tomcat(site: &Value) -> bool {
    site["type"] == "tomcat" || site["type"] == "java" && site["subType"] == "other"
}
fn preferred(site: &Value, versions: &Batch) -> Option<&'static str> {
    if tomcat(site) {
        return Some("tomcat");
    }
    if direct(site) {
        return None;
    }
    WEB.into_iter()
        .find(|flag| versions.get(*flag).is_some_and(|v| !v.running.is_empty()))
        .or_else(|| {
            WEB.into_iter()
                .find(|flag| versions.get(*flag).is_some_and(|v| !v.rows.is_empty()))
        })
        .or(Some(WEB[0]))
}

fn port(site: &Value, server: &str, tls: bool) -> Option<u64> {
    let suffix = if tls { "_ssl" } else { "" };
    let get = |name: &str| site["port"][format!("{name}{suffix}")].as_u64();
    match server {
        "frankenphp" => get(server).or_else(|| get("caddy")),
        _ => get(server),
    }
}
fn url(site: &Value, host: &str, preferred: Option<&str>, tls: bool) -> String {
    let mut base = format!("{}://{host}", if tls { "https" } else { "http" });
    if let Some(n) = preferred.and_then(|flag| port(site, flag, tls))
        && n != 0
        && n != if tls { 443 } else { 80 }
    {
        base.push_str(&format!(":{n}"));
    }
    base
}

fn urls(site: &Value, preferred: Option<&str>) -> Value {
    let name = site["name"].as_str().unwrap_or_default();
    let aliases = site["alias"]
        .as_str()
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let mut urls = Vec::new();
    let mut warnings = Vec::new();
    let tls = site["useSSL"] == true;
    let primary = if direct(site)
        && let Some(n) = site["projectPort"].as_u64().filter(|n| *n != 0)
    {
        let primary = format!("http://127.0.0.1:{n}");
        urls.push(primary.clone());
        if tls {
            warnings.push("Direct project runtimes do not infer HTTPS URLs from projectPort.")
        }
        primary
    } else {
        let mut seen = std::collections::HashSet::new();
        for host in std::iter::once(name).chain(aliases.iter().copied()) {
            if !seen.insert(host) {
                continue;
            }
            urls.push(url(site, host, preferred, false));
            if tls {
                urls.push(url(site, host, preferred, true))
            }
        }
        if !tls
            && !tomcat(site)
            && let Some(custom) = site["url"].as_str().filter(|s| !s.is_empty())
        {
            custom.to_owned()
        } else {
            url(site, name, preferred, tls)
        }
    };
    let mut ssl = json!({"enabled":tls,"autoSSL":site["autoSSL"]==true});
    if let Some(cert) = site["ssl"]["cert"].as_str().filter(|s| !s.is_empty()) {
        ssl["cert"] = json!(cert)
    }
    if site["ssl"]["key"].as_str().is_some_and(|s| !s.is_empty()) {
        ssl["keyMasked"] = json!("******");
    }
    let mut ports = json!({});
    for flag in WEB {
        for suffix in ["", "_ssl"] {
            let key = format!("{flag}{suffix}");
            if let Some(n) = site["port"][&key].as_u64() {
                ports[key] = json!(n)
            }
        }
    }
    let proxies = site["reverseProxy"].as_array().cloned().unwrap_or_default();
    json!({"primaryUrl":primary,"urls":urls,"ssl":ssl,"aliases":aliases,"ports":ports,"reverseProxy":proxies,"warnings":warnings})
}

fn php_match<'a>(site: &Value, installed: &'a Versions) -> Option<&'a Installation> {
    if let Some(bin) = site["phpBin"].as_str().filter(|s| !s.is_empty()) {
        return installed
            .rows
            .iter()
            .find(|item| item.bin == Path::new(bin));
    }
    let code = site["phpVersion"].as_u64().filter(|&n| n > 0)?;
    installed.rows.iter().find(|item| {
        let mut parts = item.version.split('.');
        parts
            .next()
            .zip(parts.next())
            .is_some_and(|(major, minor)| format!("{major}{minor}").parse() == Ok(code))
    })
}
fn runtime(site: &Value, versions: &Batch, groups: &files::Groups) -> Result<Value> {
    let mut warnings = Vec::new();
    let empty = Versions::default();
    let php = versions.get("php").unwrap_or(&empty);
    let item = php_match(site, php);
    if item.is_none() {
        if let Some(n) = site["phpVersion"].as_u64().filter(|&n| n > 0) {
            warnings.push(format!("Configured PHP {n} is not installed."));
        } else if site["phpBin"].as_str().is_some_and(|s| !s.is_empty()) {
            warnings.push("Configured PHP executable is not installed.".into());
        }
    }
    let mut php_info = json!({"configuredVersion":site["phpVersion"],"resolvedVersion":item.map(|i|&i.version),
        "running":item.map_or(!php.running.is_empty(),|i|php.active(i))});
    if let Some(item) = item {
        php_info["bin"] = json!(item.bin);
        files::php(&mut php_info, item);
    }
    let server = preferred(site, versions);
    let web = server.and_then(|flag| versions.get(flag));
    let mut web_info = json!({"preferred":server,"running":web.is_some_and(|v|!v.running.is_empty()),
        "version":web.and_then(Versions::preferred).map(|v|&v.version)});
    if let Some(flag) = server {
        for (key, tls) in [("port", false), ("sslPort", true)] {
            if let Some(n) = port(site, flag, tls) {
                web_info[key] = json!(n)
            }
        }
    }
    let mut row = json!({"useSSL":site["useSSL"]==true});
    for key in ["name", "root", "url", "alias", "envFile"] {
        if let Some(value) = site.get(key) {
            row[key] = value.clone()
        }
    }
    let mut project = json!({});
    for key in ["projectName", "projectPort", "startCommand"] {
        if let Some(value) = site.get(key) {
            row[key] = value.clone();
            project[key] = value.clone();
        }
    }
    let mut result = json!({"site":row,"php":php_info,"webServer":web_info,"managedFiles":groups.site_subset(),"warnings":warnings});
    if site["projectPort"].as_u64().is_some_and(|n| n > 0)
        || ["projectName", "startCommand"]
            .iter()
            .any(|&k| site[k].as_str().is_some_and(|s| !s.is_empty()))
    {
        result["projectRuntime"] = project;
    }
    Ok(result)
}

pub(super) fn resolve(
    registry: &ModuleRegistry,
    root: &Path,
    tool: &str,
    name: &str,
) -> Result<Value> {
    let site = raw_site(root, name)?;
    let mut flags = vec![];
    if tool == "resolve_site_runtime" {
        flags.push("php")
    }
    if tomcat(&site) {
        if tool != "resolve_site_urls" {
            flags.push("tomcat")
        }
    } else if !direct(&site) && tool != "get_managed_file_map" {
        flags.extend(WEB);
    }
    let available = registry.manifests();
    flags.retain(|flag| available.iter().any(|m| m.type_flag == *flag));
    let batch = if flags.is_empty() {
        Batch::new()
    } else {
        versions(registry, &flags)?
    };
    if tool == "resolve_site_urls" {
        return Ok(urls(&site, preferred(&site, &batch)));
    }
    let tomcat_files = if tomcat(&site)
        && let Some(item) = batch.get("tomcat").and_then(Versions::preferred)
    {
        Some(files::service(registry, "tomcat", item)?)
    } else {
        None
    };
    let groups = files::Groups::site(
        root,
        &site,
        tomcat_files.as_ref().and_then(files::Groups::tomcat),
    );
    if tool == "get_managed_file_map" {
        return Ok(
            json!({"scope":"site","identity":{"name":site["name"],"id":site["id"]},"files":groups,"warnings":[]}),
        );
    }
    runtime(&site, &batch, &groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_projects_tomcat_and_tls_fallback() {
        for (kind, subtype) in [
            ("go", ""),
            ("node", ""),
            ("python", ""),
            ("java", "springboot"),
        ] {
            let row = json!({"name":"demo.test","type":kind,"subType":subtype,"projectPort":4321,"useSSL":true});
            assert!(preferred(&row, &Batch::new()).is_none());
            let result = urls(&row, None);
            assert_eq!(result["urls"], json!(["http://127.0.0.1:4321"]));
            assert_eq!(result["warnings"].as_array().unwrap().len(), 1);
        }
        let mut row = json!({"name":"demo.test","type":"java","subType":"other","useSSL":true,
            "port":{"tomcat":8080,"tomcat_ssl":8443,"caddy":80,"caddy_ssl":9443}});
        assert_eq!(preferred(&row, &Batch::new()), Some("tomcat"));
        assert_eq!(
            urls(&row, Some("tomcat"))["primaryUrl"],
            "https://demo.test:8443"
        );
        row["type"] = json!("php");
        assert_eq!(preferred(&row, &Batch::new()), Some("caddy"));
        assert_eq!(
            urls(&row, Some("frankenphp"))["urls"],
            json!(["http://demo.test", "https://demo.test:9443"])
        );
        row["useSSL"] = json!(false);
        row["url"] = json!("http://custom.test");
        assert_eq!(
            urls(&row, Some("nginx"))["primaryUrl"],
            "http://custom.test"
        );
    }
}
