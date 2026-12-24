use super::*;
use roxmltree::{Document, Node};

const REWRITE: &str = "org.apache.catalina.valves.rewrite.RewriteValve";
const ACCESS: &str = "org.apache.catalina.valves.AccessLogValve";

fn managed(node: Node<'_, '_>) -> bool {
    matches!(node.attribute("appFlag"), Some("FlyEnv" | "PhpWebStudy"))
}
// Match Object.assign in ServerXML.ts. Retain each original attribute slice,
// including its namespace prefix and XML character references.
fn inherit(open: &mut String, old: Node<'_, '_>, text: &str, replaced: &[&str]) {
    open.pop();
    for attr in old.attributes() {
        if !replaced.contains(&attr.name()) {
            open.push(' ');
            open.push_str(&text[attr.range()]);
        }
    }
    open.push('>');
}

fn host(site: &Site, previous: Option<Node<'_, '_>>, text: &str, logs: &Path) -> Result<String> {
    let name = site.hostname();
    let mut result = format!(
        r#"<Host name="{name}" appBase="{}" appFlag="FlyEnv" unpackWARs="true" deployOnStartup="true" autoDeploy="true">"#,
        escape(&site.root.to_string_lossy())
    );
    let directory = escape(&logs.join(site.id.to_string()).to_string_lossy());
    let mut access = false;
    if let Some(old) = previous {
        if !managed(old) {
            return Err(invalid("Tomcat site conflicts with a user-managed Host"));
        }
        inherit(
            &mut result,
            old,
            text,
            &[
                "name",
                "appBase",
                "appFlag",
                "unpackWARs",
                "deployOnStartup",
                "autoDeploy",
            ],
        );
        for child in old.children() {
            if child.has_tag_name("Context") {
                let path = child.attribute("path").unwrap_or("");
                if child.attributes().len() == 2
                    && child.attribute("path") == Some("")
                    && child.attribute("docBase") == Some("")
                    && !child.has_children()
                {
                    continue;
                }
                if site
                    .tomcat
                    .contexts
                    .iter()
                    .any(|mapping| mapping.path == path)
                {
                    return Err(invalid("Conflicting inline Tomcat Context"));
                }
            }
            if child.has_tag_name("Valve") {
                if child.attribute("className") == Some(REWRITE) {
                    if managed(child) {
                        continue;
                    }
                    if site.tomcat.rewrite.enabled {
                        return Err(invalid("User-managed Tomcat RewriteValve"));
                    }
                }
                if let Some(class) = child
                    .attribute_node("className")
                    .filter(|attr| attr.value() == ACCESS)
                {
                    access = true;
                    if managed(child) {
                        // Redirect only the owned log directory. Preserve user formatting,
                        // rotation settings, conditions and nested configuration.
                        let span = child.range();
                        if let Some(attr) = child.attribute_node("directory") {
                            let value = attr.range_value();
                            result.push_str(&text[span.start..value.start]);
                            result.push_str(&directory);
                            result.push_str(&text[value.end..span.end]);
                        } else {
                            let at = class.range().start;
                            result.push_str(&text[span.start..at]);
                            result.push_str(&format!(r#"directory="{directory}" "#));
                            result.push_str(&text[at..span.end]);
                        }
                        continue;
                    }
                }
            }
            result.push_str(&text[child.range()]);
        }
    }
    if !access {
        result.push_str(&format!(r#"<Valve appFlag="FlyEnv" className="{ACCESS}" directory="{directory}" prefix="{name}-tomcat_access_log" suffix=".log" pattern="%h %l %u %t &quot;%r&quot; %s %b"/>"#));
    }
    if site.tomcat.rewrite.enabled {
        result.push_str(&format!(
            r#"<Valve appFlag="FlyEnv" className="{REWRITE}"/>"#
        ));
    }
    result.push_str("</Host>");
    Ok(result)
}

fn secure(
    port: u16,
    group: &[&Site],
    previous: Option<Node<'_, '_>>,
    text: &str,
) -> Result<String> {
    let primary = group
        .first()
        .ok_or_else(|| invalid("Missing default Tomcat certificate"))?;
    let mut result = format!(
        r#"<Connector appFlag="FlyEnv" address="127.0.0.1" port="{port}" protocol="org.apache.coyote.http11.Http11NioProtocol" maxThreads="150" SSLEnabled="true" scheme="https" secure="true" defaultSSLHostConfigName="_default_">"#
    );
    if let Some(connector) = previous {
        inherit(
            &mut result,
            connector,
            text,
            &[
                "appFlag",
                "address",
                "port",
                "protocol",
                "maxThreads",
                "SSLEnabled",
                "scheme",
                "secure",
                "defaultSSLHostConfigName",
            ],
        );
        for child in connector.children() {
            if child.has_tag_name("SSLHostConfig") {
                if managed(child) {
                    continue;
                }
                let name = child.attribute("hostName").unwrap_or("_default_");
                if name == "_default_" || group.iter().any(|s| s.hostname() == name) {
                    return Err(invalid("Conflicting user-managed SSLHostConfig"));
                }
            }
            result.push_str(&text[child.range()]);
        }
    }
    for (name, site) in std::iter::once(("_default_".to_string(), *primary))
        .chain(group.iter().map(|s| (s.hostname(), *s)))
    {
        let mut config = format!(
            r#"<SSLHostConfig appFlag="FlyEnv" hostName="{name}" sslProtocol="TLS" certificateVerification="false">"#
        );
        if let Some(old) = previous.and_then(|node| {
            node.children().find(|child| {
                child.has_tag_name("SSLHostConfig")
                    && managed(*child)
                    && child.attribute("hostName").unwrap_or("_default_") == name
            })
        }) {
            inherit(
                &mut config,
                old,
                text,
                &[
                    "appFlag",
                    "hostName",
                    "sslProtocol",
                    "certificateVerification",
                ],
            );
            for child in old.children().filter(|n| !n.has_tag_name("Certificate")) {
                config.push_str(&text[child.range()]);
            }
        }
        result.push_str(&config);
        result.push_str(&format!(r#"<Certificate certificateFile="{}" certificateKeyFile="{}" type="RSA"/></SSLHostConfig>"#,escape(&site.ssl.cert.to_string_lossy()),escape(&site.ssl.key.to_string_lossy())));
    }
    result.push_str("</Connector>");
    Ok(result)
}

pub(super) fn render(text: &str, hosts: &BTreeMap<String, &Site>, logs: &Path) -> Result<String> {
    let doc = Document::parse(text).map_err(|e| Error::new("xml", e))?;
    let Some(service) = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("Service"))
    else {
        return Err(invalid("Expected Tomcat Service"));
    };
    let Some(engine) = service.children().find(|n| n.has_tag_name("Engine")) else {
        if hosts.is_empty() {
            return Ok(text.into());
        }
        return Err(invalid("Expected Tomcat Engine"));
    };
    let mut changes = Vec::new();
    let mut existing = BTreeSet::new();
    for node in engine.children().filter(|n| n.has_tag_name("Host")) {
        let name = node.attribute("name").unwrap_or("");
        if let Some(site) = hosts.get(name) {
            existing.insert(name);
            changes.push((node.range(), host(site, Some(node), text, logs)?));
        } else if managed(node) {
            changes.push((node.range(), String::new()));
        }
    }
    let mut added = String::new();
    let mut http = BTreeSet::new();
    let mut tls = BTreeMap::<u16, Vec<&Site>>::new();
    for (name, site) in hosts {
        if !existing.contains(name.as_str()) {
            added.push_str(&host(site, None, text, logs)?);
        }
        http.insert(site.port.tomcat);
        if site.use_ssl && site.ssl.cert.is_file() && site.ssl.key.is_file() {
            tls.entry(site.port.tomcat_ssl).or_default().push(site);
        }
    }
    if !added.is_empty() {
        let range = engine.range();
        if let Some(index) = text[range.clone()].rfind("</Engine") {
            let offset = range.start + index;
            changes.push((offset..offset, added));
        } else {
            changes.push((range.end - 2..range.end, format!(">{added}</Engine>")));
        }
    }
    if http.iter().any(|port| tls.contains_key(port)) {
        return Err(invalid("Conflicting Tomcat HTTP and HTTPS ports"));
    }
    for node in service.children().filter(|n| n.has_tag_name("Connector")) {
        let port = node
            .attribute("port")
            .unwrap_or_default()
            .parse::<u16>()
            .map_err(|_| invalid("Invalid Tomcat port"))?;
        let ssl = node
            .attribute("SSLEnabled")
            .is_some_and(|s| s.eq_ignore_ascii_case("true"));
        if http.remove(&port) {
            if ssl {
                return Err(invalid("HTTPS connector occupies Tomcat HTTP port"));
            }
        } else if let Some(group) = tls.remove(&port) {
            if !managed(node) || !ssl {
                return Err(invalid("User connector occupies Tomcat HTTPS port"));
            }
            changes.push((node.range(), secure(port, &group, Some(node), text)?));
        } else if managed(node) {
            if ssl
                && node
                    .children()
                    .any(|n| n.has_tag_name("SSLHostConfig") && !managed(n))
            {
                for child in node
                    .children()
                    .filter(|n| n.has_tag_name("SSLHostConfig") && managed(*n))
                {
                    changes.push((child.range(), String::new()));
                }
            } else {
                changes.push((node.range(), String::new()));
            }
        }
    }
    let mut connectors = String::new();
    for port in http {
        connectors.push_str(&format!(r#"<Connector appFlag="FlyEnv" address="127.0.0.1" port="{port}" protocol="HTTP/1.1" connectionTimeout="60000"/>"#));
    }
    for (port, group) in tls {
        connectors.push_str(&secure(port, &group, None, text)?);
    }
    let at = engine.range().start;
    changes.push((at..at, connectors));
    changes.sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
    let mut result = text.to_owned();
    for (range, replacement) in changes {
        result.replace_range(range, &replacement);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_preserves_host_connector_and_tls_options() {
        let temp = tempfile::tempdir().unwrap();
        let cert = temp.path().join("new.pem");
        std::fs::write(&cert, "fixture").unwrap();
        let site = Site {
            name: "a.test".into(),
            root: temp.path().into(),
            use_ssl: true,
            ssl: Certificate {
                cert: cert.clone(),
                key: cert,
            },
            port: Ports {
                tomcat: 8080,
                tomcat_ssl: 8443,
            },
            ..Default::default()
        };
        let input = r#"<Server><Service><Connector port="8443" SSLEnabled="true" appFlag="FlyEnv" compression="on"><SSLHostConfig appFlag="PhpWebStudy" hostName="a.test" protocols="TLSv1.2" ciphers="HIGH"><Certificate certificateFile="OLD"/><OpenSSLConf/></SSLHostConfig></Connector><Engine><Host appFlag="FlyEnv" name="a.test" workDir="A&amp;B"><Alias>also.test</Alias><Valve className="org.apache.catalina.valves.AccessLogValve" appFlag="FlyEnv" directory='OLD' pattern="my &amp; log" rotatable="false" conditionUnless="skip"/></Host></Engine></Service></Server>"#;
        let hosts = BTreeMap::from([(site.hostname(), &site)]);
        let output = render(input, &hosts, temp.path()).unwrap();
        assert!(!output.contains("OLD"));
        assert_eq!(render(&output, &hosts, temp.path()).unwrap(), output);
        for expected in [
            r#"pattern="my &amp; log" rotatable="false" conditionUnless="skip""#,
            r#"compression="on""#,
            r#"workDir="A&amp;B""#,
            r#"protocols="TLSv1.2""#,
            r#"ciphers="HIGH""#,
            "<OpenSSLConf/>",
            "<Alias>also.test</Alias>",
        ] {
            assert!(output.contains(expected), "{output}");
        }
    }
}
