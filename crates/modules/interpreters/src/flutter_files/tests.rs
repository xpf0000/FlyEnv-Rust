use super::*;
use std::os::unix::fs::symlink;

#[cfg(test)]
fn write(dir: &Path, rel: &str, data: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

#[cfg(test)]
fn project() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap().join("space project");
    write(
        &dir,
        PUBSPEC,
        "name: sample\ndependencies:\n  flutter: { sdk: flutter }\n  local: { path: ../lib }\n  repo: { git: { url: example, ref: main } }\ndev_dependencies:\n  flutter_test: { sdk: flutter }\nflutter:\n  uses-material-design: true\n",
    );
    (temp, dir)
}

#[test]
fn round_trip_native_and_complex_dependencies() {
    let (_temp, dir) = project();
    let kts = "android/app/build.gradle.kts";
    let groovy = "android/app/build.gradle";
    let java = "android/app/src/main/java/site/MainApplication.java";
    let kt = "android/app/src/main/kotlin/site/MainActivity.kt";
    let xml = "android/app/src/debug/AndroidManifest.xml";
    write(
        &dir,
        kts,
        "namespace = \"org.old.app\"\napplicationId = \"org.old.app\"",
    );
    write(&dir, groovy, "applicationId 'org.fallback.app'");
    write(&dir, java, "package org.old.app;\nclass MainApplication {}");
    write(&dir, kt, "class MainActivity");
    write(
        &dir,
        xml,
        r#"<activity android:name="org.old.app.MainActivity"/>"#,
    );
    for platform in ["ios", "macos"] {
        write(
            &dir,
            &format!("{platform}/Runner.xcodeproj/project.pbxproj"),
            "PRODUCT_BUNDLE_IDENTIFIER = org.old.app;",
        );
    }
    write(
        &dir,
        "web/manifest.json",
        r#"{"name":"Old","short_name":"Keep"}"#,
    );
    let before = read(&dir).unwrap();
    assert_eq!(before.org_name, "org.old");
    assert_eq!(before.dependencies.len(), 3);
    assert!(
        before
            .dependencies
            .iter()
            .any(|d| d.is_dev && d.name == "flutter_test")
    );
    let settings = Settings {
        project_name: "New App".into(),
        org_name: "org.Next".into(),
        package_names: PackageNames {
            android: "..org...Test.ID..".into(),
            web: "New Web".into(),
            ..Default::default()
        },
        dependencies: before.dependencies,
        ..Default::default()
    };
    let applied = apply(&dir, &before.revision, &settings).unwrap();
    assert!(applied.warnings.is_empty(), "{:?}", applied.warnings);
    assert!(applied.requires_pub_get(&settings.dependencies));
    let snapshot = Snapshot::load(&dir).unwrap();
    let after = snapshot.config().unwrap();
    assert_eq!(after.project_name, "new_app");
    assert_eq!(after.package_names.android, "org.test.id");
    assert_eq!(after.package_names.ios, "org.old.app");
    assert_eq!(after.package_names.desktop, "org.old.app");
    assert_eq!(after.package_names.web, "New Web");
    assert!(snapshot.text("web/manifest.json").unwrap().contains("Keep"));
    assert!(snapshot.text(groovy).unwrap().contains("org.test.id"));
    assert!(
        snapshot
            .text(java)
            .unwrap()
            .starts_with("package org.test.id;\n")
    );
    assert!(
        snapshot
            .text(kt)
            .unwrap()
            .starts_with("package org.test.id\n")
    );
    assert!(snapshot.text(xml).unwrap().contains(r#"".MainActivity""#));
    assert_eq!(snapshot.yaml["dependencies"]["local"]["path"], "../lib");
    assert_eq!(snapshot.yaml["dependencies"]["repo"]["git"]["ref"], "main");
    assert_eq!(snapshot.yaml["dependencies"]["flutter"]["sdk"], "flutter");
    assert_eq!(
        snapshot.yaml["dev_dependencies"]["flutter_test"]["sdk"],
        "flutter"
    );
    assert_eq!(snapshot.yaml["flutter"]["uses-material-design"], true);
}

#[test]
fn firebase_icon_and_independent_failures() {
    let (_temp, dir) = project();
    let sibling = dir.parent().unwrap().join("firebase.json");
    fs::write(&sibling, "{}").unwrap();
    write(&dir, "assets/logo.png", "image");
    write(&dir, "web/manifest.json", "invalid");
    let before = read(&dir).unwrap();
    let settings = Settings {
        dependencies: before.dependencies,
        package_names: PackageNames {
            web: "Site".into(),
            ..Default::default()
        },
        firebase_files: PlatformFiles {
            android: sibling.display().to_string(),
            ios: "missing".into(),
            ..Default::default()
        },
        app_icons: PlatformFiles {
            web: "assets/logo.png".into(),
            windows: "assets/logo.png".into(),
            macos: "../outside".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let result = apply(&dir, &before.revision, &settings).unwrap();
    assert!(result.requires_pub_get(&[]) && result.has_icon_config);
    assert_eq!(result.warnings.len(), 3, "{:?}", result.warnings);
    assert_eq!(
        fs::read_to_string(dir.join("android/app/google-services.json")).unwrap(),
        "{}"
    );
    let yaml = Snapshot::load(&dir).unwrap().yaml;
    assert_eq!(
        yaml["flutter_launcher_icons"]["web"]["image_path"],
        "assets/logo.png"
    );
    assert_eq!(yaml["flutter_launcher_icons"]["windows"]["icon_size"], 48);
    assert_eq!(
        yaml["dev_dependencies"]["flutter_launcher_icons"],
        "^0.14.4"
    );
}

#[test]
fn stale_revision_symlink_and_bad_yaml_never_overwrite() {
    let (_temp, dir) = project();
    let initial = fs::read(dir.join(PUBSPEC)).unwrap();
    let revision = read(&dir).unwrap().revision;
    write(&dir, "android/app/google-services.json", "external update");
    assert_eq!(
        apply(&dir, &revision, &Settings::default())
            .unwrap_err()
            .code,
        "conflict"
    );
    assert_eq!(fs::read(dir.join(PUBSPEC)).unwrap(), initial);
    symlink(dir.parent().unwrap(), dir.join("ios")).unwrap();
    assert_eq!(read(&dir).unwrap_err().code, "ownership");
    fs::remove_file(dir.join("ios")).unwrap();
    write(&dir, PUBSPEC, "name: [");
    assert_eq!(
        apply(&dir, &revision, &Settings::default())
            .unwrap_err()
            .code,
        "pubspec"
    );
    assert_eq!(fs::read_to_string(dir.join(PUBSPEC)).unwrap(), "name: [");
}

#[test]
fn xcconfig_is_the_app_id_and_test_targets_keep_their_suffix() {
    let (_temp, dir) = project();
    let info = "macos/Runner/Configs/AppInfo.xcconfig";
    let pbx = "macos/Runner.xcodeproj/project.pbxproj";
    let ios = "ios/Runner.xcodeproj/project.pbxproj";
    write(
        &dir,
        info,
        "PRODUCT_NAME = Test\nPRODUCT_BUNDLE_IDENTIFIER = org.old.app\n",
    );
    let tests = "PRODUCT_BUNDLE_IDENTIFIER = org.old.app.RunnerTests;\n";
    write(&dir, pbx, tests);
    write(
        &dir,
        ios,
        &format!(
            "{tests}PRODUCT_BUNDLE_IDENTIFIER = org.old.app;\nPRODUCT_BUNDLE_IDENTIFIER = foo.other;"
        ),
    );
    let initial = read(&dir).unwrap();
    assert_eq!(initial.package_names.desktop, "org.old.app");
    assert_eq!(initial.package_names.ios, "org.old.app");
    let settings = Settings {
        dependencies: initial.dependencies,
        package_names: PackageNames {
            ios: "org.new.ios".into(),
            desktop: "org.new.mac".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    write(&dir, info, "PRODUCT_BUNDLE_IDENTIFIER = org.user.changed\n");
    assert_eq!(
        apply(&dir, &initial.revision, &settings).unwrap_err().code,
        "conflict"
    );
    write(&dir, info, "PRODUCT_BUNDLE_IDENTIFIER = org.old.app\n");
    let current = read(&dir).unwrap();
    assert!(
        apply(&dir, &current.revision, &settings)
            .unwrap()
            .warnings
            .is_empty()
    );
    let after = Snapshot::load(&dir).unwrap();
    assert!(
        after
            .text(pbx)
            .unwrap()
            .contains("org.new.mac.RunnerTests;")
    );
    assert!(
        after
            .text(ios)
            .unwrap()
            .contains("org.new.ios.RunnerTests;")
    );
    assert!(after.text(ios).unwrap().contains("foo.other;"));
    assert_eq!(after.config().unwrap().package_names.desktop, "org.new.mac");
}

#[test]
fn preserve_template_apple_ids_and_reject_invalid_edits() {
    let (_temp, dir) = project();
    let info = "macos/Runner/Configs/AppInfo.xcconfig";
    write(
        &dir,
        info,
        "PRODUCT_BUNDLE_IDENTIFIER = com.Example.my-App\n",
    );
    for input in [
        "",
        "com.Example.my-App",
        "com.Example.bad_name",
        "com.Example.new-App",
    ] {
        let current = read(&dir).unwrap();
        let settings = Settings {
            project_name: "test_app".into(),
            dependencies: current.dependencies,
            package_names: PackageNames {
                desktop: input.into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let report = apply(&dir, &current.revision, &settings).unwrap();
        assert_eq!(report.warnings.is_empty(), !input.contains('_'));
        assert_eq!(
            read(&dir).unwrap().package_names.desktop,
            if input.contains("new-") {
                input
            } else {
                "com.Example.my-App"
            }
        );
    }
}
