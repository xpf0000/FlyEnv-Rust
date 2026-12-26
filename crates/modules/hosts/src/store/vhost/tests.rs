use super::*;

#[test]
fn directives_are_rebuilt_and_cannot_override_engine_boundaries() {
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

#[test]
fn snapshots_survive_another_template_change_and_config_is_bound_to_a_registration() -> Result<()> {
    let data = tempfile::tempdir()?;
    let root = data.path().canonicalize()?;
    let sites = Sites::open(&root)?;
    let template = || Target {
        engine: Engine::Nginx,
        site: None,
        ssl: Some(false),
    };
    let save = |target: Target, revision: &str, text: &str| {
        sites.save_vhost(Save {
            target,
            revision: revision.into(),
            text: text.into(),
        })
    };
    let first = sites.read_vhost(template())?;
    assert_eq!(first.default_text, first.file.text);
    let custom = save(template(), &first.file.revision, "index new.html;")?;
    assert!(save(template(), &first.file.revision, "index broken.html;").is_err());
    let draft = |port: u16| {
        serde_json::from_value::<SiteDraft>(json!({
            "name":"same.test","alias":"","root":root,"httpPort":port,"httpsPort":0,"useSsl":false,
            "cert":"","key":"","phpBin":null
        }))
        .unwrap()
    };
    let one = sites.save(&sites.list()?.revision, None, draft(18763))?;
    let id = one.items[0].id.clone();
    save(template(), &custom.file.revision, "index other.html;")?;
    let both = sites.save(&one.revision, None, draft(18764))?;
    let other = &both.items[0].id;
    let engine = Engine::Nginx;
    let load = || sites.for_web_server(engine, |_| false);
    let list = load()?;
    assert_eq!(list.directives(&id, engine), "index new.html;\n");
    assert_eq!(list.directives(other, engine), "index other.html;\n");
    let target = |revision: &str| Target {
        engine,
        site: Some(Registration {
            id: id.clone(),
            revision: revision.into(),
        }),
        ssl: None,
    };
    assert!(sites.read_vhost(target(&one.revision)).is_err());
    let file = sites.read_vhost(target(&both.revision))?.file;
    let edited = save(target(&both.revision), &file.revision, "index site.html;")?;
    assert!(
        save(
            target(&both.revision),
            &edited.file.revision,
            "index site.html;\nlisten 8080;"
        )
        .is_err()
    );
    let mut renamed = draft(18763);
    renamed.name = "renamed.test".into();
    let next = sites.save(&both.revision, Some(&id), renamed)?;
    assert!(
        save(
            target(&both.revision),
            &edited.file.revision,
            "index stale.html;"
        )
        .is_err()
    );
    let rendered = load()?;
    assert_eq!(rendered.directives(&id, engine), "index site.html;\n");
    assert_eq!(rendered.directives(other, engine), "index other.html;\n");
    assert!(
        crate::render_nginx(&rendered, None, |_| unreachable!())
            .text
            .include
            .contains("    index site.html;")
    );
    let foreign = sites.for_web_server(Engine::Apache, |_| false)?;
    assert!(
        !foreign
            .directives(&id, Engine::Apache)
            .contains("site.html")
    );
    #[cfg(unix)]
    {
        let duplicate = root.join("duplicate");
        std::fs::hard_link(&edited.file.path, &duplicate)?;
        assert!(load().is_err());
        assert!(sites.read_vhost(target(&next.revision)).is_err());
        std::fs::remove_file(duplicate)?;
    }
    sites.remove(&next.revision, &id)?;
    #[cfg(unix)]
    assert!(!file.path.exists());
    assert!(sites.read_vhost(target(&next.revision)).is_err());
    assert_eq!(load()?.directives(other, engine), "index other.html;\n");
    Ok(())
}
