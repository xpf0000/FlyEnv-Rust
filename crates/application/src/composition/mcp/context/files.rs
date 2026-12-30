use super::*;

#[derive(serde::Serialize)]
pub(super) struct Item {
    name: String,
    path: PathBuf,
    exists: bool,
}

#[derive(Default, serde::Serialize)]
pub(super) struct Groups {
    env: Vec<Item>,
    pub config: Vec<Item>,
    pub log: Vec<Item>,
    cert: Vec<Item>,
    runtime: Vec<Item>,
    data: Vec<Item>,
}

fn add(items: &mut Vec<Item>, name: &str, path: impl AsRef<Path>) {
    let path = path.as_ref();
    if path.as_os_str().is_empty() || items.iter().any(|i| i.name == name && i.path == path) {
        return;
    }
    items.push(Item {
        name: name.into(),
        path: path.into(),
        exists: path.exists(),
    });
}

pub(super) fn service(registry: &ModuleRegistry, flag: &str, row: &Installation) -> Result<Groups> {
    let module = registry.get(flag)?;
    let mut groups = Groups::default();
    for (logs, items) in [(false, &mut groups.config), (true, &mut groups.log)] {
        for (name, path) in module.managed_files(Some(&row.version), Some(&row.bin), logs)? {
            add(items, &name, path);
        }
    }
    Ok(groups)
}

pub(super) fn php(out: &mut Value, row: &Installation) {
    for key in ["phpBin", "phpConfig"] {
        if let Some(path) = row.paths.get(key) {
            out[key] = json!(path)
        }
    }
}

impl Groups {
    pub fn first_config(&self) -> String {
        // Only accept a path selected by the module. Never use a tool-supplied
        // path, a symlink or a hardlink to source connection settings.
        self.config
            .iter()
            .find(|item| item.exists)
            .and_then(|item| {
                let dir = item.path.parent()?;
                let path = flyenv_core::files::checked_private_file(&item.path, dir).ok()?;
                flyenv_core::files::read_config(&path, dir)
                    .ok()
                    .map(|doc| doc.text)
            })
            .unwrap_or_default()
    }
    fn named_config(&self, name: &str) -> Option<&Path> {
        self.config
            .iter()
            .map(|item| item.path.as_path())
            .find(|path| path.file_name().is_some_and(|file| file == name))
    }

    pub fn runtime(
        &mut self,
        root: &Path,
        flag: &str,
        row: &Installation,
        settings: &database::Settings,
    ) {
        add(&mut self.runtime, "bin", &row.bin);
        add(&mut self.runtime, "path", &row.install_dir);
        if let Some(php) = row.paths.get("phpBin") {
            add(&mut self.runtime, "php-bin", php)
        }
        if let Some(path) = row.paths.get("phpConfig") {
            add(&mut self.runtime, "php-config", path)
        }
        // Mirror the private file layouts in the managed document providers.
        // PostgreSQL profiles can be moved, so use the selected config's parent.
        let dir = root.join(flag);
        let series = row.version.split('.').take(2).collect::<Vec<_>>().join(".");
        let mut pid = row.paths.get("pid").cloned();
        let mut data = row.paths.get("dataDir").cloned();
        match flag {
            "mysql" | "mariadb" | "mongodb" => {
                let default = dir.join(format!("data-{series}"));
                if flag == "mongodb" {
                    pid = Some(dir.join("mongodb.pid"))
                } else {
                    pid = Some(default.join(".flyenv-server.pid"))
                }
                data = Some(default);
            }
            "postgresql" => {
                if let Some(parent) = self.named_config("postgresql.conf").and_then(Path::parent) {
                    data = Some(parent.to_owned());
                    pid = Some(parent.join("postmaster.pid"));
                }
            }
            "redis" => {
                data = Some(dir.join(format!(
                    "db-{}",
                    row.version.split('.').next().unwrap_or_default()
                )));
                pid = Some(dir.join("redis.pid"));
            }
            "nginx" => {
                pid = row
                    .paths
                    .get("errorLog")
                    .map(|path| path.with_file_name("nginx.pid"))
                    .or_else(|| Some(dir.join("common/logs/nginx.pid")));
            }
            "php" => {
                pid = self
                    .log
                    .iter()
                    .find(|item| item.name == "php-fpm.error.log")
                    .and_then(|item| item.path.parent()?.parent())
                    .map(|var| var.join("run/php-fpm.pid"))
            }
            _ => (),
        }
        if let Some(path) = pid {
            add(&mut self.runtime, "pid", path)
        }
        if let Some(path) = settings.socket(flag) {
            add(&mut self.runtime, "socket", path)
        }
        if !settings.data.is_empty() {
            data = Some(settings.data.clone().into())
        }
        if let Some(path) = data {
            add(&mut self.data, "data-dir", path)
        }
    }

    pub fn site(root: &Path, site: &Value, tomcat: Option<&Path>) -> Self {
        let mut files = Self::default();
        let id = site["id"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| site["id"].to_string());
        let env = site["envFile"].as_str().unwrap_or_default();
        add(&mut files.env, ".env", env);
        // Nginx renders all managed sites into one include. The other web
        // engines materialise transient configs from the registered sites.
        let server = flyenv_platform::paths::ServerPaths::for_profile(root)
            .ok()
            .flatten()
            .map_or(root, |paths| paths.server.as_path());
        let include = server.join("nginx/common/conf/flyenv-sites.conf");
        add(&mut files.config, "nginx-vhost", &include);
        if let Ok(source) = flyenv_hosts::registry_path(root) {
            for name in ["apache-vhost", "caddy-vhost", "frankenphp-vhost"] {
                add(&mut files.config, name, &source);
            }
        }
        add(&mut files.config, "nginx-rewrite", &include);
        if let Some(path) = tomcat {
            add(&mut files.config, "tomcat-server.xml", path)
        }
        for kind in ["access", "error"] {
            add(
                &mut files.log,
                &format!("nginx-{kind}"),
                server.join(format!("nginx/common/logs/{kind}.log")),
            );
        }
        for kind in ["access", "error"] {
            add(
                &mut files.log,
                &format!("apache-{kind}"),
                root.join(format!("apache/common/logs/{id}-{kind}_log")),
            );
        }
        for flag in ["caddy", "frankenphp"] {
            add(
                &mut files.log,
                flag,
                root.join(format!("{flag}/logs/{id}.log")),
            );
        }
        for key in ["cert", "key"] {
            if let Some(path) = site["ssl"][key].as_str() {
                add(&mut files.cert, &format!("ssl-{key}"), path)
            }
        }
        if let Some(path) = site["root"].as_str() {
            add(&mut files.runtime, "root", path)
        }
        if let Some(parent) = Path::new(env).parent() {
            add(&mut files.runtime, "project-root", parent)
        }
        files
    }
    pub fn site_subset(&self) -> Value {
        json!({"env":self.env,"config":self.config,"log":self.log,"cert":self.cert})
    }
    pub fn tomcat(&self) -> Option<&Path> {
        self.named_config("server.xml")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_existing_and_unique_managed_paths() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let mut groups = Groups::default();
        add(&mut groups.config, "absent", root.join("missing"));
        let path = root.join("my.cnf");
        std::fs::write(&path, "[mysqld]\nport=3307")?;
        add(&mut groups.config, "main", &path);
        add(&mut groups.config, "main", &path);
        add(&mut groups.config, "alternate", &path);
        assert_eq!(groups.config.len(), 3);
        assert_eq!(groups.first_config(), "[mysqld]\nport=3307");
        Ok(())
    }
}
