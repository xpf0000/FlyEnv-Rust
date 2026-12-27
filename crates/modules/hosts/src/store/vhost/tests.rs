use super::*;

#[test]
fn imported_legacy_fragments_remain_data_not_hand_edited_documents() {
    for (engine, text) in [
        (
            Engine::Nginx,
            "# note\nindex  new.html index.php;\ngzip on;\nclient_max_body_size 10m;",
        ),
        (
            Engine::Apache,
            "DirectoryIndex index.php hello.htm\nLimitRequestBody 200",
        ),
        (Engine::Caddy, "encode zstd gzip"),
        (Engine::Frankenphp, "encode gzip"),
    ] {
        let parsed = engine.parse(text).unwrap();
        assert!(!parsed.contains("# note") && !parsed.contains("  "));
        for extra in [
            "include /etc/file;",
            "listen 80;",
            "AllowOverride All",
            "import foo",
            "php_server",
            "reverse_proxy localhost:1",
        ] {
            assert!(engine.parse(&format!("{text}\n{extra}")).is_err());
        }
    }
    for attempt in [
        "index ../../x.html;",
        "index .hidden.php;",
        "index ${host}.html;",
        "index a.php; listen 80;",
        "index new.html;\nindex dup.htm;",
        "index a.htm;\nclient_max_body_size 1mm;",
        ";",
    ] {
        assert!(Engine::Nginx.parse(attempt).is_err());
    }
    assert!(
        Engine::Apache
            .parse("DirectoryIndex x.php\nLimitRequestBody -1")
            .is_err()
    );
    assert!(Engine::Caddy.parse("encode gzip\nencode zstd").is_err());
}

fn target(engine: Engine, list: &SiteList, id: &str) -> Target {
    Target {
        engine,
        site: Some(Registration {
            id: id.to_owned(),
            revision: list.revision.clone(),
        }),
        ssl: None,
    }
}

fn save(sites: &Sites, target: Target, file: &ConfigFile, text: &str) -> Result<ConfigFile> {
    Ok(sites
        .save_vhost(Save {
            target,
            revision: file.revision.clone(),
            text: text.to_owned(),
        })?
        .file)
}

fn draft(root: &Path, port: u16) -> Result<SiteDraft> {
    serde_json::from_value(json!({
        "name":"same.test", "alias":"", "root":root, "httpPort":port, "httpsPort":0, "useSsl":false,
        "cert":"", "key":"", "phpBin":null
    }))
    .map_err(|error| Error::new("fixture", error))
}

