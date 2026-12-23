// Replays the assertions from 8b24415a:scripts/mcp-context-regression-test.ts
// with in-memory installations and a disposable owner directory.
use super::*;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, ServiceProvider, SoftwareModule},
    service::ServiceAction,
};
use std::fs;

fn installation(root: &Path, version: &str) -> Installation {
    let dir = root.join(version);
    Installation {
        bin: dir.join("server"),
        version: version.into(),
        install_dir: dir,
        source: "fixture".into(),
        in_path: false,
        in_environment: false,
        aliases: vec![],
        components: Default::default(),
        paths: Default::default(),
    }
}

struct Fixture {
    flag: &'static str,
    root: PathBuf,
    version: &'static str,
    running: bool,
}

impl SoftwareModule for Fixture {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            type_flag: self.flag,
            capabilities: &["installations", "service"],
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        assert_eq!(version, Some(self.version));
        assert_eq!(
            bin,
            Some(self.root.join(self.version).join("server").as_path())
        );
        let file = match (logs, self.flag) {
            (true, _) => "test.log",
            (false, "php") => "php.ini",
            _ => "my.cnf",
        };
        Ok(vec![(file.into(), self.root.join(file))])
    }
}
impl InstallationProvider for Fixture {
    fn scan(&self, _: &[PathBuf]) -> Result<Vec<Installation>> {
        let mut item = installation(&self.root, self.version);
        if self.flag == "php" {
            item.paths.insert("phpBin".into(), self.root.join("php"));
            item.paths
                .insert("phpConfig".into(), self.root.join("php-config84"));
        }
        if self.flag == "mysql" {
            item.components
                .insert("rootPassword".into(), "synthetic".into());
        }
        Ok(vec![item])
    }
}
#[cfg(test)]
impl ServiceProvider for Fixture {
    fn status(&self) -> Result<ServiceStatus> {
        let mut status = ServiceStatus::default();
        if self.running {
            status.state = Phase::Running;
            status.bin = Some(self.root.join(self.version).join("server"));
        }
        Ok(status)
    }
    fn control(&self, _: ServiceAction, _: Option<&Path>) -> Result<ServiceStatus> {
        panic!("context is read-only")
    }
}
fn setup(root: &Path) -> Result<ModuleRegistry> {
    let mut registry = ModuleRegistry::default();
    for (flag, version, running) in [
        ("mysql", "8.4.1", true),
        ("php", "8.4.0", true),
        ("caddy", "2.0.0", false),
        ("nginx", "1.25.0", true),
    ] {
        let fixture = Arc::new(Fixture {
            flag,
            root: root.into(),
            version,
            running,
        });
        registry.register(fixture.manifest(), move || Ok(fixture.clone()))?;
    }
    Ok(registry)
}

#[test]
fn running_then_selected_then_first_and_explicit_version() -> Result<()> {
    let root = Path::new("/fixture");
    let mut set = Versions {
        rows: vec![
            installation(root, "1"),
            installation(root, "2"),
            installation(root, "3"),
        ]
        .into(),
        selected: "/fixture/2/server".into(),
        running: vec![ServiceStatus {
            state: Phase::Running,
            bin: Some("/fixture/3/server".into()),
            ..Default::default()
        }],
    };
    assert_eq!(set.resolve("test", Some("1"))?.version, "1");
    assert!(set.resolve("test", Some("4")).is_err());
    assert_eq!(set.resolve("test", None)?.version, "3");
    set.running.clear();
    assert_eq!(set.resolve("test", None)?.version, "2");
    set.selected.clear();
    assert_eq!(set.resolve("test", None)?.version, "1");
    assert!(Versions::default().resolve("test", None).is_err());
    Ok(())
}

