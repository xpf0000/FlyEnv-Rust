use super::*;

pub(super) fn verify(root: &Path, case: &str) -> Outcome {
    let dir = root.join("llama-cpp");
    let file = dir.join("flyenv-llama-cpp-settings-v2.json");
    let catalogue = dir.join("models.json");
    // A browser record does not install or activate the plugin.
    assert!(!dir.exists());
    assert!(
        root.join("desktop-storage/flyenv-llama-cpp-desktop.json")
            .is_file()
    );
    let active = flyenv_llama_cpp::LlamaModule::new(root);
    if case == "llama-invalid" {
        assert!(matches!(active,Err(e) if e.code=="invalidSettings"));
        assert!(!file.exists() && !catalogue.exists());
        return Ok(());
    }
    {
        use flyenv_module_api::module::SoftwareModule;
        let active = active?;
        let operations = active.operations();
        let load = operations
            .iter()
            .find(|op| op.name == "loadSettings")
            .unwrap();
        load.invoke("{}")?;
    }
    if case == "llama-unknown" {
        assert!(!catalogue.exists() && !file.exists());
        let staged = read(&root.join("desktop-storage/flyenv-llama-cpp-desktop.json"));
        for model in staged["models"].as_array().unwrap() {
            let path = Path::new(model["localPath"].as_str().unwrap());
            fs::rename(path.with_extension("offline"), path)?;
        }
        drop(flyenv_llama_cpp::LlamaModule::new(root)?);
        assert_eq!(read(&file)["service"]["port"], 8310);
        assert_eq!(read(&catalogue).as_array().unwrap().len(), 2);
        return Ok(());
    }
    let saved = read(&file);
    assert_eq!(saved["schemaVersion"], 2);
    assert_eq!(saved["initialBase"]["threads"], 3);
    assert!(saved["service"].get("apiKeyFile").is_none());
    if case == "llama" {
        assert_eq!(saved["revision"], 4);
        assert_eq!(saved["service"]["port"], 8310);
        let files = read(&catalogue);
        assert_eq!(files.as_array().unwrap().len(), 2);
        let order = saved["profileOrder"].as_array().unwrap();
        assert_eq!(order.len(), 2);
        assert!(order[0].as_str() > order[1].as_str());
        assert_eq!(order[1], saved["selectedModelKey"]);
        assert_eq!(files[0]["managedRoot"], saved["service"]["modelsDirectory"]);
    } else {
        assert_eq!(saved["service"]["port"], 8123);
        assert_eq!(saved["revision"], 0);
        assert_eq!(saved["profileOrder"], json!([]));
    }
    let mut edited = saved;
    edited["service"]["port"] = json!(8127);
    fs::write(&file, serde_json::to_vec(&edited)?)?;
    drop(flyenv_llama_cpp::LlamaModule::new(root)?);
    assert_eq!(read(&file), edited);
    Ok(())
}