#[test]
fn complete_templates_are_captured_per_id_and_revisions_follow_the_actual_file() -> Result<()> {
    use std::fs;
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let engine = Engine::Nginx;
    let template = || Target {
        engine,
        site: None,
        ssl: Some(false),
    };
    let first = sites.read_vhost(template())?;
    assert_eq!(first.default_text, first.file.text);
    assert!(first.file.text.contains("listen #Port_Nginx#;"));
    let custom = save(
        &sites,
        template(),
        &first.file,
        &first.file.text.replace("index index.php", "index new.html"),
    )?;
    assert!(save(&sites, template(), &first.file, "index broken.html;").is_err());
    let one = sites.save(&sites.list()?.revision, None, draft(&root, 18763)?)?;
    let id = one.items[0].id.clone();
    save(
        &sites,
        template(),
        &custom,
        &custom.text.replace("new.html", "other.html"),
    )?;
    let both = sites.save(&one.revision, None, draft(&root, 18764)?)?;
    let other = &both.items[0].id;
    let current = || target(engine, &both, &id);
    let load = || sites.for_web_server(engine, |_| false);
    assert!(sites.read_vhost(target(engine, &one, &id)).is_err());
    let file = sites.read_vhost(current())?.file;
    assert!(file.text.contains("index new.html"));
    assert!(file.path.ends_with(format!("hosts/vhost/nginx/{id}.conf")));
    let sibling = sites.read_vhost(target(engine, &both, other))?.file;
    assert!(sibling.text.contains("index other.html"));
    assert!(save(&sites, current(), &sibling, "x").is_err());
    let custom = file.text.replace(
        "listen 18763;",
        "listen 127.0.0.1:18765;\n    include custom.conf;\n    add_header X-Owner user;",
    );
    let edited = save(&sites, current(), &file, &custom)?;
    assert_eq!(save(&sites, current(), &edited, &custom)?.text, custom);
    let mut renamed = draft(&root, 18763)?;
    renamed.name = "renamed.test".into();
    let next = sites.save(&both.revision, Some(&id), renamed)?;
    assert!(save(&sites, current(), &edited, "stale").is_err());
    let text = fs::read_to_string(&file.path)?;
    assert!(text.contains("server_name renamed.test;"));
    assert_eq!(fs::read_to_string(&sibling.path)?, sibling.text);
    let rendered = crate::render_nginx(&load()?, None, |_| unreachable!());
    assert!(rendered.ports.contains(&([127, 0, 0, 1], 18765).into()));
    assert!(!rendered.ports.iter().any(|address| address.port() == 18763));
    assert!(rendered.text.include.contains("add_header X-Owner user;"));
    assert!(rendered.text.include.contains("include custom.conf;"));
    let foreign = sites.for_web_server(Engine::Apache, |_| false)?;
    assert!(
        !foreign
            .document(&next.items[1], Engine::Apache)?
            .contains("X-Owner")
    );
    let fresh = || target(engine, &next, &id);
    let opened = sites.read_vhost(fresh())?.file;
    let replacement = root.join("replacement");
    fs::write(&replacement, &opened.text)?;
    fs::rename(&replacement, &file.path)?;
    assert!(save(&sites, fresh(), &opened, "overwritten").is_err());
    #[cfg(unix)]
    {
        let duplicate = root.join("duplicate");
        fs::hard_link(&file.path, &duplicate)?;
        assert!(load().is_err() && sites.read_vhost(fresh()).is_err());
        fs::remove_file(duplicate)?;
    }
    sites.remove(&next.revision, &id)?;
    #[cfg(unix)]
    assert!(!file.path.exists());
    assert!(sites.read_vhost(fresh()).is_err());
    assert_eq!(fs::read_to_string(sibling.path)?, sibling.text);
    Ok(())
}

#[test]
fn opening_only_a_missing_target_repairs_siblings_and_an_ssl_switch_rebuilds() -> Result<()> {
    use std::fs;
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let mut site = draft(&root, 18007)?;
    let list = sites.save(&sites.list()?.revision, None, site.clone())?;
    let id = &list.items[0].id;
    let path = |engine: Engine| sites.directory.path.join(engine.relative(id).unwrap());
    for engine in ENGINES {
        assert!(path(engine).is_file());
        let t = || target(engine, &list, id);
        let file = sites.read_vhost(t())?.file;
        let manual = format!("{}\n# user {}", file.text, engine.name());
        assert_eq!(save(&sites, t(), &file, &manual)?.text, manual);
        assert_eq!(fs::read_to_string(path(engine))?, manual);
    }
    fs::remove_file(path(Engine::Caddy))?;
    fs::remove_file(path(Engine::Apache))?;
    sites.read_vhost(target(Engine::Nginx, &list, id))?;
    assert!(!path(Engine::Caddy).exists());
    let file = sites.read_vhost(target(Engine::Apache, &list, id))?.file;
    assert!(path(Engine::Caddy).is_file());
    assert!(fs::read_to_string(path(Engine::Nginx))?.contains("# user nginx"));
    fs::remove_file(path(Engine::Apache))?;
    assert!(save(&sites, target(Engine::Apache, &list, id), &file, "missing").is_err());
    assert!(!path(Engine::Apache).exists());
    sites.save(&list.revision, Some(id), site.clone())?;
    for engine in ENGINES {
        assert!(!fs::read_to_string(path(engine))?.contains("# user"));
    }
    fs::remove_file(path(Engine::Caddy))?;
    let nginx = path(Engine::Nginx);
    fs::write(&nginx, "# keep")?;
    let same = sites.save(&sites.list()?.revision, Some(id), site.clone())?;
    assert_eq!(fs::read_to_string(&nginx)?, "# keep");
    assert!(path(Engine::Caddy).exists());
    site.use_ssl = true;
    site.https_port = 18447;
    site.cert = root.join("cert.pem");
    site.key = root.join("cert.key");
    fs::write(&site.cert, "cert")?;
    fs::write(&site.key, "key")?;
    sites.save(&same.revision, Some(id), site)?;
    assert!(fs::read_to_string(nginx)?.contains("listen 18447 ssl;"));
    Ok(())
}

