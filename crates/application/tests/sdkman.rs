use flyenv_application::AppContext;

#[test]
fn sdkman_rejects_an_unsupported_candidate_before_launching_a_shell() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().join("app")).unwrap();
    let error = app
        .request("sdkman.ext.catalog", r#"{"candidate":"unregistered"}"#)
        .unwrap_err();
    assert!(error.message.contains("unknown variant"), "{error}");
}

#[cfg(unix)]
#[test]
#[ignore = "reads live Java and Maven catalogs using a disposable copy of a genuine installed SDKMAN"]
fn sdkman_read_only_catalog_keeps_real_local_and_current_markers() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    for (candidate, expected, local) in [
        ("java", "8.0.472-amzn", true),
        ("maven", "4.0.0-rc-5", false),
    ] {
        let value: serde_json::Value = serde_json::from_str(
            &app.request(
                "sdkman.ext.catalog",
                &serde_json::json!({"candidate":candidate}).to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(value["available"], true);
        let entries = value["entries"].as_array().unwrap();
        let row = entries
            .iter()
            .find(|row| row["identifier"] == expected)
            .unwrap_or_else(|| panic!("{candidate} omitted {expected}"));
        assert_eq!(row["installed"], true, "{row}");
        assert_eq!(row["local"], local, "{row}");
        assert!(
            entries.iter().any(|row| row["current"] == true),
            "{candidate} lost its current marker"
        );
    }
}
