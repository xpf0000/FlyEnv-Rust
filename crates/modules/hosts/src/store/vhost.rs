//! Editable engine directives live outside the engines' wildcard directories.
//! Templates are captured once for a new registration. Changing a template
//! cannot retroactively change a running site or an existing site's overrides.
use super::*;
use flyenv_module_api::files::ConfigFile;
use std::collections::BTreeMap;
mod rules;

enum OpenMode {
    Initialize,
    Reopen,
}

fn folder(name: &Path) -> Result<&Path> {
    name.parent()
        .ok_or_else(|| Error::new("path", "Missing virtual host directory"))
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Nginx,
    Apache,
    Caddy,
    Frankenphp,
}

const ENGINES: [Engine; 4] = [
    Engine::Nginx,
    Engine::Apache,
    Engine::Caddy,
    Engine::Frankenphp,
];

impl Engine {
    #[cfg(target_os = "macos")]
    pub(super) fn accepts(kind: &str, text: &str) -> bool {
        ENGINES
            .iter()
            .any(|engine| engine.name() == kind && engine.parse(text).is_ok())
    }

    fn name(self) -> &'static str {
        match self {
            Self::Nginx => "nginx",
            Self::Apache => "apache",
            Self::Caddy => "caddy",
            Self::Frankenphp => "frankenphp",
        }
    }

    fn template(self, tls: bool) -> PathBuf {
        let ssl = if tls { "SSL" } else { "" };
        Path::new("VhostTemplate").join(format!("{}{ssl}.vhost", self.name()))
    }

    fn relative(self, key: &str) -> Result<PathBuf> {
        if !valid_id(key) {
            return Err(Error::new("missing", "Unknown site"));
        }
        Ok(Path::new("vhost/managed")
            .join(self.name())
            .join(format!("{key}.conf")))
    }

    pub(crate) fn default_text(self) -> &'static str {
        match self {
            Self::Nginx => "index index.php index.html index.htm default.html;\n",
            Self::Apache => {
                "DirectoryIndex index.php index.html index.htm default.php default.html default.htm\n"
            }
            Self::Caddy => "encode zstd gzip\n",
            Self::Frankenphp => "encode zstd br gzip\n",
        }
    }

    fn snapshot(self, row: &Value) -> &str {
        row["flyenvVhost"][self.name()]
            .as_str()
            .unwrap_or(self.default_text())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Target {
    pub(crate) engine: Engine,
    pub(crate) site: Option<Registration>,
    pub(crate) ssl: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Registration {
    id: String,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    pub(crate) target: Target,
    revision: String,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Reply {
    pub(crate) file: ConfigFile,
    default_text: &'static str,
    pub(crate) apply_error: Option<String>,
    pub(crate) staged: bool,
}

impl Sites {
    fn optional_vhost(&self, name: &Path) -> Result<Option<ConfigFile>> {
        let root = &self.directory.path;
        let path = root.join(name);
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(None);
        }
        let path = files::checked_private_file(&path, root)?;
        Ok(Some(files::read_config(&path, root)?))
    }

    fn open_vhost(&self, target: &Target, mode: OpenMode) -> Result<ConfigFile> {
        let engine = target.engine;
        let (name, initial) = match (&target.site, target.ssl) {
            (Some(reg), None) => {
                let doc = self.read_for_preview()?;
                if doc.revision != reg.revision {
                    return Err(Error::new(
                        "conflict",
                        "Site changed. Reopen its configuration.",
                    ));
                }
                let row = &doc.rows[doc.position(&reg.id)?];
                if row["legacyReview"] == true {
                    return Err(Error::new(
                        "missing",
                        "Review this site before configuring it",
                    ));
                }
                (engine.relative(&reg.id)?, engine.snapshot(row).to_owned())
            }
            (None, Some(tls)) if engine != Engine::Frankenphp => {
                (engine.template(tls), engine.default_text().to_owned())
            }
            _ => return Err(Error::new("config", "Invalid site configuration target")),
        };
        if let Some(file) = self.optional_vhost(&name)? {
            return Ok(file);
        }
        if matches!(mode, OpenMode::Reopen) {
            return Err(Error::new("conflict", "Virtual host file was removed"));
        }
        engine.parse(&initial)?;
        let dir = self.directory.create_subdirectory(folder(&name)?)?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(initial.as_bytes())?;
        file.as_file().sync_all()?;
        if dir.canonicalize()? != dir {
            return Err(Error::new("ownership", "Virtual host directory changed"));
        }
        file.persist_noclobber(self.directory.path.join(&name))
            .map_err(|e| Error::new("conflict", e.error))?;
        self.optional_vhost(&name)?
            .ok_or_else(|| Error::new("conflict", "Virtual host file was removed"))
    }

    pub(crate) fn read_vhost(&self, target: Target) -> Result<Reply> {
        let _guard = lock(&self.edit)?;
        let file = self.open_vhost(&target, OpenMode::Initialize)?;
        Ok(Reply {
            file,
            default_text: target.engine.default_text(),
            apply_error: None,
            staged: false,
        })
    }

    pub(crate) fn save_vhost(&self, args: Save) -> Result<Reply> {
        let _guard = lock(&self.edit)?;
        let engine = args.target.engine;
        let previous = self.open_vhost(&args.target, OpenMode::Reopen)?;
        engine.parse(&args.text)?;
        let file = files::save_private_config(
            &previous.path,
            &self.directory.path,
            &args.text,
            &args.revision,
        )?;
        Ok(Reply {
            file,
            default_text: engine.default_text(),
            apply_error: None,
            staged: false,
        })
    }

    /// Freeze edited fragments by ID. Templates affect newly created sites only.
    pub(super) fn snapshot_overrides(&self, row: &mut Value) -> Result<()> {
        let Some(key) = id(row).filter(|_| is_web_site(row)) else {
            return Ok(());
        };
        if !row["flyenvVhost"].is_null() && !row["flyenvVhost"].is_object() {
            return Err(Error::new("config", "Invalid site configuration snapshot"));
        }
        for engine in ENGINES {
            if let Some(file) = self.optional_vhost(&engine.relative(&key)?)? {
                engine.parse(&file.text)?;
                row["flyenvVhost"][engine.name()] = Value::String(file.text);
            }
        }
        Ok(())
    }

    pub(super) fn template_snapshot(&self, row: &mut Value) -> Result<()> {
        for engine in [Engine::Nginx, Engine::Apache, Engine::Caddy] {
            if let Some(file) = self.optional_vhost(&engine.template(row["useSSL"] == true))? {
                engine.parse(&file.text)?;
                if file.text != engine.default_text() {
                    row["flyenvVhost"][engine.name()] = Value::String(file.text);
                }
            }
        }
        Ok(())
    }

    pub fn for_web_server(&self, engine: Engine, skip: impl Fn(&str) -> bool) -> Result<SiteList> {
        let _guard = lock(&self.edit)?;
        let doc = self.read()?;
        let mut list = doc.list();
        list.items.retain(|item| !skip(&item.id));
        let snapshots = doc
            .rows
            .iter()
            .filter_map(|row| Some((id(row)?, row)))
            .collect::<BTreeMap<_, _>>();
        for site in list.items.iter().filter(|s| !s.legacy_review) {
            let path = engine.relative(&site.id)?;
            let file = self.optional_vhost(&path)?;
            let text = file.as_ref().map_or_else(
                || engine.snapshot(snapshots[&site.id]),
                |file| file.text.as_str(),
            );
            if text != engine.default_text() {
                list.directives
                    .insert(site.id.clone(), (engine, engine.parse(text)?));
            }
        }
        Ok(list)
    }

    #[cfg(unix)]
    pub(super) fn remove_vhosts(&self, id: &str, _rewrite: Option<&str>) -> Result<()> {
        let _guard = lock(&self.edit)?;
        if self
            .read_for_preview()?
            .rows
            .iter()
            // On a case-insensitive volume a remaining registration can
            // still own this exact managed pathname.
            .filter_map(super::id)
            .any(|key| key == id || (cfg!(target_os = "macos") && key.eq_ignore_ascii_case(id)))
        {
            return Ok(());
        }
        for engine in ENGINES {
            let path = engine.relative(id)?;
            if self.optional_vhost(&path)?.is_some() {
                files::remove_private_files(
                    &self.directory.path,
                    folder(&path)?,
                    &[format!("{id}.conf")],
                )?;
            }
        }
        #[cfg(target_os = "macos")]
        if let Some(text) = _rewrite {
            self.remove_open_rewrite(id, text)?;
        }
        Ok(())
    }
}

impl SiteList {
    pub(crate) fn directives(&self, id: &str, engine: Engine) -> &str {
        self.directives
            .get(id)
            .filter(|(owner, _)| *owner == engine)
            .map_or_else(|| engine.default_text(), |(_, text)| text.as_str())
    }
}

#[cfg(test)]
mod tests;
