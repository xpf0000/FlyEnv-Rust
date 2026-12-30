use super::*;
use crate::{Installed, Runtime, flutter_probe};
use flyenv_platform::version_cache::{Fingerprint, VersionCache};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

#[cfg(test)]
fn module(root: &Path, bin: &Path) -> InterpreterModule {
    let app = InterpreterModule::new(
        Runtime::Flutter,
        root,
        Arc::new(VersionCache::new(root.join("cache"))),
        Arc::default(),
        Arc::new(|| Ok(false)),
    )
    .unwrap();
    app.verified.lock().unwrap().insert(
        bin.into(),
        Installed {
            version: "3.41.9".into(),
            dir: bin.parent().unwrap().into(),
            identity: Fingerprint::read(bin).unwrap(),
            flutter_metadata: Some(flutter_probe::metadata(bin).unwrap()),
        },
    );
    app
}
fn create(parent: &Path, bin: &Path) -> Create {
    Create {
        parent_dir: parent.into(),
        template: Template::Package,
        settings: Settings {
            project_name: "test_app".into(),
            org_name: "com.example".into(),
            ..Default::default()
        },
        check_outdated: false,
        flutter_bin: bin.display().to_string(),
    }
}

#[test]
fn create_edit_reject_overwrite_and_retain_partial_results() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let home = root.join("data");
    let parent = root.join("my projects");
    fs::create_dir(&home).unwrap();
    fs::create_dir(&parent).unwrap();
    let bin = root.join("test flutter");
    fs::write(&bin,r#"#!/bin/sh
case "$*" in
  "create --template=package --org com.example test_app")
    mkdir test_app && printf 'name: test_app\ndependencies:\n  sample: any\n' >test_app/pubspec.yaml ;;
  "pub get") echo offline >&2; exit 1 ;;
  "pub outdated --json") echo '{"packages":[{"package":"sample","kind":"direct","current":null,"latest":{"version":"2.0"}}]}' ;;
  *) exit 2 ;;
esac
"#).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let app = module(&home, &bin);
    let make = || create(&parent, &bin);
    let mut bad = make();
    bad.settings.project_name = "../outside".into();
    assert_eq!(app.create_flutter(bad).err().unwrap().code, "name");
    let project = parent.join("test_app");
    symlink(root.join("nonexistent"), &project).unwrap();
    assert_eq!(app.create_flutter(make()).err().unwrap().code, "exists");
    fs::remove_file(&project).unwrap();
    let report = app.create_flutter(make()).unwrap();
    assert_eq!(report.project_path, project);
    assert!(!report.output.contains("offline"));
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(
        flutter_files::read(&project).unwrap().dependencies[0].name,
        "sample"
    );
    assert_eq!(app.create_flutter(make()).err().unwrap().code, "exists");
    let read = || {
        app.read_flutter(Read {
            project_dir: project.clone(),
            check_outdated: true,
            flutter_bin: make().flutter_bin,
        })
    };
    let state = read().unwrap();
    assert_eq!(state.outdated[0].latest, "2.0");
    assert_eq!(state.outdated[0].current, "");
    let edit = || Apply {
        project_dir: project.clone(),
        revision: state.config.revision.clone(),
        settings: Settings {
            project_name: "renamed".into(),
            ..Default::default()
        },
        check_outdated: false,
        flutter_bin: make().flutter_bin,
    };
    let busy = app.project_command().unwrap();
    assert_eq!(app.apply_flutter(edit()).err().unwrap().code, "busy");
    drop(busy);
    let empty = app.apply_flutter(edit()).unwrap();
    assert!(empty.warnings.is_empty() && !empty.output.contains("offline"));
    assert!(read().unwrap().config.dependencies.is_empty());
    assert_eq!(app.apply_flutter(edit()).err().unwrap().code, "conflict");
    assert_eq!(read().unwrap().config.project_name, "renamed");
    let mut selected = edit();
    selected.revision = read().unwrap().config.revision;
    selected.settings.dependencies = state.config.dependencies.clone();
    selected.check_outdated = true;
    let report = app.apply_flutter(selected).unwrap();
    assert!(report.output.contains("offline"));
    assert!(report.warnings.iter().any(|w| w.contains("pub get")));
    assert_eq!(report.outdated[0].latest, "2.0");
    // The original treats a Linux-only icon as an icon request even though
    // there is no Linux-specific launcher key.
    let mut icon = edit();
    icon.revision = read().unwrap().config.revision;
    icon.settings.app_icons.linux = "linux.png".into();
    let report = app.apply_flutter(icon).unwrap();
    assert!(report.output.contains("offline"));
    assert!(report.warnings.iter().any(|w| w.contains("Linux icon")));
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("flutter_launcher_icons"))
    );
}

#[test]
#[ignore = "requires isolated HOME, PUB_CACHE and an unpacked private SDK copy"]
fn official_sdk_project() {
    let bin = PathBuf::from(std::env::var_os("FLYENV_TEST_FLUTTER").unwrap())
        .canonicalize()
        .unwrap();
    let home = PathBuf::from(std::env::var_os("HOME").unwrap())
        .canonicalize()
        .unwrap();
    assert!(bin.starts_with(&home) && home.join("isolated-flutter-test").is_file());
    let temp = tempfile::tempdir_in(home).unwrap();
    let root = temp.path();
    let data = root.join("data");
    fs::create_dir(&data).unwrap();
    let app = module(&data, &bin);
    let report = app.create_flutter(create(root, &bin)).unwrap();
    assert!(report.project_path.join("lib/test_app.dart").is_file());
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let config = flutter_files::read(&report.project_path).unwrap();
    assert_eq!(config.project_name, "test_app");
    assert!(
        config
            .dependencies
            .iter()
            .any(|d| d.is_dev && d.name == "flutter_test" && d.version.contains("sdk"))
    );
    assert!(
        config
            .dependencies
            .iter()
            .any(|d| d.is_dev && d.name == "flutter_lints")
    );
    let mut settings = create(root, &bin).settings;
    settings.project_name = "renamed".into();
    settings.dependencies = config.dependencies;
    let result = app
        .apply_flutter(Apply {
            project_dir: report.project_path.clone(),
            revision: config.revision,
            settings,
            check_outdated: false,
            flutter_bin: bin.display().to_string(),
        })
        .unwrap();
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert_eq!(
        flutter_files::read(&report.project_path)
            .unwrap()
            .project_name,
        "renamed"
    );
}
