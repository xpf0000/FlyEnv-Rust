// Mirror the two distinct vendors in java-online-installed-status-test.ts.
use super::*;

#[cfg(target_arch = "aarch64")]
const ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
const ARCH: &str = "x64";

fn sources() -> Value {
    json!([
        {"type":"Temurin","version":"21.0.8","url":format!("https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.8%2B9/OpenJDK21U-jdk_{ARCH}_mac_hotspot_21.0.8_9.tar.gz")},
        {"type":"Zulu","version":"21.0.8","url":format!("https://cdn.azul.com/zulu/bin/zulu21.44.17-ca-jdk21.0.8-macosx_{ARCH}.tar.gz")}
    ])
}

#[test]
fn same_release_different_sources() {
    check(None);
}

#[test]
#[ignore = "requires matching Temurin and Zulu JDK archives in FLYENV_JAVA_VENDORS"]
fn same_release_official_archives() {
    let path = std::env::var_os("FLYENV_JAVA_VENDORS").unwrap();
    check(Some(Path::new(&path)));
}

fn check(fixtures: Option<&Path>) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    api(&app, "javaPreferences.get", json!({}));
    let cache = home.join("java/cache");
    let rows = sources();
    catalog(&cache, rows.clone());
    let catalog = || api(&app, "java.catalog", json!({}));
    let keys = ["Temurin-21.0.8", "Zulu-21.0.8"];
    let file = "Contents/Home/bin/java";
    for (index, key) in keys.iter().enumerate() {
        let name = format!("static-{key}");
        let archive_name = format!("{name}.tar.gz");
        if let Some(fixtures) = fixtures {
            fs::copy(fixtures.join(&archive_name), cache.join(&archive_name)).unwrap();
        } else {
            let root = if index == 0 {
                "jdk-21.0.8+9".to_owned()
            } else {
                format!("zulu21.44.17-ca-jdk21.0.8-macosx_{ARCH}/zulu-21.jdk")
            };
            archive(&cache, &name, &root, file, r#"openjdk version "21.0.8""#);
        }
        let list = catalog();
        assert_eq!(list[index]["version"], *key);
        assert_eq!(list[index]["url"], rows[index]["url"]);
        assert_eq!(list[index]["installed"], false);
        if index == 1 {
            assert_eq!(list[0]["installed"], true);
        }
        install(&app, "java", key);
        let receipt = home
            .join("java/packages")
            .join(name)
            .join(".flyenv-install.json");
        let receipt: Value = serde_json::from_slice(&fs::read(receipt).unwrap()).unwrap();
        assert_eq!(receipt["url"], rows[index]["url"]);
    }
    let installed = api(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"java","dirs":[]}]}),
    );
    for key in keys {
        let bin = home.join(format!("java/packages/static-{key}/{file}"));
        assert!(
            installed[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin) && row["version"] == "21.0.8"),
            "{installed}"
        );
    }
    if fixtures.is_some() {
        let file = home.join(
            "java/packages/static-Zulu-21.0.8/Contents/Home/legal/java.management.rmi/LICENSE",
        );
        assert!(file.symlink_metadata().unwrap().is_file());
        assert_eq!(
            fs::read(&file).unwrap(),
            fs::read(
                file.parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("java.base/LICENSE")
            )
            .unwrap()
        );
    }
    let selected = catalog();
    let remove = |key: &str, i: usize| {
        app.request("java.uninstall",&json!({
        "version":key, "confirmation":"Force Delete","confirmed":true,"removalIdentity":selected[i]["removalIdentity"],
    }).to_string())
    };
    assert!(remove(keys[0], 1).is_err());
    remove(keys[0], 0).unwrap();
    let remaining = catalog();
    assert_eq!(remaining[0]["installed"], false);
    assert_eq!(remaining[1]["installed"], true);
    remove(keys[1], 1).unwrap();
    assert_eq!(catalog()[1]["installed"], false);
}
