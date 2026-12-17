//! Pinned upstream package through the production marketplace, with loopback delivery.
use super::*;

const KEY: &str = "llama-cpp";
const VERSION: &str = "0.2.11";
const DIGEST: &str = "918c1f29e69bc6a2ef0aabfe82b294796c989ad87d77c916ae70bbf2d74248c3";

#[test]
#[ignore = "Requires the pinned official llama.cpp plugin archive"]
fn approved_llama_package_and_host_lifecycle() -> Result<()> {
    let path = env::var_os("FLYENV_TEST_LLAMA_ARCHIVE").ok_or_else(|| {
        Error::new(
            "fixture",
            "Set FLYENV_TEST_LLAMA_ARCHIVE to the pinned package",
        )
    })?;
    sandbox(None, None, None, None, None, None, Some(Path::new(&path)))
}

pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let app = open(&root)?;
    let package = fs::read(base.join("llama-package"))?;
    assert_eq!(format!("{:x}", Sha256::digest(&package)), DIGEST);
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    let artifact = format!("{url}/demo.flyenv-plugin");
    fs::write(
        base.join("registry.json"),
        json!({
            "plugins":[{"id":KEY,"name":"llama.cpp","version":VERSION,"apiVersion":1,
                "artifact":{"url":artifact,"sha256":DIGEST}}]
        })
        .to_string(),
    )?;
    let request = json!({"id":KEY,"version":VERSION,"apiVersion":1,
        "source":"official","sha256":DIGEST,"artifactUrl":artifact});
    let settings = || call(&app, "llama-cpp.ext.loadSettings", json!({}));
    let enabled = |enabled| call(&app, "plugins.toggle", json!({"id":KEY,"enabled":enabled}));
    let executable = || -> Result<Value> {
        Ok(call(&app, "plugins.catalog", json!({}))?["items"][0]["executable"].clone())
    };
    let owner = root.join(KEY);
    assert!(settings().is_err());
    assert!(!owner.exists());
    assert_eq!(
        call(&app, "plugins.install", request.clone())
            .unwrap_err()
            .code,
        "license"
    );
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );

    assert_eq!(call(&app, "plugins.install", request.clone())?, true);
    assert!(base.join("package-requested").is_file());
    assert!(
        root.join("plugins")
            .join(KEY)
            .join(VERSION)
            .join("fork/index.mjs")
            .is_file()
    );
    assert_eq!(executable()?, true);
    assert_eq!(
        call(&app, "llama-cpp.status", json!({}))?["state"],
        "stopped"
    );
    let before = settings()?;
    let mut service = before["service"].clone();
    service["port"] = json!(8951);
    let configured = call(
        &app,
        "llama-cpp.ext.saveService",
        json!({"value":service,"expected":before["service"]["revision"]}),
    )?;

    enabled(false)?;
    assert_eq!(executable()?, false);
    assert!(settings().is_err());
    enabled(true)?;
    assert_eq!(settings()?, configured);
    assert_eq!(call(&app, "plugins.install", request)?, true);
    assert_eq!(settings()?, configured);
    assert_eq!(call(&app, "plugins.uninstall", json!({"id":KEY}))?, true);
    assert!(settings().is_err());
    assert!(owner.join("flyenv-llama-cpp-settings-v2.json").is_file());
    assert!(!root.join("plugins").join(KEY).join(VERSION).exists());
    println!(
        "Pinned llama.cpp package installed, admitted, disabled, re-enabled, reinstalled and removed"
    );
    Ok(())
}