#[test]
fn service_database_and_maps_use_the_selected_installation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let registry = setup(&root)?;
    let call = |name, args, mask| invoke(&registry, &root, name, &args, mask);
    let db = json!({"flag":"mysql","version":"8.4.1"});
    fs::write(
        root.join("my.cnf"),
        "[mysqld]\nport=3307\ndatadir=/fixture/mysql84\n",
    )?;
    let info = call("get_database_connection_info", db.clone(), false)?;
    assert_eq!(info["port"], 3307);
    assert_eq!(info["password"], "synthetic");
    assert_eq!(info["socket"], "/tmp/mysql.sock");
    assert_eq!(info["running"], true);
    assert_eq!(info["sourceHints"]["port"], "config");
    assert_eq!(info["sourceHints"]["socket"], "default");
    for (name, key) in [
        ("get_database_connection_info", "password"),
        ("get_service_exec_info", "rootPassword"),
    ] {
        let masked = call(name, db.clone(), true)?;
        assert_eq!(masked[key], "******");
        assert!(!masked.to_string().contains("synthetic"));
    }
    let map = call(
        "get_managed_file_map",
        json!({"scope":"service","flag":"mysql"}),
        false,
    )?;
    assert_eq!(map["identity"]["version"], "8.4.1");
    assert_eq!(map["files"]["data"][0]["path"], "/fixture/mysql84");
    assert_eq!(map["files"]["config"][0]["exists"], true);
    assert!(!map.to_string().contains("synthetic"));
    let php = call("get_service_exec_info", json!({"flag":"php"}), false)?;
    assert_eq!(php["phpBin"], json!(root.join("php")));
    assert_eq!(php["phpConfig"], json!(root.join("php-config84")));
    assert!(php["rootPassword"].is_null());
    assert!(
        call(
            "get_database_connection_info",
            json!({"flag":"nginx"}),
            false
        )
        .is_err()
    );
    assert!(
        call(
            "get_service_exec_info",
            json!({"flag":"mysql","version":"1.1"}),
            true
        )
        .is_err()
    );
    for args in [
        json!({}),
        json!({"scope":"service"}),
        json!({"scope":"site"}),
        json!({"scope":"other"}),
    ] {
        assert!(call("get_managed_file_map", args, false).is_err());
    }
    Ok(())
}

#[test]
fn site_context_selects_runtime_and_never_discloses_key_in_urls() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let registry = setup(&root)?;
    let path = root.join("hosts/host.json");
    fs::create_dir(root.join("hosts"))?;
    fs::write(root.join(".env"), "")?;
    let mut row = json!({"id":11,"name":"demo.test","type":"php","useSSL":true,"autoSSL":false,
        "ssl":{"cert":root.join("cert.pem"),"key":root.join("private-key.pem")},
        "alias":"www.demo.test\n api.demo.test \n www.demo.test\n","root":root,
        "phpVersion":84,"port":{"nginx":8080,"nginx_ssl":443},"envFile":root.join(".env"),"startCommand":"yarn dev"});
    fs::write(&path, json!([row]).to_string())?;
    let query = |tool| {
        invoke(
            &registry,
            &root,
            tool,
            &json!({"siteName":"demo.test"}),
            false,
        )
    };
    let urls = query("resolve_site_urls")?;
    assert_eq!(urls["primaryUrl"], "https://demo.test");
    assert_eq!(
        urls["aliases"],
        json!(["www.demo.test", "api.demo.test", "www.demo.test"])
    );
    assert_eq!(urls["urls"].as_array().unwrap().len(), 6);
    assert_eq!(urls["urls"][2], "http://www.demo.test:8080");
    assert_eq!(urls["ssl"]["keyMasked"], "******");
    assert!(!urls.to_string().contains("private-key.pem"));
    let runtime = query("resolve_site_runtime")?;
    assert_eq!(runtime["php"]["resolvedVersion"], "8.4.0");
    assert_eq!(runtime["php"]["running"], true);
    assert_eq!(runtime["webServer"]["preferred"], "nginx");
    assert_eq!(runtime["projectRuntime"]["startCommand"], "yarn dev");
    assert_eq!(runtime["managedFiles"]["log"][0]["name"], "nginx-access");
    let map = invoke(
        &registry,
        &root,
        "get_managed_file_map",
        &json!({"scope":"site","name":"demo.test"}),
        true,
    )?;
    assert_eq!(map["identity"]["id"], 11);
    assert_eq!(map["files"]["cert"][1]["name"], "ssl-key");
    assert_eq!(map["files"]["env"][0]["exists"], true);
    assert!(!root.join("vhost").exists());
    row["phpVersion"] = json!(81);
    fs::write(&path, json!([row]).to_string())?;
    let absent = query("resolve_site_runtime")?;
    assert!(absent["php"]["resolvedVersion"].is_null());
    assert_eq!(absent["warnings"][0], "Configured PHP 81 is not installed.");
    Ok(())
}
