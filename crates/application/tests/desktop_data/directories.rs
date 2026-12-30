//! A browser path is a directory hint. It cannot authorize a write or create
//! a new empty store when the old one is still waiting for confirmation.
use super::*;
struct Instance {
    module: &'static str,
    program: &'static str,
    output: &'static str,
    original: &'static str,
    native: &'static str,
}
const CASES: &[Instance] = &[
    Instance {
        module: "postgresql",
        program: "pg_ctl",
        output: "pg_ctl (PostgreSQL) 16.4",
        original: "postgresql/postgresql16",
        native: "postgresql/postgresql16",
    },
    Instance {
        module: "minio",
        program: "minio",
        output: "minio version RELEASE.2025-05-24T17-08-30Z (commit-id=aaaa)",
        original: "minio/data",
        native: "minio/data",
    },
    Instance {
        module: "consul",
        program: "consul",
        output: "Consul v1.21.3",
        original: "consul/consul-1-data",
        native: "consul/consul-1-data",
    },
    Instance {
        module: "rustfs",
        program: "rustfs",
        output: "rustfs 1.0.0-alpha.85",
        original: "rustfs/data",
        native: "rustfs/data",
    },
    Instance {
        module: "meilisearch",
        program: "meilisearch",
        output: "meilisearch 1.15.1",
        original: "meilisearch/1.15",
        native: "meilisearch/1.15",
    },
    Instance {
        module: "tomcat",
        program: "catalina.sh",
        output: "",
        original: "tomcat/tomcat10",
        native: "tomcat/profiles/tomcat10",
    },
];

fn program(file: &Path, text: &str) -> Outcome {
    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(file, format!("#!/bin/sh\n{text}\n"))?;
    fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

pub(super) fn prepare(home: &Path, existing_tomcat: bool) -> Outcome {
    program(
        &home.join("test-jdk/bin/java"),
        r#"case "$1" in
-version) echo 'openjdk version "21.0.4"' ;;
-classpath) echo 'Server version: Apache Tomcat/10.1.56' ;;
*) exit 1 ;;
esac"#,
    )?;
    let mut user = json!({"setup":{"hosts":{"write":false},"redis":{"dirs":[]}},"server":{}});
    for case in CASES {
        let dir = home.join("dist").join(case.module);
        user["setup"][case.module] = json!({"dirs":[dir.join("bin")],"keep":true});
        if case.module == "tomcat" {
            user["server"]["tomcat"]["current"] = json!({
                "bin":dir.join("bin/startup.sh"),"path":dir,"version":"10.1.56"
            });
        }
        let bin = dir.join("bin").join(case.program);
        program(
            &bin,
            &format!(
                "case \"$1\" in --version|version) echo '{}' ;; *) exit 1 ;; esac",
                case.output
            ),
        )?;
        let tools: &[&str] = match case.module {
            "postgresql" => &["bin/initdb", "bin/psql", "bin/postgres"],
            "tomcat" => &[
                "bin/setclasspath.sh",
                "bin/version.sh",
                "bin/startup.sh",
                "bin/bootstrap.jar",
                "lib/catalina.jar",
            ],
            _ => &[],
        };
        for name in tools {
            program(&dir.join(name), "exit 1")?;
        }
        if case.module == "tomcat" && existing_tomcat {
            // A prior Native preference points at another copy of the same release.
            let other = home.join("other-tomcat");
            for name in tools.iter().copied().chain(["bin/catalina.sh"]) {
                program(&other.join(name), "exit 1")?;
            }
            user["setup"]["tomcat"]["dirs"] = json!([dir.join("bin"), other.join("bin")]);
            let owner = flyenv_shared::managed::ManagedDirectory::open(&data_dir()?, "tomcat")?;
            let saved = json!({"dirs":[], "selected":other.join("bin/catalina.sh"), "notes":{}});
            fs::write(owner.path.join("preferences.json"), saved.to_string())?;
            owner.mark_initialized()?;
        }
        for path in [
            home.join("Library/PhpWebStudy/server").join(case.original),
            home.join("external").join(case.module),
        ] {
            fs::create_dir_all(&path)?;
            fs::write(path.join("original"), "untouched")?;
        }
        if let Some((name, contents)) = config_source(case.module) {
            let path = home
                .join("Library/PhpWebStudy/server")
                .join(case.module)
                .join(name);
            fs::write(path, contents)?;
        }
    }
    fs::write(data_dir()?.join("user.json"), user.to_string())?;
    Ok(())
}

