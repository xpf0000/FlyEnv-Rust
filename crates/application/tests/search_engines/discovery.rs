//! Discovery order, executable probes and installation issue identities.
use super::*;

#[test]
fn unknown_versions_stay_in_the_table_without_becoming_runnable() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("home")).unwrap();
    let environment = || api(&app, "application.commandEnvironment", json!({}));
    let before = environment();
    assert_eq!(before["isolated"], true);
    for (module, executable, argument) in [
        ("elasticsearch", "bin/elasticsearch", "--version"),
        ("meilisearch", "meilisearch", "--version"),
        ("zincsearch", "zincsearch", "version"),
        ("typesense", "typesense-server", "--version"),
    ] {
        for exit in [0, 7] {
            let bin = local_installation(&root, executable, "missing library", exit);
            let directory = bin
                .ancestors()
                .nth(Path::new(executable).components().count())
                .unwrap();
            let result = api(
                &app,
                "application.installed",
                json!({"mode":"refresh","targets":[{"module":module,"dirs":[directory]}]}),
            );
            let list = &result[0];
            assert!(
                !list["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["bin"] == json!(bin))
            );
            let row = list["issues"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["bin"] == json!(bin))
                .unwrap();
            assert_eq!(app.installation_directory(module, &bin).unwrap(), directory);
            for (route, field, value) in [
                ("application.setCommandPath", "enabled", json!(true)),
                ("application.changeAlias", "name", json!("unverified")),
            ] {
                let mut args = json!({"module":module,"bin":bin,"revision":before["revision"],"confirmed":false});
                args[field] = value;
                assert_eq!(
                    app.request(route, &args.to_string()).unwrap_err().code,
                    "selection"
                );
            }
            assert_eq!(environment(), before);
            let error = &row["error"];
            assert_eq!(error["code"], "version");
            if exit == 0 || module == "typesense" {
                assert_eq!(error["causeCode"], "unrecognizedVersion");
            } else {
                let message = error["message"].as_str().unwrap();
                let command = format!("\"{}\" {argument}", bin.display());
                assert_eq!(
                    message,
                    format!(
                        "{command}\nmissing library\n\nError: Command failed: {command}\nmissing library\n"
                    )
                );
            }
        }
    }
}

#[test]
fn search_version_banners_allow_diagnostics_and_only_typesense_reads_command_errors() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let home = root.join("home");
    let app = AppContext::open(home.clone()).unwrap();
    for v in ["1.24", "1.24.0", "1.24.0.3", "1.24.0.3.11"] {
        let bin = local_installation(
            &root,
            "meilisearch",
            &format!("info: meilisearch {v} (arm64)"),
            0,
        );
        assert_eq!(discover(&app, "meilisearch", &bin).as_deref(), Some(v));
        let target = api(&app, "meilisearch.ext.documentTarget", json!({"bin":bin}));
        assert_eq!(target["directory"], json!(home.join("meilisearch/1.24")));
        assert!(!home.join("meilisearch/1.24").exists());
    }
    let failed = local_installation(&root, "meilisearch", "meilisearch 1.24.0", 2);
    assert_eq!(discover(&app, "meilisearch", &failed), None);
    let bad = local_installation(&root, "typesense-server", "typesense 29.1", 2);
    assert_eq!(discover(&app, "typesense", &bad), None);
    let typesense = local_installation(
        &root,
        "typesense-server",
        "server: Typesense 29.1, darwin",
        2,
    );
    assert_eq!(
        discover(&app, "typesense", &typesense).as_deref(),
        Some("29.1")
    );
    let zinc = local_installation(
        &root,
        "zincsearch",
        "[info] ZINC VERSION V0.4.10, darwin",
        0,
    );
    assert_eq!(
        discover(&app, "zincsearch", &zinc).as_deref(),
        Some("0.4.10")
    );
}

#[test]
fn desktop_which_uses_only_the_first_executable_but_tracks_the_whole_path() {
    use std::env;
    const NAME: &str =
        "discovery::desktop_which_uses_only_the_first_executable_but_tracks_the_whole_path";
    const CHILD: &str = "FLYENV_SEARCH_PATH_FIXTURE";
    if env::var_os(CHILD).is_none() {
        let temp = tempfile::Builder::new()
            .prefix("flyenv-search-path-")
            .tempdir()
            .unwrap();
        let root = temp.path().canonicalize().unwrap();
        let dirs = [root.join("a"), root.join("b")];
        for dir in &dirs {
            fs::create_dir(dir).unwrap();
            let bin = dir.join("meilisearch");
            fs::write(&bin, "#!/bin/sh\necho 'meilisearch 1.24.0'\n").unwrap();
            fs::set_permissions(bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", NAME, "--nocapture"])
            .current_dir(&root)
            .env(CHILD, "1")
            .env("HOME", &root)
            .env("ZDOTDIR", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("FLYENV_POC_HOME", root.join("home"))
            .env("PATH", env::join_paths(dirs).unwrap())
            .status()
            .unwrap();
        assert!(status.success() && root.join("passed").is_file());
        return;
    }
    let root = env::current_dir().unwrap();
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-search-path-")
    );
    let app = AppContext::open(root.join("home")).unwrap();
    for dirs in [vec![], vec![root.join("b")]] {
        let rows = api(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":"meilisearch","dirs":dirs}]}),
        );
        let items: Vec<_> = rows[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| Path::new(item["bin"].as_str().unwrap()).starts_with(&root))
            .collect();
        assert_eq!(items.len(), dirs.len() + 1);
        assert_eq!(items[0]["bin"], json!(root.join("a/meilisearch")));
        assert_eq!(items[0]["inPath"], true);
        if !dirs.is_empty() {
            assert_eq!(items[1]["source"], "Custom");
            assert_eq!(items[1]["inPath"], false);
            assert_eq!(items[1]["inEnvironment"], true);
        }
    }
    fs::write(root.join("passed"), "").unwrap();
}

#[test]
fn equal_versions_keep_reverse_discovery_order_and_ignore_duplicate_binaries() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("home")).unwrap();
    let short = local_installation(&root, "meilisearch", "meilisearch 1.24", 0);
    let long = local_installation(&root, "meilisearch", "meilisearch 1.24.0", 0);
    let latest = local_installation(&root, "meilisearch", "meilisearch 1.25", 0);
    for (first, second) in [(&long, &short), (&short, &long)] {
        let alias = root.join("duplicate");
        std::os::unix::fs::symlink(first.parent().unwrap(), &alias).unwrap();
        let dirs = [
            first.parent(),
            second.parent(),
            Some(&alias),
            latest.parent(),
        ];
        let rows = api(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":"meilisearch","dirs":dirs}]}),
        );
        let actual: Vec<_> = rows[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| row["bin"].as_str().map(Path::new))
            .filter(|path| path.starts_with(&root))
            .collect();
        assert_eq!(actual, [latest.as_path(), second, first]);
        fs::remove_file(alias).unwrap();
    }
}
