use super::*;

pub(super) fn verify(home: &Path, case: &str) -> Outcome {
    let profile = home.join("Library/Application Support/PhpWebStudy");
    let server = home.join("Library/PhpWebStudy/server");
    fs::create_dir_all(&server)?;
    fs::create_dir_all(&profile)?;
    let dir = profile.join("hosts");
    let file = server.join("host.json");
    let native = dir.join("host.json");
    let user = json!({"moduleOnboardingVersion":1,"server":{},"setup":{
        "hosts":{"write":false,"ipv6":false,"keep":"yes"},"redis":{"dirs":[]}
    }});
    fs::write(profile.join("user.json"), user.to_string())?;
    let mut rows = json!([
        {"id":123,"type":"php","name":"first.test","root":home,"alias":"","useSSL":false,
         "port":{"nginx":19120,"nginx_ssl":0},"nginx":{"rewrite":""},"ssl":{},"future":[1,2]},
        {"id":456,"type":"node","name":"node.test","untouched":"yes","root":home},
        {"id":789,"type":"php","name":"third.test","root":home,"alias":"","useSSL":false,
         "port":{"nginx":19121,"nginx_ssl":0},"nginx":{"rewrite":""},"ssl":{}}
    ]);
    let mut bytes = serde_json::to_vec_pretty(&rows)?;
    match case {
        "site-encrypted" => bytes = fs::read(env::var_os("FLYENV_LEGACY_SITE_ENCRYPTED").unwrap())?,
        "site-empty" => bytes = b"  \n ".to_vec(),
        "site-broken" => bytes = b"{invalid".to_vec(),
        "site-bad-parent" => {
            fs::remove_dir(&server)?;
            symlink(home.join("missing"), &server)?;
        }
        "site-hardlink" => {
            fs::write(home.join("external.json"), &bytes)?;
            fs::hard_link(home.join("external.json"), &file)?;
        }
        "site-big" | "site-oversized" => {
            let size = if case == "site-big" {
                6 * 1024 * 1024
            } else {
                flyenv_core::files::MAX_CONFIG as usize - serde_json::to_vec(&rows)?.len() - 28
            };
            rows[1]["large"] = json!("x".repeat(size));
            bytes = serde_json::to_vec(&rows)?;
            assert!(bytes.len() <= flyenv_core::files::MAX_CONFIG as usize);
        }
        "site-nginx-park" => {
            rows[0]["useSSL"] = json!(true);
            rows[0]["ssl"] = json!({"cert":"","key":""});
            rows[0]["port"]["nginx_ssl"] = json!(19125);
            bytes = serde_json::to_vec(&rows)?;
        }
        "site-nginx-review" => {
            rows[0]["legacyReview"] = json!(true);
            bytes = serde_json::to_vec(&rows)?;
        }
        "site-nginx-reserved" => {
            rows[2]["name"] = json!("123");
            bytes = serde_json::to_vec(&rows)?;
        }
        "site-duplicate" => {
            rows[2]["id"] = json!("123");
            bytes = serde_json::to_vec(&rows)?;
        }
        "site-link" => {
            fs::write(home.join("external.json"), &bytes)?;
            symlink(home.join("external.json"), &file)?;
        }
        "site-directory-link" => {
            fs::rename(&server, home.join("external"))?;
            symlink(home.join("external"), &server)?;
        }
        "site-disabled" => {
            fs::write(
                profile.join("site-network.json"),
                r#"{"enabled":false,"writeHosts":true,"ipv6":true}"#,
            )?;
        }
        "site-existing" => {
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("initialized"), "")?;
            let mut prior = rows.clone();
            prior[0]["name"] = json!("native.test");
            fs::write(&native, prior.to_string())?;
        }
        _ => {}
    }
    if !matches!(
        case,
        "site-link" | "site-hardlink" | "site-bad-parent" | "site-pin-restart"
    ) {
        fs::write(&file, &bytes)?;
    }
    assert_eq!(data_dir()?, profile);
    let app = AppContext::open(profile.clone())?;
    let list = app.request("hosts.ext.sites", "{}");
    if matches!(case, "site-bad-parent" | "site-pin-restart") {
        assert!(list.is_err());
        assert!(!file.exists() && !native.exists());
        app.shutdown()?;
        return Ok(());
    }
    assert_eq!(fs::read(&file)?, bytes);
    if matches!(
        case,
        "site-broken" | "site-link" | "site-directory-link" | "site-hardlink" | "site-duplicate"
    ) {
        assert!(flyenv_hosts::read_registry(&profile).is_err());
        assert!(list.is_err());
        assert!(!native.exists());
        assert!(!server.join("app.hosts.txt").exists());
    } else if case == "site-existing" {
        let sites: Value = serde_json::from_str(&list?)?;
        assert_eq!(sites["items"][0]["name"], "native.test");
    } else {
        let sites: Value = serde_json::from_str(&list?)?;
        assert!(!native.exists());
        assert_eq!(
            sites["revision"],
            flyenv_core::files::config_revision(&bytes)
        );
        let dns = call(&app, "hosts.ext.siteDnsStatus", json!({}));
        assert_eq!(dns["writeHosts"], false);
        assert_eq!(dns["ipv6"], false);
        assert_eq!(read(&profile.join("user.json")), user);
        if case == "site-encrypted" {
            assert_eq!(sites["items"][0]["id"], "1731234567890");
            assert_eq!(sites["items"][1]["id"], "park-fixture-0001");
        } else if case == "site-empty" {
            assert_eq!(sites["items"], json!([]));
        } else {
            assert_eq!(sites["items"].as_array().unwrap().len(), 2);
            assert_eq!(sites["items"][0]["name"], "first.test");
            let mappings = fs::read_to_string(server.join("app.hosts.txt"))?;
            assert_eq!(mappings.contains("first.test"), case != "site-nginx-review");
            assert!(!mappings.contains("::1"));
            if case.starts_with("site-nginx-") {
                edit_active(&app, case, &server, &dir, &sites, home)?;
                app.shutdown()?;
                return Ok(());
            }
            if case == "site-nginx" {
                let old = server.join("vhost/nginx/123.conf");
                fs::create_dir_all(old.parent().unwrap())?;
                fs::write(&old, "server { listen 19120; server_name first.test; }")?;
                let result = call(&app, "hosts.ext.applySites", json!({}));
                assert_eq!(result["applyError"], Value::Null);
                let include = server.join("nginx/common/conf/flyenv-sites.conf");
                let content = fs::read_to_string(&include)?;
                assert!(content.contains("third.test") && !content.contains("first.test"));
                assert_eq!(
                    fs::read_to_string(&old)?,
                    "server { listen 19120; server_name first.test; }"
                );
                fs::rename(&old, old.with_file_name("first.test.conf"))?;
                call(&app, "hosts.ext.applySites", json!({}));
                assert!(!fs::read_to_string(&include)?.contains("first.test"));
                fs::rename(
                    old.with_file_name("first.test.conf"),
                    old.with_extension("back"),
                )?;
                call(&app, "hosts.ext.applySites", json!({}));
                assert!(fs::read_to_string(&include)?.contains("first.test"));
            }
            if case == "site-options" {
                let status = call(
                    &app,
                    "hosts.ext.configureSiteDns",
                    json!({
                        "revision":dns["revision"],"writeHosts":false,"ipv6":true,"enabled":false
                    }),
                );
                assert_eq!(status["ipv6"], true);
                let mut expected = user;
                expected["setup"]["hosts"]["ipv6"] = json!(true);
                assert_eq!(read(&profile.join("user.json")), expected);
            }
            let position = json!({"id":"789","index":0,"isTop":true,"revision":sites["revision"]});
            let route = "hosts.ext.positionSite";
            if case == "site-oversized" {
                assert!(app.request(route, &position.to_string()).is_err());
                assert_eq!(fs::read(&file)?, bytes);
            } else if case == "site-conflict" {
                let mut changed = bytes.clone();
                changed.push(b' ');
                fs::write(&file, &changed)?;
                assert!(app.request(route, &position.to_string()).is_err());
                assert_eq!(fs::read(&file)?, changed);
            } else if case == "site-native-race" {
                fs::write(&native, "[]")?;
                assert!(app.request(route, &position.to_string()).is_err());
                assert_eq!(fs::read(&file)?, bytes);
                assert_eq!(fs::read_to_string(&native)?, "[]");
            } else if case == "site-replaced" {
                fs::rename(&server, home.join("saved-server"))?;
                fs::create_dir(&server)?;
                fs::write(&file, &bytes)?;
                assert!(app.request(route, &position.to_string()).is_err());
                assert_eq!(fs::read(&file)?, bytes);
            } else if case == "site-missing" {
                fs::rename(&file, home.join("saved.json"))?;
                assert!(app.request("hosts.ext.sites", "{}").is_err());
                assert!(!file.exists() && !native.exists());
            } else {
                let result = call(&app, route, position.clone());
                assert_eq!(result["items"][0]["id"], "789");
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(file.metadata()?.permissions().mode() & 0o777, 0o600);
                let reloaded = call(&app, "hosts.ext.sites", json!({}));
                assert_eq!(reloaded["revision"], result["revision"]);
                let after = read(&file);
                assert_eq!(after[2], rows[0]);
                assert_eq!(after[1], rows[1]);
                assert!(app.request(route, &position.to_string()).is_err());
                assert_eq!(read(&file), after);
                assert!(!native.exists());
            }
        }
    }
    app.shutdown()?;
    Ok(())
}

