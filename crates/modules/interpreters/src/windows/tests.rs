//! Execute deterministic no-network launcher doubles on the development Mac.
//! Production code still uses the real Windows scan, cache, and module API.
use super::*;
use flyenv_core::language_projects::ProjectRuntime;
use flyenv_module_api::module::SoftwareModule;
use flyenv_platform::version_cache::VersionCache;
use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};

fn fixture<S: ProjectSource>(root: &Path, folder: &str, script: &str) -> Projects<S> {
    let bin = root.join("app").join(folder).join(S::FILE);
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::write(&bin, format!("#!/bin/sh\nset -eu\n{script}\n")).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let provider = Projects::<S>::new(
        root,
        Arc::new(VersionCache::new(root.join("cache"))),
        Arc::new(|| Ok(true)),
    )
    .unwrap();
    let ops = provider.operations();
    for name in [
        "saveProject",
        "projects",
        "projectFiles",
        "openProject",
        "removeProject",
    ] {
        assert!(ops.iter().any(|op| op.name == name), "{name}");
    }
    drop(ops);
    provider
}

fn check<S: ProjectSource>(folder: &str, script: &str, expected: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = fixture::<S>(&root, folder, script);
    let bin = root.join("app").join(folder).join(S::FILE);
    assert!(module.known(&bin).is_err());
    let rows = module.discover().unwrap();
    assert_eq!(rows.len(), 1, "{}", S::MODULE.type_flag);
    assert_eq!(rows[0].bin, bin);
    assert_eq!(rows[0].version, expected);
    let (version, install) = module.known(&bin).unwrap();
    assert_eq!(version, expected);
    assert_eq!(install, rows[0].install_dir);
    assert_eq!(
        module.installations().unwrap().command_path(&rows[0]),
        Some(bin.as_path())
    );
    fs::write(&bin, b"changed runtime").unwrap();
    assert!(module.known(&bin).is_err());
}

#[test]
fn windows_language_choices_use_the_original_flags_and_live_files() {
    check::<Erlang>("erlang-27.1/bin", "exit 1", "27.1");
    check::<Ruby>(
        "ruby/v3.4/bin",
        r#"test "$*" = "-v"; echo "ruby 3.4.1p32""#,
        "3.4.1",
    );
    check::<Perl>(
        "perl/5/bin",
        r#"test "$*" = "--version"; echo "This is perl 5 (v5.40.2)""#,
        "5.40.2",
    );
    check::<Rust>(
        "rust/v1/cargo/bin",
        r#"test "$*" = "--version"; echo "rustc 1.91.0 (default)""#,
        "1.91.0",
    );
    check::<Zig>(
        "zig/0.15",
        r#"test "$*" = "version"; printf '0.15.0-dev.20+abc\r\n'; echo diagnostic >&2"#,
        "0.15.0-dev.20+abc\r\n",
    );
    check::<RoadRunner>(
        "roadrunner/2025",
        r#"test "$*" = "version"; echo "RR version v2025.1.3" >&2"#,
        "2025.1.3",
    );
    check::<SwooleCli>(
        "swoole-cli/6/bin",
        r#"test "$1" = "-c"; test -f "$2"; test "$3" = "--ri"; echo "Version => 6.1.0""#,
        "6.1.0",
    );
    check::<DotNet>(
        "dotnet/9",
        r#"test "$*" = "--info"; test "$DOTNET_CLI_UI_LANGUAGE" = "en"; printf 'Host:\n  Version: 9.0.1\n' >&2; exit 1"#,
        "9.0.1",
    );
    check::<Flutter>(
        "static-flutter-3/flutter/bin",
        r#"test "$*" = "--version"; echo "Flutter 3.40.1 • channel stable""#,
        "3.40.1",
    );
}

#[test]
fn a_folder_hint_cannot_select_a_dotnet_or_publish_a_path() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = fixture::<DotNet>(&root, "dotnet/9.0.2", "exit 1");
    let report = module
        .installations()
        .unwrap()
        .scan_report_in_batch(&[], &Default::default())
        .unwrap();
    assert!(report.items.is_empty());
    assert_eq!(report.issues.len(), 1);
    assert!(module.known(&report.issues[0].bin).is_err());
}

#[test]
fn flutter_sdk_files_participate_in_binding_and_refresh() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = fixture::<Flutter>(&root, "flutter/3/bin", "cat ../version");
    let metadata = root.join("app/flutter/3/version");
    fs::write(&metadata, "Flutter 3.40.1").unwrap();
    let row = module.discover().unwrap().remove(0);
    assert_eq!(row.version, "3.40.1");
    fs::write(&metadata, "Flutter 3.42.23").unwrap();
    assert!(module.known(&row.bin).is_err());
    assert_eq!(module.discover().unwrap()[0].version, "3.42.23");
}

#[test]
fn zig_newest_first_preserves_the_complete_probe_result() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    fixture::<Zig>(&root, "zig/0.13", r#"printf '0.13.0\r\n'"#);
    let module = fixture::<Zig>(&root, "zig/0.15", r#"printf '0.15.0-dev.20+abc\r\n'"#);
    let rows = module.discover().unwrap();
    let versions: Vec<_> = rows.iter().map(|r| r.version.as_str()).collect();
    assert_eq!(versions, ["0.15.0-dev.20+abc\r\n", "0.13.0\r\n"]);
}

#[test]
fn quick_edits_refresh_the_environment_only_for_the_preset_providers() {
    use serde_json::{Value, json};

    fn check_refresh<S: ProjectSource>(expected: bool) {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let project = base.join("client");
        fs::create_dir_all(&project).unwrap();
        let root = base.join("data");
        let provider = Projects::<S>::new(
            &root,
            Arc::new(VersionCache::new(base.join("cache"))),
            Arc::new(|| Ok(true)),
        )
        .unwrap();
        let call = |op: &str, args: Value| -> Value {
            let operations = provider.operations();
            let request = operations.iter().find(|item| item.name == op).unwrap();
            serde_json::from_str(&request.invoke(&args.to_string()).unwrap()).unwrap()
        };
        let list = call("projects", json!({}));
        let item = json!({"id":"","path":project,"comment":"","binVersion":"","binBin":"","binPath":"",
            "isService":false,"runCommand":"","runFile":"","commandType":"command","projectPort":3000,
            "additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"","envVarType":"none",
            "envVar":"","envFile":"","runInTerminal":false,"isSudo":false,"launchPreset":"custom"});
        let registered = call(
            "saveProject",
            json!({"revision":list["revision"],"project":item,"fullEdit":true,"shellDirectory":project}),
        );
        let env = project.join(".flyenv");
        assert!(env.is_file(), "{registered}");
        fs::remove_file(&env).unwrap();
        let mut edit = registered["items"][0].clone();
        edit["comment"] = json!("updated");
        let result = call(
            "saveProject",
            json!({"revision":registered["revision"],"project":edit,"fullEdit":false,"shellDirectory":project}),
        );
        assert_eq!(result["items"][0]["comment"], "updated");
        assert_eq!(env.is_file(), expected, "{}: {result}", S::MODULE.type_flag);
    }
    check_refresh::<Ruby>(false);
    check_refresh::<RoadRunner>(true);
    check_refresh::<SwooleCli>(true);
}
