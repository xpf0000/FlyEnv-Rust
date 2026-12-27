//! Exercise the public Site and Nginx operations with the two shipped macOS
//! archives, including shared profiles that have already been started.
use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};

const OLD: &str = include_str!("../../../modules/nginx/src/macos/nginx-legacy.conf.in");
const NEW: &str = include_str!("../../../modules/nginx/src/macos/nginx.conf.in");
const INCLUDE: &str = "    include flyenv-sites.conf;\n";

fn installed(template: &str, data: &Path) -> String {
    template
        .replace("#PREFIX#", &data.join("nginx").display().to_string())
        .replace(
            "#VHostPath#",
            &data.join("vhost/nginx").display().to_string(),
        )
}

// Independent of the Nginx owner's repair code. Electron removed the original
// comment too. Native kept it when preparing the five temporary directories.
fn started(raw: &str, user: &str, native: bool) -> String {
    let paths = ["client_body", "proxy", "fastcgi", "uwsgi", "scgi"]
        .map(|key| format!("    {key}_temp_path run/{key}_temp;\n"))
        .concat();
    let lines = if native { 1 } else { 2 };
    let body = raw.split_inclusive('\n').skip(lines).collect::<String>();
    format!("user {user};\n{body}").replacen("http {\n", &format!("http {{\n{paths}"), 1)
}

fn register(app: &AppContext, root: &Path, port: u16) -> Value {
    let list = call(app, "hosts.ext.sites", json!({}));
    call(
        app,
        "hosts.ext.saveSite",
        json!({
            "revision": list["revision"], "id":null,
            "site":{"name":"upgrade.test","root":root,"alias":"","phpBin":null,
                    "httpPort":port,"httpsPort":0,"useSsl":false,"cert":"","key":""}
        }),
    )
}

#[test]
fn only_original_site_profiles_are_upgraded_and_can_be_restored()
-> Result<(), Box<dyn std::error::Error>> {
    let user = String::from_utf8(Command::new("/usr/bin/id").arg("-un").output()?.stdout)?;
    for template in [OLD, NEW] {
        let work = tempfile::tempdir()?;
        let root = work.path().canonicalize()?;
        let data = root.join("data");
        let web = root.join("web");
        fs::create_dir(&web)?;
        let app = AppContext::open(data.clone())?;
        let initial = call(&app, "nginx.configRead", json!({}));
        let main = Path::new(initial["path"].as_str().unwrap());
        let backup = main.with_file_name("nginx.conf.default");
        let include = main.with_file_name("flyenv-sites.conf");
        let raw = installed(template, &data);
        let electron = started(&raw, user.trim(), false);
        let native = started(&raw, user.trim(), true);
        let apply = || call(&app, "hosts.ext.applySites", json!({}));
        let restore = || call(&app, "nginx.configDefault", json!({}));

        // Registration survives a refused upgrade. Retrying must not silently
        // accept a near-match or leave a partial include on a write error.
        fs::write(main, format!("\u{feff}{raw}"))?;
        let saved = register(&app, &web, port());
        assert_eq!(saved["items"][0]["name"], "upgrade.test");
        assert!(saved["applyError"].as_str().unwrap().contains("http block"));
        assert_eq!(fs::read_to_string(main)?, format!("\u{feff}{raw}"));
        assert!(!include.exists());
        for changed in [
            raw.replacen("1024", "1025", 1),
            raw.replace("vhost/nginx", "vhost/other"),
            started(&raw, "other-user", false),
            electron.replace("run/scgi_temp", "run/scgi_custom"),
            format!("{native}# edited\n"),
        ] {
            fs::write(main, &changed)?;
            let result = apply();
            assert!(
                result["applyError"]
                    .as_str()
                    .unwrap()
                    .contains("http block")
            );
            assert_eq!(fs::read_to_string(main)?, changed);
            assert!(!include.exists());
        }
        fs::write(main, &electron)?;
        let outside = root.join("unrelated");
        fs::write(&outside, "# private\n")?;
        symlink(&outside, &include)?;
        assert!(apply()["applyError"].is_string());
        assert_eq!(fs::read_to_string(&outside)?, "# private\n");
        assert!(include.is_symlink());
        fs::remove_file(&include)?;
        fs::set_permissions(main, fs::Permissions::from_mode(0o400))?;
        let failed = apply();
        assert!(failed["applyError"].is_string(), "{failed}");
        assert!(!include.exists());
        assert_eq!(fs::read_to_string(main)?, electron);
        fs::set_permissions(main, fs::Permissions::from_mode(0o600))?;

        for text in [&electron, &native, &raw] {
            fs::write(main, text)?;
            fs::write(&backup, text)?;
            let before = call(&app, "nginx.configRead", json!({}));
            let applied = apply();
            assert!(applied["applyError"].is_null(), "{applied}");
            assert_eq!(applied["staged"], true);
            assert!(fs::read_to_string(&include)?.contains("upgrade.test"));
            let published = fs::read_to_string(main)?;
            assert_eq!(published.matches(INCLUDE).count(), 1);
            assert_eq!(&published.replace(INCLUDE, ""), text);
            assert!(apply()["applyError"].is_null());
            assert_eq!(fs::read_to_string(main)?, published);
            let stale = json!({"revision":before["revision"],"text":text});
            assert_eq!(
                app.request("nginx.configSave", &stale.to_string())
                    .unwrap_err()
                    .code,
                "conflict"
            );
            assert_eq!(restore(), published);
            assert_eq!(fs::read_to_string(main)?, published);
            assert_eq!(&fs::read_to_string(&backup)?, text);

            // A deliberate removal keeps the user's choice, even when the
            // document itself is again byte-identical to the factory.
            fs::write(main, text)?;
            let contents = fs::read(&include)?;
            assert!(apply()["applyError"].is_string());
            assert_eq!(&fs::read_to_string(main)?, text);
            assert_eq!(fs::read(&include)?, contents);
            assert_eq!(restore(), *text);
            fs::remove_file(&include)?;
        }
        assert!(apply()["applyError"].is_null());
        for custom in [format!("\u{feff}{raw}"), format!("{raw}# custom\n")] {
            fs::write(&backup, &custom)?;
            assert_eq!(restore(), custom.trim_start_matches('\u{feff}'));
            assert_eq!(fs::read_to_string(&backup)?, custom);
        }
        fs::remove_file(&backup)?;
        assert!(restore().is_null());
        app.shutdown()?;
    }
    Ok(())
}

