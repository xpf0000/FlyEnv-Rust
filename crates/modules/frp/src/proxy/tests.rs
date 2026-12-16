use super::*;

const EN: Lang = Lang(false);
fn tcp_row() -> ProxyRow {
    ProxyRow {
        name: "web".into(),
        kind: "tcp".into(),
        local_port: 8081,
        remote_port: 6080,
        ..Default::default()
    }
}

fn https_row() -> ProxyRow {
    ProxyRow {
        kind: "https".into(),
        local_ip: "::1".into(),
        custom_domains: vec![" example.test ".into()],
        crt_path: r"C:\certs\web.crt".into(),
        key_path: r"C:\certs\web.key".into(),
        ..tcp_row()
    }
}

#[test]
fn certificate_paths_ipv6_and_extended_plugin_round_trip() -> Result<()> {
    let row = https_row();
    let content = edit("", None, Some(row.clone()), EN)?;
    let doc = content.parse::<Table>().unwrap();
    assert_eq!(
        doc["proxies"][0]["plugin"]["localAddr"].as_str(),
        Some("[::1]:8081")
    );
    let parsed = &parse(&content, EN)?[0];
    assert_eq!(parsed.crt_path, row.crt_path);
    assert_eq!(parsed.local_ip, "::1");
    assert_eq!(parsed.custom_domains, ["example.test"]);
    assert_eq!(parsed.remote_port, 0);
    let custom = format!(
        "{}extra = 42\n",
        content.replace(
            "hostHeaderRewrite = \"::1\"",
            "hostHeaderRewrite = 'custom'"
        )
    );
    let changed = edit(
        &custom,
        Some("web"),
        Some(ProxyRow {
            local_ip: "localhost".into(),
            ..row.clone()
        }),
        EN,
    )?;
    assert!(changed.contains("hostHeaderRewrite = 'custom'"));
    assert!(changed.contains("extra = 42"));
    let reset = ProxyRow {
        crt_path: String::new(),
        key_path: String::new(),
        ..row
    };
    assert_eq!(
        edit(&changed, Some("web"), Some(reset), EN)
            .unwrap_err()
            .code,
        "customPlugin"
    );
    Ok(())
}

#[test]
fn quoted_comments_multiline_domains_and_crlf() -> Result<()> {
    let input = "[[proxies]] # site\r\nname = 'web' # identifier\r\ntype = 'http'\r\nlocalPort = 8080\r\ncustomDomains = [\r\n  'example.test',\r\n]";
    let mut row = parse(input, EN)?.remove(0);
    assert_eq!(row.name, "web");
    assert_eq!(row.custom_domains, ["example.test"]);
    row.name = "preview".into();
    let output = edit(input, Some("web"), Some(row), EN)?;
    assert!(output.contains("# site\r\n"));
    assert!(output.contains("# identifier\r\n"));
    assert!(!output.replace("\r\n", "").contains('\n'));
    assert!(!output.contains("\r\r"));
    Ok(())
}

#[test]
fn neighboring_tables_and_extra_fields_survive_edits() -> Result<()> {
    let neighbor = "# visitor settings\n[[visitors]]\nname = 'desktop'\ntype = 'stcp'\n";
    let input = format!(
        "serverPort = 7000\n[[proxies]]\nname = 'web'\ntype = 'tcp'\nlocalPort = 8080\nremotePort = 6080\ntransport.useEncryption = true\n{neighbor}"
    );
    let output = edit(&input, Some("web"), Some(tcp_row()), EN)?;
    assert_eq!(parse(&output, EN)?[0].local_port, 8081);
    assert_eq!(
        output.parse::<Table>().unwrap()["proxies"][0]["transport"]["useEncryption"].as_bool(),
        Some(true)
    );
    assert!(output.ends_with(neighbor));
    assert_eq!(edit(&output, Some("web"), Some(tcp_row()), EN)?, output);
    assert_eq!(
        edit(&output, Some("web"), Some(https_row()), EN)
            .unwrap_err()
            .code,
        "changeTypeInFile"
    );
    assert_eq!(
        edit(&output, Some("web"), None, EN)?,
        format!("serverPort = 7000\n{neighbor}")
    );
    Ok(())
}

