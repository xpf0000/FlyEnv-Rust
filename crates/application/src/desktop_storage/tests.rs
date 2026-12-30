use super::*;
#[test]
#[ignore = "requires the synthetic Electron database in tests/parity/desktop-storage/Fixture.cjs"]
fn electron_reader() {
    let home = std::path::PathBuf::from(std::env::var_os("FLYENV_IDB_FIXTURE").unwrap());
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-idb-test-")
    );
    let profile = home.join("Library/Application Support/PhpWebStudy");
    for store in [super::Store::Indexed, super::Store::Local] {
        let indexed = store == super::Store::Indexed;
        let dir = reader::directory(&profile, store).unwrap().unwrap();
        let items = reader::snapshot(&dir, store).unwrap().unwrap();
        eprintln!("Indexed {indexed}: {} records", items.len());
        for (k, v) in &items {
            assert!(v.is_ok(), "failed to decode synthetic record {k}");
        }
        if indexed {
            assert_eq!(
                items["flyenv-bun-projects"].as_ref().unwrap()[0]["comment"],
                "中文 🌏"
            );
            assert!(!items.contains_key("flyenv-python-projects"));
            assert_eq!(
                items["flyenv-java-projects"].as_ref().unwrap()[0]["id"],
                "latest-java"
            );
            assert_eq!(
                items["flyenv-markdown-preview"].as_ref().unwrap()["tabs"]["tab-1"]["md"]
                    .as_str()
                    .unwrap()
                    .chars()
                    .count(),
                120000
            );
            assert_eq!(
                items["flyenv-code-playground"].as_ref().unwrap()["tabs"]["tab-1"]["content"]
                    .as_str()
                    .unwrap()
                    .len(),
                280000
            );
        } else {
            assert_eq!(items["PWS-HOST-TAB"].as_ref().unwrap(), "tomcat");
            assert!(items.contains_key("localforage/flyenv-python-projects"));
            assert!(!items.contains_key("flyenv-license-alert-date"));
        }
    }
}
