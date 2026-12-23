use super::*;
use flyenv_module_api::module::{InstallationProvider, ModuleManifest, ModuleOperation};

#[cfg(test)]
fn services() -> Services {
    Services::new(PathBuf::new(), Arc::new(|_, _| panic!("unexpected launch")))
}

#[test]
fn git_only_enters_cached_results_after_a_valid_request() -> Result<()> {
    let mut registry = ModuleRegistry::default();
    registry.register(
        ModuleManifest {
            type_flag: "git",
            capabilities: &["terminal"],
        },
        || panic!("Git diagnostics must stay cold"),
    )?;
    let tools = services();
    let list =
        |flags: Value| tools.invoke(&registry, "list_services", &json!({"flags":flags}), true);
    let call = |name| tools.invoke(&registry, name, &json!({"flag":"git","version":"9"}), true);
    assert!(list(json!(["git", "unknown"])).is_err());
    assert_eq!(list(json!([]))?, json!({}));
    assert_eq!(call("list_online_versions")?, json!([]));
    assert_eq!(
        call("install_service").unwrap_err().message,
        "No online version available for git"
    );
    assert_eq!(list(json!([]))?, json!({}));
    assert_eq!(
        call("service_status")?,
        json!({"flag":"git","installed":0,"running":false,"runningVersions":[],"versions":[]})
    );
    let summary = json!({"git":{"running":false,"runningVersions":[],"versions":[]}});
    assert_eq!(list(json!(["git", "git"]))?, summary);
    assert_eq!(list(json!([]))?, summary);
    assert_eq!(call("list_config_files")?, json!([]));
    assert_eq!(call("list_log_files")?, json!([]));
    Ok(())
}

struct Npm;
#[cfg(test)]
impl SoftwareModule for Npm {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            type_flag: "n8n",
            capabilities: &[],
        }
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("fetchAllOnlineVersion", |input: Value| {
                assert_eq!(input, json!({}));
                Ok(
                    json!([{"version":"2.31.0","mVersion":"2.31","url":"https://example.invalid","internal":"private"}]),
                )
            }),
            ModuleOperation::new("openTerminal", |_: Value| -> Result<bool> {
                panic!("must not launch a terminal")
            }),
        ]
    }
}

#[test]
fn n8n_uses_its_own_catalog_without_treating_a_terminal_as_an_install() -> Result<()> {
    let mut registry = ModuleRegistry::default();
    registry.register(Npm.manifest(), || Ok(Arc::new(Npm)))?;
    let tools = services();
    let invoke = |name, version| {
        tools.invoke(
            &registry,
            name,
            &json!({"flag":"n8n","version":version,"url":"file:///unexpected"}),
            true,
        )
    };
    let online = invoke("list_online_versions", "")?;
    assert_eq!(
        online,
        json!([{"version":"2.31.0","mVersion":"2.31","url":"https://example.invalid"}])
    );
    assert_eq!(
        invoke("install_service", "2.31").unwrap_err().code,
        "missing"
    );
    assert_eq!(
        invoke("install_service", "2.31.0").unwrap_err().code,
        "unsupported_capability"
    );
    Ok(())
}

#[test]
fn online_fields_have_distinct_download_install_and_ownership_meanings() -> Result<()> {
    let input = json!({"version":"3","mVersion":"3","url":"url","bin":"bin","installed":true,"downloaded":false,"private":"secret"});
    assert_eq!(
        project(&input),
        json!({"version":"3","mVersion":"3","url":"url","bin":"bin","installed":true,"downloaded":false})
    );
    let entry = |source: &str| Installation {
        bin: format!("/fixture/{source}").into(),
        install_dir: "/fixture".into(),
        version: "3".into(),
        source: source.into(),
        in_path: false,
        in_environment: false,
        aliases: vec![],
        components: Default::default(),
        paths: Default::default(),
    };
    let mut cached = InstalledList {
        state: ListStatus::Ready,
        items: vec![entry("Homebrew"), entry("PoC")].into(),
        ..Default::default()
    };
    let mut rows = [ReleaseInfo {
        version: "3".into(),
        url: "url".into(),
        installed: true,
        managed: true,
        removal_identity: Some("secret".into()),
    }];
    assert_eq!(
        releases("php", &rows, &cached)?,
        json!([{"version":"3","url":"url","installed":true,"bin":"/fixture/PoC"}])
    );
    cached.state = ListStatus::Stale;
    assert!(releases("php", &rows, &cached)?[0].get("bin").is_none());
    cached.state = ListStatus::Ready;
    cached.items = vec![entry("PoC"), entry("PoC")].into();
    assert!(releases("php", &rows, &cached)?[0].get("bin").is_none());
    rows[0].version = "3.25.0-0.1.pre-beta".into();
    assert_eq!(
        releases("flutter", &rows, &cached)?[0]["mVersion"],
        "3.25.0-0.1.pre"
    );
    Ok(())
}