#[test]
fn generated_vhosts_fold_in_legacy_fragments_but_never_execute_archives() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let dir = &sites.directory.path;
    std::fs::create_dir_all(dir.join("vhost/managed/nginx"))?;
    let fragment = dir.join("vhost/managed/nginx/42.conf");
    std::fs::write(&fragment, "index migrated.html;\ngzip on;")?;
    std::fs::write(
        dir.join("host.json"),
        json!([{
            "id":42, "name":"old.test", "root":root, "port":{"nginx":18014},
            "flyenvArchivedVhost":{"nginx":"include untrusted.conf;"},
            "flyenvVhost":{"apache":"DirectoryIndex preserved.html"}
        }])
        .to_string(),
    )?;
    let list = sites.list()?;
    let read = |e| {
        sites
            .read_vhost(target(e, &list, "42"))
            .map(|r| r.file.text)
    };
    let text = read(Engine::Nginx)?;
    assert!(
        text.contains("index migrated.html;")
            && text.contains("gzip on;")
            && text.contains("server_name old.test;")
    );
    assert!(!text.contains("untrusted"));
    assert!(read(Engine::Apache)?.contains("DirectoryIndex preserved.html"));
    assert_eq!(
        std::fs::read_to_string(fragment)?,
        "index migrated.html;\ngzip on;"
    );
    Ok(())
}