#[test]
#[ignore = "requires FLYENV_TEST_NGINX on macOS"]
fn check_or_start_picks_up_saved_sites_after_upgrade() -> Result<(), Box<dyn std::error::Error>> {
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_NGINX").unwrap()).canonicalize()?;
    let user = String::from_utf8(Command::new("/usr/bin/id").arg("-un").output()?.stdout)?;
    for (template, check_first) in [(OLD, false), (NEW, true)] {
        let work = tempfile::tempdir()?;
        let root = work.path().canonicalize()?;
        let data = root.join("data");
        let web = root.join("web");
        fs::create_dir(&web)?;
        fs::write(web.join("index.html"), "upgraded site")?;
        let origin = Origin {
            name: "upgrade.test",
            port: port(),
            cert: None,
        };
        let raw = installed(template, &data);
        let main = data.join("nginx/common/conf/nginx.conf");
        let backup = main.with_file_name("nginx.conf.default");
        let include = main.with_file_name("flyenv-sites.conf");
        {
            let app = AppContext::open(data.clone())?;
            call(&app, "nginx.configRead", json!({}));
            fs::write(&backup, &raw)?;
            // Simulate a registration saved by a build which could not attach it.
            fs::write(&main, format!("{raw}# no automatic upgrade\n"))?;
            assert!(register(&app, &web, origin.port)["applyError"].is_string());
            assert!(!include.exists());
            app.shutdown()?;
        }
        let original = if check_first {
            started(&raw, user.trim(), false)
        } else {
            raw.clone()
        };
        fs::write(&main, &original)?;
        let app = AppContext::open(data)?;
        call(&app, "nginx.scan", json!({"dirs":[bin.parent().unwrap()]}));
        let args = json!({"bin":bin});
        if check_first {
            let check = call(&app, "nginx.check", args.clone());
            assert!(
                check["output"]
                    .as_str()
                    .unwrap()
                    .contains("test is successful"),
                "{check}"
            );
            assert!(fs::read_to_string(&include)?.contains("upgrade.test"));
            assert_eq!(fs::read_to_string(&main)?.replace(INCLUDE, ""), original);
            assert!(TcpListener::bind(("127.0.0.1", origin.port)).is_ok());
        }
        assert_eq!(
            call(&app, "nginx.startVersion", args.clone())["state"],
            "running"
        );
        assert_eq!(origin.request("/"), "upgraded site");
        let before = call(&app, "nginx.configRead", json!({}));
        let draft = call(&app, "nginx.configDefault", json!({}));
        assert_eq!(draft.as_str().unwrap().replace(INCLUDE, ""), raw);
        assert_eq!(draft.as_str().unwrap().matches(INCLUDE).count(), 1);
        assert_eq!(call(&app, "nginx.configRead", json!({})), before);
        call(
            &app,
            "nginx.configSave",
            json!({"revision":before["revision"], "text":draft}),
        );
        assert_eq!(call(&app, "nginx.restart", args)["state"], "running");
        assert_eq!(origin.request("/"), "upgraded site");
        assert_eq!(fs::read_to_string(&backup)?, raw);
        let list = call(&app, "hosts.ext.sites", json!({}));
        let last = call(
            &app,
            "hosts.ext.removeSite",
            json!({
                "revision":list["revision"],"id":list["items"][0]["id"]
            }),
        );
        assert!(last["applyError"].is_null(), "{last}");
        assert_eq!(fs::read_to_string(&include)?, "");
        assert_eq!(fs::read_to_string(&main)?.matches(INCLUDE).count(), 1);
        assert!(std::net::TcpStream::connect(("127.0.0.1", origin.port)).is_err());
        app.shutdown()?;
        println!(
            "PASS check_first={check_first}, reopen, serve, restore, restart, last removal on {}",
            origin.port
        );
    }
    Ok(())
}