struct Empty(&'static str);
impl SoftwareModule for Empty {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            type_flag: self.0,
            capabilities: &["installations"],
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
}
impl InstallationProvider for Empty {
    fn scan(&self, _: &[PathBuf]) -> Result<Vec<Installation>> {
        Ok(vec![])
    }
}

#[test]
fn all_queryable_flags_include_empty_tables_and_exclude_stale_scans() -> Result<()> {
    let tools = services();
    let mut registry = ModuleRegistry::default();
    for flag in &CATALOG.queryable {
        if flag == "git" {
            continue;
        }
        let name = flag.as_str();
        registry.register(Empty(name).manifest(), move || Ok(Arc::new(Empty(name))))?;
    }
    let all = tools.invoke(
        &registry,
        "list_services",
        &json!({"flags":CATALOG.queryable}),
        true,
    )?;
    assert_eq!(all.as_object().unwrap().len(), 51);
    for flag in &CATALOG.queryable {
        assert_eq!(all[flag], git_summary(), "{flag}");
    }
    assert_eq!(
        all,
        tools.invoke(&registry, "list_services", &json!({}), true)?
    );
    registry.invalidate_lists()?;
    assert_eq!(
        tools.invoke(&registry, "list_services", &json!({}), true)?,
        json!({"git":git_summary()})
    );
    Ok(())
}

// Check the real composition, without activating a single module factory,
// touching the user's search path or fetching live catalogs.
#[test]
fn macos_catalog_flags_match_registered_capabilities() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let (registry, _terminal) = crate::composition::register(
        root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.to_owned(),
        )),
        Arc::default(),
        Arc::new(crate::licensing::Authority::new(root)),
        Arc::new(crate::plugins::Catalog::new(root)),
    )?;
    let manifests: BTreeMap<_, _> = registry
        .manifests()
        .into_iter()
        .map(|m| (m.type_flag, m.capabilities))
        .collect();
    assert_eq!(CATALOG.queryable.len(), 51);
    assert_eq!(CATALOG.installable.len(), 49);
    for flag in &CATALOG.queryable {
        let caps = manifests[flag.as_str()];
        assert!(
            flag == "git" || caps.contains(&"installations"),
            "missing installation source for {flag}"
        );
        assert_eq!(
            CATALOG.installable.contains(flag),
            !matches!(flag.as_str(), "pure-ftpd" | "node")
        );
        assert!(registry.loaded(flag).is_none());
    }
    // The remaining flags have their own catalog or do not expose a macOS
    // static release provider yet. Newly added providers are accepted.
    for flag in &CATALOG.installable {
        if manifests[flag.as_str()].contains(&"versions") {
            continue;
        }
        assert!(
            matches!(
                flag.as_str(),
                "git"
                    | "n8n"
                    | "apache"
                    | "caddy"
                    | "elasticsearch"
                    | "frankenphp"
                    | "java"
                    | "mailpit"
                    | "mariadb"
                    | "meilisearch"
                    | "memcached"
                    | "minio"
                    | "mongodb"
                    | "mysql"
                    | "perl"
                    | "postgresql"
                    | "python"
                    | "rabbitmq"
                    | "redis"
                    | "ruby"
                    | "tomcat"
                    | "typesense"
            ),
            "lost the version provider for {flag}"
        );
    }
    Ok(())
}
