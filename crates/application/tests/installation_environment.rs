//! A private subprocess PATH keeps the effective command and installation directories independent.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

#[test]
#[ignore = "supply two real httpd binaries in FLYENV_TEST_APACHE_BINS, optionally FLYENV_TEST_FPM and FLYENV_TEST_CADDY"]
fn real_command_precedence_and_directory_membership() {
    let temp = tempfile::tempdir().unwrap();
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_APACHE_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    assert_ne!(bins[0], bins[1]);
    let dirs = ["first", "second"].map(|name| temp.path().join(name));
    for (dir, bin) in dirs.iter().zip(&bins) {
        symlink(bin.parent().unwrap(), dir).unwrap();
    }
    let shim = temp.path().join("file-link");
    fs::create_dir(&shim).unwrap();
    symlink(&bins[0], shim.join("httpd")).unwrap();
    let query = |case: &str, first: &Path, second: &Path, preferred: usize| {
        let mut entries = vec![
            first.to_owned(),
            second.to_owned(),
            temp.path().join("missing"),
        ];
        if let Some(fpm) = env::var_os("FLYENV_TEST_FPM") {
            let fpm = PathBuf::from(fpm).canonicalize().unwrap();
            entries.push(fpm.parent().unwrap().parent().unwrap().join("bin"));
        }
        if let Some(caddy) = env::var_os("FLYENV_TEST_CADDY") {
            entries.push(
                PathBuf::from(caddy)
                    .canonicalize()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .to_owned(),
            );
        }
        let path = env::join_paths(entries).unwrap();
        let named = Command::new("httpd")
            .arg("-v")
            .env("PATH", &path)
            .output()
            .unwrap();
        let explicit = Command::new(&bins[preferred]).arg("-v").output().unwrap();
        assert!(named.status.success() && explicit.status.success());
        assert_eq!(named.stdout, explicit.stdout);
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "check_private_environment",
                "--ignored",
                "--nocapture",
            ])
            .env("PATH", path)
            .env("FLYENV_PATH_CASE", case)
            .env("FLYENV_PATH_STATE", temp.path().join(case))
            .env("HOME", temp.path())
            .env("FLYENV_DATA_ROOT", temp.path().join("legacy"))
            .status()
            .unwrap();
        assert!(status.success());
    };
    query("AB", &dirs[0], &dirs[1], 0);
    query("BA", &dirs[1], &dirs[0], 1);
    query("shim", &shim, &dirs[1], 0);
}

#[test]
#[ignore = "subprocess of real_command_precedence_and_directory_membership"]
fn check_private_environment() {
    let Some(case) = env::var_os("FLYENV_PATH_CASE") else {
        return;
    };
    let case = case.to_str().unwrap();
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_APACHE_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    let app = AppContext::open(env::var_os("FLYENV_PATH_STATE").unwrap().into()).unwrap();
    let scan = |module: &str, bins: &[PathBuf]| {
        let dirs: Vec<_> = bins.iter().map(|b| b.parent().unwrap()).collect();
        let args = json!({"mode":"refresh","targets":[{"module":module,"dirs":dirs}]});
        let list: Value = serde_json::from_str(
            &app.request("application.installed", &args.to_string())
                .unwrap(),
        )
        .unwrap();
        let rows = list[0]["items"].as_array().unwrap();
        bins.iter()
            .map(|bin| {
                let row = rows.iter().find(|r| r["bin"] == json!(bin)).unwrap();
                (
                    row["inEnvironment"].as_bool().unwrap(),
                    row["inPath"].as_bool().unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    let actual = scan("apache", &bins);
    assert_eq!(
        actual,
        match case {
            "AB" => [(true, true), (true, false)],
            "BA" => [(true, false), (true, true)],
            "shim" => [(false, true), (true, false)],
            _ => panic!("unknown PATH case"),
        }
    );
    if case == "AB" {
        let first = env::split_paths(&env::var_os("PATH").unwrap())
            .next()
            .unwrap();
        let initial = fs::read_link(&first).unwrap();
        let replacement = first.with_extension("replacement");
        symlink(bins[1].parent().unwrap(), &replacement).unwrap();
        fs::rename(&replacement, &first).unwrap();
        assert_eq!(scan("apache", &bins), [(false, false), (true, true)]);
        symlink(initial, &replacement).unwrap();
        fs::rename(&replacement, &first).unwrap();
    }
    if let Some(fpm) = env::var_os("FLYENV_TEST_FPM") {
        // Its CLI directory is in PATH; the FPM's own sbin directory is absent.
        assert_eq!(
            scan("php", &[PathBuf::from(fpm).canonicalize().unwrap()]),
            [(true, false)]
        );
    }
    if let Some(caddy) = env::var_os("FLYENV_TEST_CADDY") {
        assert_eq!(
            scan("caddy", &[PathBuf::from(caddy).canonicalize().unwrap()]),
            [(true, true)]
        );
    }
    println!("{case} (inEnvironment, inPath): {actual:?}");
    app.shutdown().unwrap();
}