#[test]
fn caddy_family_repairs_legacy_half_updates_and_keeps_manual_proxies() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let mut project = draft(&root, 18180)?;
    project.use_ssl = true;
    project.caddy_port = Some(19080);
    project.caddy_https_port = Some(19443);
    project.frankenphp_port = Some(20080);
    project.frankenphp_https_port = Some(20443);
    let rules = |n| {
        Some(vec![SiteProxy {
            path: "/api".into(),
            url: format!("http://127.0.0.1:{n}"),
        }])
    };
    let first = sites.save(&sites.list()?.revision, None, project.clone())?;
    let id = &first.items[0].id;
    let engines = [Engine::Caddy, Engine::Frankenphp];
    let read = |e, list: &SiteList| sites.read_vhost(target(e, list, id)).map(|r| r.file);
    for engine in engines {
        let file = read(engine, &first)?;
        let text = file.text.replace(
            "    encode",
            "    reverse_proxy /manual 127.0.0.1:20555\n    encode",
        );
        save(&sites, target(engine, &first, id), &file, &text)?;
    }
    project.reverse_proxy = rules(20101);
    let new = sites.save(&first.revision, Some(id), project.clone())?;
    for engine in engines {
        let file = read(engine, &new)?;
        assert_eq!(file.text.matches(":20101").count(), 2);
        let block = engine.proxy_block(project.reverse_proxy.as_deref().unwrap());
        let i = file.text.rfind(&block).unwrap();
        let mut broken = file.text;
        broken.replace_range(i..i + block.len(), "");
        std::fs::write(file.path, broken)?;
    }
    project.name = "renamed.test".into();
    let repaired = sites.save(&new.revision, Some(id), project.clone())?;
    for engine in engines {
        assert_eq!(read(engine, &repaired)?.text.matches(":20101").count(), 2);
    }
    project.reverse_proxy = rules(20102);
    let changed = sites.save(&repaired.revision, Some(id), project.clone())?;
    for engine in engines {
        let text = read(engine, &changed)?.text;
        assert!(!text.contains(":20101"));
        let (http, https) = text.split_once("https://renamed.test").unwrap();
        for block in [http, https] {
            assert_eq!(block.matches(":20102").count(), 1);
            assert_eq!(block.matches("reverse_proxy /manual").count(), 1);
            assert_eq!(block.matches("#PWS-REVERSE-PROXY-BEGIN#").count(), 1);
        }
    }
    project.reverse_proxy = Some(Vec::new());
    let cleared = sites.save(&changed.revision, Some(id), project)?;
    for engine in engines {
        let text = read(engine, &cleared)?.text;
        assert!(!text.contains("PWS-REVERSE-PROXY") && !text.contains(":20102"));
        assert_eq!(text.matches("reverse_proxy /manual").count(), 2);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn failed_sibling_write_rolls_back_documents_and_registration() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let initial = sites.list()?;
    let templates = root.join("hosts/VhostTemplate");
    std::fs::create_dir(&templates)?;
    std::os::unix::fs::symlink(root.join("hosts/host.json"), templates.join("apache.vhost"))?;
    assert!(
        sites
            .save(&initial.revision, None, draft(&root, 18611)?)
            .is_err()
    );
    assert_eq!(sites.list()?.revision, initial.revision);
    for dir in ["caddy", "nginx", "frankenphp", "rewrite"] {
        assert_eq!(root.join("hosts/vhost").join(dir).read_dir()?.count(), 0);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires FLYENV_ORIGINAL_VHOSTS from tests/parity/verify-original-site-vhosts.mjs"]
fn compare_all_documents_with_the_pinned_generators() -> Result<()> {
    let reference = std::fs::read(std::env::var_os("FLYENV_ORIGINAL_VHOSTS").unwrap())?;
    let data: Value = serde_json::from_slice(&reference).unwrap();
    let base = Path::new("/ORIGINAL");
    for engine in ENGINES {
        for ssl in [false, true] {
            let key = format!("{}{}", engine.name(), if ssl { "SSL" } else { "" });
            assert_eq!(
                engine.default_template(ssl),
                data["templates"][key].as_str().unwrap()
            );
        }
        let original = |scenario: &str| data[scenario]["files"][engine.name()].as_str().unwrap();
        for scenario in ["simple", "secure", "inherited"] {
            let site = site_from(&data[scenario]["row"])?;
            let text = engine.generate(&site, base, |ssl| {
                Ok(engine.default_template(ssl).to_owned())
            })?;
            assert_eq!(text, original(scenario), "{scenario} / {}", engine.name());
        }
        let old = site_from(&data["secure"]["row"])?;
        let new = site_from(&data["changed"]["row"])?;
        let actual = engine.update(
            format!("{}\n# keep this custom line\n", original("secure")),
            &old.draft,
            &new.draft,
        );
        if matches!(engine, Engine::Caddy | Engine::Frankenphp) {
            // User-approved exception to the original edit bug. Compare all
            // other bytes apart from whitespace left by literal removals.
            let proxy = engine.proxy_block(new.draft.reverse_proxy.as_deref().unwrap());
            let rest = |s: &str| {
                s.replace(&proxy, "")
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            assert_eq!(original("changed").matches(&proxy).count(), 1);
            assert_eq!(actual.matches(&proxy).count(), 2);
            assert_eq!(rest(&actual), rest(original("changed")));
            // Upgrade the actual broken document emitted by the original
            // editor, retaining its comments, aliases and per-engine ports.
            let repaired = engine.update(original("changed").to_owned(), &new.draft, &new.draft);
            assert_eq!(rest(&repaired), rest(original("changed")));
            for document in [&actual, &repaired] {
                let sections = crate::caddy::blocks(document);
                assert_eq!(sections.len(), 2);
                for (secure, (start, middle, end)) in [false, true].into_iter().zip(sections) {
                    let header = &document[start..middle];
                    assert!(header.starts_with(&engine.addresses(&new.draft, secure)));
                    assert_eq!(document[middle..end].matches(&proxy).count(), 1);
                }
            }
            assert_eq!(
                engine.update(repaired.clone(), &new.draft, &new.draft),
                repaired
            );
        } else {
            assert_eq!(actual, original("changed"));
        }
    }
    Ok(())
}

#[test]
fn ordinary_edits_keep_other_blocks_and_do_not_join_unbalanced_proxy_markers() -> Result<()> {
    let before = draft(Path::new("/original"), 18081)?;
    let mut after = before.clone();
    after.name = "changed.test".into();
    after.root = PathBuf::from("/new");
    after.reverse_proxy = Some(vec![SiteProxy {
        path: "/api".into(),
        url: "http://127.0.0.1:20101".into(),
    }]);
    for engine in [Engine::Frankenphp, Engine::Caddy] {
        let anchor = if engine == Engine::Caddy {
            "file_server"
        } else {
            "php_server"
        };
        let external = format!(
            "# http://same.test\n(shared) {{\n    {anchor}\n}}\nhttp://same.test.other {{\n    root * \"/keep\"\n    {anchor}\n}}\n"
        );
        let custom = "    reverse_proxy /custom http://same.test:19080\n    handle /nested {\n        root * \"/original\"\n    }\n";
        let content = format!(
            "{external}http://same.test {{\n    root * \"/original\"\n{custom}    {anchor}\n}}\n"
        );
        let edited = engine.update(content, &before, &after);
        assert!(edited.starts_with(&format!(
            "{external}http://changed.test {{\n    root * \"/new\""
        )));
        assert!(edited.contains(custom));
        assert_eq!(edited.matches(":20101").count(), 1);
        let crlf = edited.replace('\n', "\r\n");
        assert_eq!(engine.update(crlf.clone(), &after, &after), crlf);

        let mut tls = after.clone();
        tls.use_ssl = true;
        let broken = format!(
            "http://changed.test {{\n#PWS-REVERSE-PROXY-BEGIN#\n    # user\n    {anchor}\n}}\n"
        );
        let proxy = engine.proxy_block(tls.reverse_proxy.as_deref().unwrap());
        let source = format!("{broken}https://changed.test:443 {{\n{proxy}\n    {anchor}\n}}\n");
        let mut next = tls.clone();
        next.reverse_proxy.as_mut().unwrap()[0].url = "http://127.0.0.1:20102".into();
        let result = engine.update(source, &tls, &next);
        assert!(result.starts_with(&broken));
        assert_eq!(result.matches(":20102").count(), 1);
        assert!(!result.contains(":20101"));
    }
    let nginx = "server\n{\n    root \"/original\";\n    location /other {\n        root \"/original\";\n    }\n}\n";
    let apache =
        "DocumentRoot \"/original\"\n<Directory \"/elsewhere\">\nServerName another.test\n";
    assert_eq!(
        Engine::Nginx.update(nginx.into(), &before, &after),
        nginx.replacen("/original", "/new", 1)
    );
    assert_eq!(
        Engine::Apache.update(apache.into(), &before, &after),
        apache.replace("/original", "/new")
    );
    Ok(())
}

#[test]
fn full_documents_replace_disabled_listeners_and_unreferenced_registration_paths() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let old = root.join("retired");
    std::fs::create_dir(&old)?;
    let list = sites.save(&sites.list()?.revision, None, draft(&old, 18180)?)?;
    let id = &list.items[0].id;
    for engine in ENGINES {
        let t = || target(engine, &list, id);
        let first = sites.read_vhost(t())?.file;
        let next = match engine {
            Engine::Nginx => "server {\n    listen 127.0.0.1:19180;\n    return 200;\n}\n",
            Engine::Apache => "<VirtualHost *:19180>\n    ServerName same.test\n</VirtualHost>\n",
            _ => "http://same.test:19180 {\n    respond 200\n}\n",
        };
        save(&sites, t(), &first, next)?;
    }
    std::fs::remove_dir(&old)?;
    let load = |engine: Engine| sites.for_web_server(engine, |_| false);
    let nginx = crate::render_nginx(&load(Engine::Nginx)?, Some(&root), |_| unreachable!());
    assert!(nginx.ports.contains(&([127, 0, 0, 1], 19180).into()));
    let apache = crate::render_apache(&load(Engine::Apache)?, &root, |_| unreachable!())?;
    assert!(apache.listeners.contains_key(&19180));
    for engine in [crate::CaddyEngine::Caddy, crate::CaddyEngine::FrankenPhp] {
        let config = crate::render_caddy(
            &load(engine.vhost_engine())?,
            engine,
            &root,
            |_| unreachable!(),
        )?;
        assert_eq!(config.http_bindings[id].1, 19180);
        assert!(config.content.contains("respond 200"));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn conflicting_ids_cannot_share_a_complete_vhost() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let bindings = [
        draft(&root, 18101)?.into_row(None, "ABC"),
        draft(&root, 18102)?.into_row(None, "abc"),
    ];
    std::fs::write(
        root.join("hosts/host.json"),
        serde_json::to_vec(&bindings).unwrap(),
    )?;
    let list = sites.list()?;
    let path = root.join("hosts/vhost/nginx/ABC.conf");
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(&path, "include private.conf;")?;
    for key in ["ABC", "abc"] {
        assert!(sites.read_vhost(target(Engine::Nginx, &list, key)).is_err());
    }
    sites.save(&list.revision, Some("ABC"), draft(&root, 18880)?)?;
    let active = sites.for_web_server(Engine::Nginx, |_| false)?;
    assert!(
        !crate::render_nginx(&active, Some(&root), |_| unreachable!())
            .text
            .include
            .contains("private.conf")
    );
    assert!(!sites.export_sites(&|| None)?.contains("private.conf"));
    assert_eq!(std::fs::read_to_string(&path)?, "include private.conf;");
    Ok(())
}

#[test]
fn one_line_template_round_trips_and_remains_usable_for_old_clients() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let t = || Target {
        engine: Engine::Nginx,
        site: None,
        ssl: Some(false),
    };
    let first = sites.read_vhost(t())?.file;
    let custom = "index my-entry.html;\n";
    let edited = save(&sites, t(), &first, custom)?;
    assert_eq!(sites.read_vhost(t())?.file.text, custom);
    assert_eq!(std::fs::read_to_string(edited.path)?, custom);
    let list = sites.save(&sites.list()?.revision, None, draft(&root, 19180)?)?;
    let site = sites.read_vhost(target(Engine::Nginx, &list, &list.items[0].id))?;
    assert!(site.file.text.contains(custom) && site.file.text.contains("listen 19180;"));
    Ok(())
}

#[test]
fn starting_an_older_registry_does_not_apply_a_later_template_or_enable_htaccess() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let mut old = draft(&root, 19091)?;
    old.apache_port = Some(19092);
    let row = old.into_row(None, "older");
    std::fs::write(
        root.join("hosts/host.json"),
        serde_json::to_vec(&[row]).unwrap(),
    )?;
    let t = || Target {
        engine: Engine::Nginx,
        site: None,
        ssl: Some(false),
    };
    let original = sites.read_vhost(t())?.file;
    let customized = original
        .text
        .replace("index index.php", "index future.html");
    save(&sites, t(), &original, &customized)?;
    let list = sites.for_web_server(Engine::Nginx, |_| false)?;
    let old = list.document(&list.items[0], Engine::Nginx)?;
    assert!(old.contains("index index.php") && !old.contains("future.html"));
    assert!(!root.join("hosts/vhost/nginx/older.conf").exists());
    let first = sites
        .read_vhost(target(Engine::Apache, &list, "older"))?
        .file;
    assert!(first.text.contains("Options None") && first.text.contains("AllowOverride None"));
    let present = sites
        .read_vhost(target(Engine::Nginx, &list, "older"))?
        .file;
    assert_eq!(present.text, old);
    let next = sites.save(&list.revision, None, draft(&root, 19191)?)?;
    let other = next.items.iter().find(|s| s.id != "older").unwrap();
    let active = sites.read_vhost(target(Engine::Nginx, &next, &other.id))?;
    assert!(active.file.text.contains("index future.html"));
    Ok(())
}

#[test]
fn caddy_rules_are_updated_per_protocol_and_leave_standalone_documents_alone() -> Result<()> {
    let base = Path::new("/project");
    let rule = |path: &str, port: u16| SiteProxy {
        path: path.into(),
        url: format!("http://127.0.0.1:{port}"),
    };
    let mut first = draft(base, 18081)?;
    first.caddy_port = Some(18180);
    first.caddy_https_port = Some(18443);
    first.reverse_proxy = Some(vec![rule("/one", 21001), rule("/two", 21002)]);
    let mut tls = first.clone();
    tls.use_ssl = true;
    for engine in [Engine::Caddy, Engine::Frankenphp] {
        let make = |d: &SiteDraft| {
            let site = site_from(&d.clone().into_row(None, "multiple"))?;
            engine.generate(&site, base, |ssl| {
                Ok(engine.default_template(ssl).to_owned())
            })
        };
        let serve = if engine == Engine::Caddy {
            "file_server"
        } else {
            "php_server"
        };
        let single = make(&first)?;
        assert_eq!(single.matches("reverse_proxy ").count(), 2);
        assert!(!single.contains("https://same.test"));
        assert_eq!(engine.update(single.clone(), &first, &first), single);

        let mut old = make(&tls)?;
        let block = engine.proxy_block(tls.reverse_proxy.as_deref().unwrap());
        assert_eq!(old.matches(&block).count(), 2);
        old = old.replacen(&block, "", 1);
        let fixed = engine.update(old, &tls, &tls);
        assert_eq!(fixed.matches(&block).count(), 2);
        assert_eq!(engine.update(fixed.clone(), &tls, &tls), fixed);

        let mut next = tls.clone();
        next.reverse_proxy = Some(vec![
            rule("/moved", 22001),
            rule("/two", 22002),
            rule("/three", 22003),
        ]);
        let different = fixed.replacen(":21002", ":21003", 1);
        let moved = engine.update(different, &tls, &next);
        for section in moved.split("https://same.test") {
            assert_eq!(section.matches("reverse_proxy ").count(), 3);
            assert_eq!(section.matches("reverse_proxy /moved ").count(), 1);
            assert_eq!(section.matches("reverse_proxy /three ").count(), 1);
            assert_eq!(section.matches(":22002").count(), 1);
            assert!(!section.contains(":2100") && !section.contains("reverse_proxy /one "));
        }
        let mut one = next.clone();
        one.reverse_proxy = Some(vec![rule("/only", 23001)]);
        let reduced = engine.update(moved, &next, &one);
        assert_eq!(reduced.matches("reverse_proxy ").count(), 2);
        assert_eq!(reduced.matches(":23001").count(), 2);
        assert!(!reduced.contains(":2200"));
        assert_eq!(reduced.matches(serve).count(), 2);
        let mut none = one.clone();
        none.reverse_proxy = None;
        let removed = engine.update(reduced, &one, &none);
        assert_eq!(removed.matches(serve).count(), 2);
        assert!(!removed.contains("PWS-REVERSE-PROXY") && !removed.contains(":23001"));
        let custom = format!(
            "http://same.test:18180 {{\n    reverse_proxy /local localhost:19000\n    {serve}\n}}\n"
        );
        assert_eq!(engine.update(custom.clone(), &tls, &tls), custom);
    }
    Ok(())
}