#[test]
fn rejects_ambiguous_edits_and_allows_unknown_deletion() -> Result<()> {
    let unknown = "[[proxies]]\nname='web'\ntype='tcp'\nplugin.type='other'\n";
    assert!(!parse(unknown, EN)?[0].editable);
    assert_eq!(
        edit(unknown, Some("web"), Some(tcp_row()), EN)
            .unwrap_err()
            .code,
        "editInFile"
    );
    assert_eq!(
        edit(unknown, None, Some(tcp_row()), EN).unwrap_err().code,
        "proxyExists"
    );
    assert_eq!(edit(unknown, Some("web"), None, EN)?, "");
    assert_eq!(
        edit(&unknown.repeat(2), Some("web"), None, EN)
            .unwrap_err()
            .code,
        "duplicateProxies"
    );
    assert_eq!(
        edit("proxies=[{name='web'}]", Some("web"), None, EN)
            .unwrap_err()
            .code,
        "editTomlInFile"
    );
    assert_eq!(
        edit("proxies=3", Some("web"), None, EN).unwrap_err().code,
        "invalidProxyArray"
    );
    let split = "[[proxies]]\nname='web'\n[[visitors]]\nname='user'\n[proxies.extra]\nvalue=true\n";
    assert!(edit(split, Some("web"), None, EN).is_err());
    Ok(())
}

#[test]
fn localized_validation_and_protocol_rules() -> Result<()> {
    let row: ProxyRow = serde_json::from_str(r#"{"name":"web","localPort":0}"#).unwrap();
    assert_eq!(row.kind, "tcp");
    for (lang, msg) in [(EN, "Local port must be"), (Lang(true), "本地端口必须是")] {
        assert!(
            row.clone()
                .normalize(lang)
                .unwrap_err()
                .message
                .contains(msg)
        );
    }
    for (row, code) in [
        (
            ProxyRow {
                name: "name/".into(),
                ..tcp_row()
            },
            "invalidName",
        ),
        (
            ProxyRow {
                local_ip: "a b".into(),
                ..tcp_row()
            },
            "invalidIp",
        ),
        (
            ProxyRow {
                remote_port: 65536,
                ..tcp_row()
            },
            "portRange",
        ),
        (
            ProxyRow {
                kind: "udp".into(),
                custom_domains: vec!["test".into()],
                ..tcp_row()
            },
            "domainsUnsupported",
        ),
        (
            ProxyRow {
                kind: "http".into(),
                ..tcp_row()
            },
            "domainRequired",
        ),
        (
            ProxyRow {
                custom_domains: vec!["https://test".into()],
                ..https_row()
            },
            "invalidDomain",
        ),
        (
            ProxyRow {
                key_path: String::new(),
                ..https_row()
            },
            "certPair",
        ),
        (
            ProxyRow {
                kind: "http".into(),
                ..https_row()
            },
            "certNeedsHttps",
        ),
        (
            ProxyRow {
                kind: "tcpmux".into(),
                custom_domains: vec!["test".into()],
                multiplexer: "unknown".into(),
                ..tcp_row()
            },
            "muxProtocol",
        ),
    ] {
        assert_eq!(row.normalize(EN).unwrap_err().code, code);
    }
    let mux = ProxyRow {
        kind: "tcpmux".into(),
        custom_domains: vec!["test".into()],
        ..tcp_row()
    };
    let output = edit("", None, Some(mux), EN)?;
    assert_eq!(parse(&output, EN)?[0].multiplexer, "httpconnect");
    assert!(!output.contains("remotePort"));
    Ok(())
}