fn edit_active(
    app: &AppContext,
    case: &str,
    server: &Path,
    dir: &Path,
    sites: &Value,
    home: &Path,
) -> Outcome {
    let base = server.join("vhost/nginx");
    let native = dir.join("vhost/nginx/123.conf");
    fs::create_dir_all(&base)?;
    let stem = if matches!(case, "site-nginx-name" | "site-nginx-reserved") {
        "first.test"
    } else {
        "123"
    };
    let active = base.join(format!("{stem}.conf"));
    let rewrite = server.join(format!("vhost/rewrite/{stem}.conf"));
    fs::create_dir_all(rewrite.parent().unwrap())?;
    fs::write(&rewrite, "")?;
    let text = format!(
        "server {{\n    listen 19120;\n    server_name first.test;\n    root \"{}\";\n    include \"{}\";\n    # original\n}}\n",
        home.display(),
        rewrite.display()
    );
    let text = match case {
        "site-nginx-id-foreign" => text.replace("first.test", "unrelated.test"),
        "site-nginx-mixed" => {
            format!("{text}\nserver {{ listen 19122; server_name other.test; }}\n")
        }
        "site-nginx-handwritten" => text.replace("listen 19120;", "listen localhost:19120;"),
        "site-nginx-port" => text.replace("19120", "19122"),
        "site-nginx-rollback" => text.replacen("server {\n", "server {\r\n", 1),
        "site-nginx-redirected" => text.replace(
            "server_name first.test;",
            "return 200 'server_name first.test;';\n    server_name other.test;",
        ),
        _ => text,
    };
    let foreign = if case == "site-nginx-shared" {
        format!("server {{\n include \"{}\";\n}}", rewrite.display())
    } else {
        "# foreign".into()
    };
    fs::write(base.join("stranger.conf"), &foreign)?;
    let rule = if case == "site-nginx-custom" {
        "# separate"
    } else {
        ""
    };
    fs::write(&rewrite, rule)?;
    fs::write(&active, &text)?;
    let conf = server.join("nginx/common/conf/nginx.conf");
    fs::create_dir_all(conf.parent().unwrap())?;
    let prefix = if case == "site-nginx-foreign" {
        "#"
    } else {
        ""
    };
    let extra = if case == "site-nginx-shared-main" {
        format!(" server {{ include '{}'; }}\n", rewrite.display())
    } else {
        String::new()
    };
    fs::write(
        &conf,
        format!(
            "events {{}}\nhttp {{\n include flyenv-sites.conf;\n {prefix}include '{}/*.conf';\n{extra}}}\n",
            base.display()
        ),
    )?;
    let target = json!({"engine":"nginx","site":{"id":"123","revision":sites["revision"]}});
    let open = || app.request("hosts.ext.readSiteVhost", &target.to_string());
    let remove = |list: &Value| {
        app.request(
            "hosts.ext.removeSite",
            &json!({"revision":list["revision"],"id":"123"}).to_string(),
        )
    };
    let registry = server.join("host.json");
    let before = fs::read(&registry)?;
    if matches!(
        case,
        "site-nginx-link"
            | "site-nginx-ambiguous"
            | "site-nginx-id-foreign"
            | "site-nginx-mixed"
            | "site-nginx-port"
            | "site-nginx-redirected"
            | "site-nginx-review"
            | "site-nginx-reserved"
    ) {
        if case == "site-nginx-link" {
            fs::rename(&active, server.join("external"))?;
            symlink(server.join("external"), &active)?;
        } else if case == "site-nginx-ambiguous" {
            fs::write(base.join("first.test.conf"), "# conflict")?;
        }
        assert!(open().is_err());
        assert!(remove(sites).is_err());
        assert_eq!(fs::read(&registry)?, before);
        assert_eq!(fs::read_to_string(&active)?, text);
        assert!(!native.exists());
        return Ok(());
    }
    let apply = || -> Outcome {
        let result = call(app, "hosts.ext.applySites", json!({}));
        assert_eq!(result["applyError"], Value::Null, "{result}");
        let include = fs::read_to_string(conf.with_file_name("flyenv-sites.conf"))?;
        assert!(include.contains("third.test") && !include.contains("first.test"));
        assert!(!native.exists());
        Ok(())
    };
    if case == "site-nginx-handwritten" {
        apply()?;
        assert!(remove(sites).is_err());
        assert_eq!(fs::read_to_string(&active)?, text);
        return Ok(());
    }
    let original: Value = serde_json::from_str(&open()?)?;
    let path = &original["file"]["path"];
    if case == "site-nginx-foreign" {
        assert_eq!(path, &json!(native));
        assert_eq!(fs::read_to_string(&active)?, text);
        return Ok(());
    }
    assert_eq!(path, &json!(active));
    assert_eq!(original["file"]["text"], text);
    assert!(!native.exists());
    let mut edited = text.replace("# original", "# user edit");
    if case == "site-nginx-address" {
        edited = edited.replace(
            "listen 19120;",
            "listen 127.0.0.1:19120;\n    listen [::]:19120;",
        );
    }
    let save = || {
        app.request(
            "hosts.ext.saveSiteVhost",
            &json!({
                "target":target, "revision":original["file"]["revision"], "text":edited
            })
            .to_string(),
        )
    };
    save()?;
    assert!(save().is_err());
    assert_eq!(fs::read_to_string(&active)?, edited);
    assert!(!native.exists());
    if matches!(case, "site-nginx-address" | "site-nginx-park") {
        let reopened: Value = serde_json::from_str(&open()?)?;
        assert_eq!(reopened["file"]["text"], edited);
        return apply();
    }
    let change = json!({"revision":sites["revision"],"id":"123","site":{
        "name":"renamed.test","alias":"","root":home,"httpPort":19122,"httpsPort":0,
        "apachePort":0,"caddyPort":0,"frankenphpPort":0,
        "useSsl":false,"cert":"","key":"","phpBin":null,
    }});
    if case == "site-nginx-rollback" {
        fs::create_dir_all(dir.join("vhost/apache"))?;
        symlink(&active, dir.join("vhost/apache/123.conf"))?;
        assert!(
            app.request("hosts.ext.saveSite", &change.to_string())
                .is_err()
        );
        assert_eq!(fs::read(&registry)?, before);
        assert_eq!(fs::read_to_string(&active)?, edited);
        return Ok(());
    }
    let saved = call(app, "hosts.ext.saveSite", change);
    assert!(saved["applyError"].is_null(), "{saved}");
    let moved = base.join("123.conf");
    let body = fs::read_to_string(&moved)?;
    assert!(body.contains("server_name renamed.test;") && body.contains("listen 19122;"));
    assert!(body.contains("# user edit"));
    assert!(!native.exists() && !base.join("first.test.conf").exists());
    assert!(
        !fs::read_to_string(conf.with_file_name("flyenv-sites.conf"))?.contains("renamed.test")
    );
    let _: Value = serde_json::from_str(&remove(&saved)?)?;
    assert!(!moved.exists());
    if matches!(
        case,
        "site-nginx-shared" | "site-nginx-shared-main" | "site-nginx-custom"
    ) {
        assert_eq!(fs::read_to_string(&rewrite)?, rule);
    } else {
        assert!(!rewrite.exists() && !server.join("vhost/rewrite/123.conf").exists());
    }
    assert_eq!(fs::read_to_string(base.join("stranger.conf"))?, foreign);
    Ok(())
}