pub(super) fn verify(
    app: &AppContext,
    home: &Path,
    root: &Path,
    defaults: bool,
    locked: bool,
) -> Outcome {
    for case in CASES {
        let module = case.module;
        let dir = home.join("dist").join(module).join("bin");
        let bin = dir.join(case.program);
        let before = fs::read(root.join("user.json"))?;
        let mut preferences = call(app, &format!("{module}Preferences.get"), json!({}));
        let other = home.join("other-tomcat/bin");
        let existing = module == "tomcat" && defaults;
        let dirs = if existing {
            json!([dir, other])
        } else {
            json!([dir])
        };
        assert_eq!(preferences["dirs"], dirs, "{module} scan directories");
        if module == "tomcat" {
            let saved = if existing {
                json!(other.join("catalina.sh"))
            } else {
                json!("")
            };
            assert_eq!(preferences["selected"], saved, "no launcher conversion");
        }
        let report = call(
            app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":module,"dirs":preferences["dirs"]}]}),
        );
        assert!(
            report[0]["items"]
                .as_array()
                .is_some_and(|items| items.iter().any(|i| i["bin"] == json!(bin))),
            "missing synthetic {module} installation"
        );
        let items = report[0]["items"].as_array().unwrap();
        let installation = items.iter().find(|i| i["bin"] == json!(bin)).unwrap();
        if module == "tomcat" {
            assert_eq!(installation["version"], "10.1.56");
            if existing {
                assert!(
                    items
                        .iter()
                        .any(|i| i["bin"] == preferences["selected"] && i["version"] == "10.1.56")
                );
            }
            let current = &read(&root.join("user.json"))["server"]["tomcat"]["current"];
            assert_eq!(current["bin"], json!(dir.join("startup.sh")));
            assert_eq!(current["path"], installation["installDir"]);
            assert_eq!(
                call(app, "tomcatPreferences.get", json!({}))["selected"],
                preferences["selected"],
                "even one exact home and version must not bind the old launcher"
            );
            assert_eq!(fs::read(root.join("user.json"))?, before);
        }
        preferences["selected"] = json!(bin);
        call(app, &format!("{module}Preferences.save"), preferences);
        let user = read(&root.join("user.json"));
        let current = &user["server"][module]["current"];
        assert_eq!(current["bin"], json!(bin), "{module}");
        assert_eq!(current["path"], installation["installDir"], "{module}");
        assert_eq!(current["version"], installation["version"], "{module}");
        assert_eq!(user["setup"][module]["keep"], true);
        assert_eq!(
            call(app, &format!("{module}Preferences.get"), json!({}))["selected"],
            json!(bin),
            "{module}"
        );
        let (op, field) = match module {
            "postgresql" => ("dataProfile", "directory"),
            "minio" => ("storage", "path"),
            "rustfs" => ("getDataDir", ""),
            "consul" => ("pendingStorage", ""),
            "tomcat" | "meilisearch" => ("documentTarget", "directory"),
            _ => unreachable!(),
        };
        if locked {
            let err = app
                .request(
                    &format!("{module}.ext.{op}"),
                    &json!({"bin":bin}).to_string(),
                )
                .unwrap_err();
            assert_eq!(err.code, "storageInUse", "{module}");
            assert!(app.service_data_directory(module, &bin).is_err());
            assert!(
                !root.join(case.native).exists(),
                "{module} created an empty database"
            );
            assert!(
                !root.join(module).join("storage.json").exists(),
                "{module} created a grant"
            );
            continue;
        }
        verify_config(app, home, root, module)?;
        let displayed = || {
            let result = call(app, &format!("{module}.ext.{op}"), json!({"bin":bin}));
            if field.is_empty() {
                result
            } else {
                result[field].clone()
            }
        };
        let old = if defaults {
            home.join("Library/PhpWebStudy/server").join(case.original)
        } else {
            home.join("external").join(module)
        };
        assert_eq!(displayed(), json!(old), "{module} directory");
        if !defaults {
            let key = match module {
                "tomcat" => "flyenv-tomcat-server-root",
                "postgresql" => "flyenv-postgresql-storage-dir",
                "meilisearch" => "flyenv-meilisearch-storage-dir",
                "consul" => "flyenv-consul-storage-dir",
                "minio" => "flyenv-minio-storage-dir",
                "rustfs" => "flyenv-rustfs-storage-dir",
                _ => unreachable!(),
            };
            let hint = |path: &Path| {
                flyenv_core::user_config::desktop_directory(
                    &root.join(module),
                    key,
                    path,
                    case.original,
                    true,
                )
            };
            let wrapper = if module == "tomcat" {
                dir.join("startup.sh")
            } else {
                bin.clone()
            };
            assert_eq!(
                hint(&wrapper)?,
                Some(old.clone()),
                "{module} explicit bin lost to shared data"
            );
            assert_eq!(hint(&home.join("other").join(case.program))?, None);
        }
        assert!(
            app.service_data_directory(module, &bin).is_err(),
            "{module} bypassed directory selection"
        );
        assert!(
            !root.join(case.native).exists(),
            "{module} created a default"
        );
        assert!(
            !root.join(module).join("storage.json").exists(),
            "{module} fabricated a receipt"
        );
        assert_eq!(fs::read_dir(&old)?.count(), 1);
        assert_eq!(fs::read_to_string(old.join("original"))?, "untouched");
        if defaults {
            continue;
        }
        let new = home.join("picked").join(module);
        fs::create_dir_all(&new)?;
        fs::set_permissions(&new, fs::Permissions::from_mode(0o700))?;
        if module == "postgresql" {
            call(
                app,
                "postgresqlPreferences.save",
                json!({"dirs":[dir],"selected":bin,"notes":{}}),
            );
        }
        if module == "tomcat" {
            fs::create_dir(new.join("conf"))?;
            fs::write(new.join("conf/server.xml"), "<Server />")?;
        }
        if module == "meilisearch" {
            // The relocated working directory must still use the original
            // configuration's db_path, even if data.ms would be empty.
            let db = new.join("catalog.ms");
            fs::create_dir(&db)?;
            fs::write(db.join("VERSION"), "1.14.0")?;
            assert!(
                app.picked_service_data_directory(module, &bin, &new)
                    .is_err()
            );
            fs::write(db.join("VERSION"), "1.15.1")?;
        }
        if module == "consul" {
            assert!(
                app.picked_service_data_directory(module, &bin, &old)
                    .is_err()
            );
        }
        let picked = app
            .picked_service_data_directory(module, &bin, &new)
            .unwrap_or_else(|e| panic!("failed to choose {module}: {e}"));
        assert_eq!(picked, new);
        if module == "minio" {
            assert_eq!(displayed(), json!(old));
            call(app, "minio.ext.setStorage", json!({"bin":bin,"path":new}));
        }
        if module == "consul" {
            assert!(displayed().is_null());
        } else {
            assert_eq!(displayed(), json!(new), "{module} native choice");
        }
        assert_eq!(app.service_data_directory(module, &bin)?, new);
        fs::rename(&new, new.with_extension("moved"))?;
        fs::create_dir(&new)?;
        assert!(
            app.service_data_directory(module, &bin).is_err(),
            "{module} accepted replaced directory"
        );
        assert_eq!(fs::read_dir(&old)?.count(), 1);
    }
    Ok(())
}

