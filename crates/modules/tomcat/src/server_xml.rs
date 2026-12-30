use flyenv_shared::{Error, Result};
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::BTreeSet;

const MAX_XML: usize = 1024 * 1024;
const IPV4_LOOPBACK: &str = "127.0.0.1";

pub struct Listeners {
    pub http: Vec<u16>,
    pub https: Vec<u16>,
    pub shutdown: Option<u16>,
}

fn parse(text: &str) -> Result<Document<'_>> {
    if text.len() > MAX_XML {
        return Err(Error::new("xml", "Tomcat XML exceeds one MiB"));
    }
    Document::parse_with_options(
        text,
        ParsingOptions {
            nodes_limit: 24_576,
            ..Default::default()
        },
    )
    .map_err(|error| Error::new("xml", error))
}

fn named(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().namespace().is_none() && node.has_tag_name(name)
}

fn server<'a, 'input>(document: &'a Document<'input>) -> Result<Node<'a, 'input>> {
    let node = document.root_element();
    if named(node, "Server") {
        Ok(node)
    } else {
        Err(Error::new("xml", "server.xml requires a Server element"))
    }
}

fn connectors<'a, 'input>(server: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    server
        .children()
        .filter(|node| named(*node, "Service"))
        .flat_map(|service| service.children())
        .filter(|node| named(*node, "Connector"))
}

fn configured_port(port: &str, offset: u16) -> Result<u16> {
    port.parse::<u16>()
        .ok()
        .filter(|port| *port > 0)
        .and_then(|port| port.checked_add(offset))
        .filter(|port| cfg!(any(windows, target_os = "linux")) || *port >= 1024)
        .ok_or_else(|| {
            Error::new(
                "listen",
                if cfg!(any(windows, target_os = "linux")) {
                    "Expected a fixed Tomcat port from 1 to 65535"
                } else {
                    "Expected a fixed Tomcat port from 1024 to 65535"
                },
            )
        })
}

pub fn listeners(text: &str) -> Result<Listeners> {
    let document = parse(text)?;
    let server = server(&document)?;
    let offset = server
        .attribute("portOffset")
        .unwrap_or("0")
        .parse::<u16>()
        .map_err(|_| Error::new("listen", "Invalid Tomcat portOffset"))?;
    let mut ports = BTreeSet::new();
    let shutdown = match server.attribute("port") {
        Some("-1") => None,
        Some(port) if server.attribute("address") == Some(IPV4_LOOPBACK) => {
            let port = configured_port(port, offset)?;
            ports.insert(port);
            Some(port)
        }
        _ => {
            return Err(Error::new(
                "listen",
                "Set the shutdown address to 127.0.0.1 or disable it with port -1",
            ));
        }
    };
    let mut http = Vec::new();
    let mut https = Vec::new();
    for connector in connectors(server) {
        if connector.attribute("address") != Some(IPV4_LOOPBACK) {
            return Err(Error::new("listen", "Bind Tomcat connectors to 127.0.0.1"));
        }
        if !matches!(
            connector.attribute("protocol"),
            None | Some(
                "HTTP/1.1"
                    | "org.apache.coyote.http11.Http11NioProtocol"
                    | "org.apache.coyote.http11.Http11Nio2Protocol"
            )
        ) {
            return Err(Error::new(
                "connector",
                "Expected a local Tomcat HTTP connector",
            ));
        }
        let port = configured_port(connector.attribute("port").unwrap_or(""), offset)?;
        if !ports.insert(port) {
            return Err(Error::new(
                "listen",
                "Tomcat listening ports must be distinct",
            ));
        }
        match connector.attribute("SSLEnabled").unwrap_or("false") {
            value if value.eq_ignore_ascii_case("false") => http.push(port),
            value
                if value.eq_ignore_ascii_case("true")
                    && connector
                        .children()
                        .any(|child| named(child, "SSLHostConfig")) =>
            {
                https.push(port)
            }
            _ => return Err(Error::new("connector", "Expected Tomcat SSLHostConfig")),
        }
    }
    if http.is_empty() {
        return Err(Error::new(
            "listen",
            "Configure at least one Tomcat HTTP connector",
        ));
    }
    Ok(Listeners {
        http,
        https,
        shutdown,
    })
}

pub fn private_template(shipped: &str) -> Result<String> {
    let document = parse(shipped)?;
    let server = server(&document)?;
    let shutdown = server
        .attribute_node("port")
        .ok_or_else(|| Error::new("xml", "The shipped Server has no shutdown port"))?;
    let mut changes = vec![(shutdown.range_value(), "-1")];
    for connector in connectors(server) {
        let change = connector.attribute_node("address").map_or_else(
            || {
                let position = connector.range().start + "<Connector".len();
                (position..position, " address=\"127.0.0.1\"")
            },
            |attribute| (attribute.range_value(), IPV4_LOOPBACK),
        );
        changes.push(change);
    }
    changes.sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
    let mut configuration = shipped.to_owned();
    for (range, value) in changes {
        configuration.replace_range(range, value);
    }
    listeners(&configuration)?;
    Ok(configuration)
}

pub fn validate_web_xml(text: &str) -> Result<()> {
    let document = parse(text)?;
    if document.root_element().tag_name().name() == "web-app" {
        Ok(())
    } else {
        Err(Error::new("xml", "web.xml requires a web-app element"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = "<?xml version='1.0'?><Server port='8005' portOffset='15'>\n\
        <Service><Connector redirectPort='8443' port='8080'/>\n\
        <!-- <Connector port='444' address='0.0.0.0'/> --></Service>\n\
        <Service><Connector address='0.0.0.0' port='8081'/></Service></Server>";

    #[test]
    fn template_changes_only_active_socket_attributes() {
        let template = private_template(SHIPPED).unwrap();
        assert!(template.contains("port='-1' portOffset='15'"));
        assert!(template.contains("<!-- <Connector port='444' address='0.0.0.0'/> -->"));
        assert!(template.contains("redirectPort='8443' port='8080'"));
        let ports = listeners(&template).unwrap();
        assert_eq!(ports.http, [8095, 8096]);
        assert_eq!(ports.shutdown, None);
        let manual = template.replace("port='-1'", "port='8005' address='127.0.0.1'");
        assert_eq!(listeners(&manual).unwrap().shutdown, Some(8020));
    }

    #[test]
    fn rejects_ambiguous_network_or_unbounded_xml() {
        let template = private_template(SHIPPED).unwrap();
        for draft in [
            template.replace("port='8081'", "port='8080'"),
            template.replace("port='8081'", "port='0'"),
            template.replace("port='8081'", "port='65535'"),
            template.replace("addr", "unrelated"),
            template.replace("redirectPort=", "SSLEnabled='true' redirectPort="),
            template.replace(
                "<Server",
                "<!DOCTYPE Server [<!ENTITY URL SYSTEM 'file:///private/forbidden'>]><Server",
            ),
        ] {
            assert!(listeners(&draft).is_err());
        }
        assert!(validate_web_xml("<web-app xmlns='https://jakarta.ee/xml/ns/jakartaee'/>").is_ok());
        assert!(validate_web_xml("<Server/>").is_err());
    }
}