fn config_source(module: &str) -> Option<(&'static str, &'static str)> {
    Some(match module {
        "minio" => (
            "minio.conf",
            "MINIO_ADDRESS=127.0.0.1:19150\nMINIO_CONSOLE_ADDRESS=127.0.0.1:19151\nMINIO_ROOT_USER=fixture\nMINIO_ROOT_PASSWORD=synthetic=fixture1\n",
        ),
        "rustfs" => (
            "rustfs.conf",
            "RUSTFS_ADDRESS=127.0.0.1:19160\nRUSTFS_CONSOLE_ADDRESS=127.0.0.1:19161\n",
        ),
        "meilisearch" => (
            "meilisearch.toml",
            "http_addr = '127.0.0.1:19170'\nenv = 'production'\ndb_path = './catalog.ms'\nmaster_key = 'synthetic=fixture1'\n",
        ),
        "consul" => (
            "consul-1.json",
            r#"{"server":true,"bootstrap_expect":1,"client_addr":"127.0.0.1","ports":{"http":19180}}"#,
        ),
        _ => return None,
    })
}

fn verify_config(app: &AppContext, home: &Path, root: &Path, module: &str) -> Outcome {
    let Some((name, source)) = config_source(module) else {
        return Ok(());
    };
    let path = home
        .join("Library/PhpWebStudy/server")
        .join(module)
        .join(name);
    let private = root.join(module).join(name);
    let get = format!("{module}.configRead");
    let set = format!("{module}.configSave");
    let config = call(app, &get, json!({}));
    assert_eq!(config["path"], json!(path), "{module} source");
    assert!(!private.exists());
    assert_eq!(fs::read_to_string(&path)?, source);
    let text = config["text"].as_str().unwrap();
    assert!(!text.contains("synthetic=fixture1"));
    assert!(text.contains("191"));
    let request = json!({"text":text.replace("191","192"),"revision":config["revision"]});
    let saved = call(app, &set, request.clone());
    assert_eq!(saved["path"], json!(path));
    assert!(app.request(&set, &request.to_string()).is_err());
    let next = fs::read_to_string(&path)?;
    assert!(next.contains("192"));
    if source.contains("synthetic=fixture1") {
        assert!(next.contains("synthetic=fixture1"));
    }
    assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o077, 0);
    fs::rename(&path, path.with_extension("held"))?;
    assert!(app.request(&get, "{}").is_err());
    assert!(!private.exists() && !path.exists());
    symlink(path.with_extension("held"), &path)?;
    assert!(app.request(&get, "{}").is_err());
    fs::remove_file(&path)?;
    fs::rename(path.with_extension("held"), &path)?;
    assert_eq!(call(app, &get, json!({}))["revision"], saved["revision"]);
    Ok(())
}
