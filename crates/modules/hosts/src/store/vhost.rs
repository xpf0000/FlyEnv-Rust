//! ID-bound single-site documents. The same file is edited, revealed and
//! supplied to the selected Web server. External wildcard imports stay separate.
use super::*;
use flyenv_module_api::files::ConfigFile;
use std::collections::BTreeMap;
mod batch;
#[cfg(target_os = "macos")]
pub(in crate::store) mod desktop;
mod edit;
mod proxy;
mod render;
mod rules;
mod templates;
pub(super) use batch::Batch;
pub(crate) use render::path_value;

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
    #[cfg(any(target_os = "macos", windows))]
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
        Ok(Path::new("vhost")
            .join(self.name())
            .join(format!("{key}.conf")))
    }

    fn fragment(self, key: &str) -> Result<PathBuf> {
        self.relative(key)?;
        Ok(Path::new("vhost/managed")
            .join(self.name())
            .join(format!("{key}.conf")))
    }
}

impl Document {
    // On the default macOS volume, case variants address the same vhost,
    // even though the JSON identifiers are distinct.
    pub(super) fn ambiguous_vhost_ids(&self) -> BTreeSet<String> {
        let mut ambiguous = BTreeSet::new();
        if cfg!(any(target_os = "macos", windows)) {
            let mut seen = BTreeSet::new();
            for id in self.rows.iter().filter_map(id) {
                let key = id.to_ascii_lowercase();
                if !seen.insert(key.clone()) {
                    ambiguous.insert(key);
                }
            }
        }
        ambiguous
    }
}

enum Generation {
    Register,
    Rebuild,
    Existing,
    Ambiguous,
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
    #[cfg(any(target_os = "macos", windows))]
    pub(super) fn vhost_id_occupied(&self, site: &Site) -> bool {
        let key = &site.id;
        #[cfg(target_os = "macos")]
        if desktop::Index::read(self)
            .and_then(|index| {
                if let Some(index) = index {
                    index.check_new(site, None)?;
                }
                Ok(())
            })
            .is_err()
        {
            return true;
        }
        let occupied = |name: PathBuf| {
            let path = self.directory.path.join(name);
            path.is_symlink() || path.try_exists().unwrap_or(true)
        };
        occupied(batch::rewrite_name(key))
            || ENGINES.into_iter().any(|engine| {
                [engine.relative(key), engine.fragment(key)]
                    .into_iter()
                    .any(|path| match path {
                        Ok(path) => occupied(path),
                        Err(_) => true,
                    })
            })
    }

    fn optional_vhost(&self, name: &Path) -> Result<Option<ConfigFile>> {
        let root = &self.directory.path;
        let path = root.join(name);
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(None);
        }
        let path = files::checked_private_file(&path, root)?;
        Ok(Some(files::read_config(&path, root)?))
    }

    fn generate_vhost(
        &self,
        engine: Engine,
        site: &Site,
        row: &Value,
        mode: Generation,
    ) -> Result<String> {
        site.draft.check_registration()?;
        let text = engine.generate(site, &self.directory.path, |ssl| {
            // A pre-existing row without snapshots (including imported data)
            // must not acquire later template changes or new .htaccess powers
            // simply by starting a service or opening the editor.
            if matches!(mode, Generation::Existing | Generation::Ambiguous) {
                let original = engine.default_template(ssl);
                return Ok(if engine == Engine::Apache {
                    original
                        .replace("Options FollowSymLinks", "Options None")
                        .replace("AllowOverride All", "AllowOverride None")
                } else {
                    original.to_owned()
                });
            }
            Ok(match self.optional_vhost(&engine.template(ssl))? {
                Some(file) => engine.expanded_template(ssl, file.text),
                None => engine.default_template(ssl).to_owned(),
            })
        })?;
        if !matches!(mode, Generation::Rebuild) {
            if !matches!(mode, Generation::Ambiguous)
                && let Some(file) = self.optional_vhost(&engine.fragment(&site.id)?)?
            {
                return engine.with_fragment(&text, &file.text);
            }
            if let Some(legacy) = row["flyenvVhost"][engine.name()].as_str() {
                return engine.with_fragment(&text, legacy);
            }
        }
        Ok(text)
    }

    fn open_vhost(&self, target: &Target, mode: OpenMode) -> Result<ConfigFile> {
        let engine = target.engine;
        let initialize = matches!(mode, OpenMode::Initialize);
        match (&target.site, target.ssl) {
            (Some(reg), None) => {
                let doc = self.read_for_preview()?;
                if doc.revision != reg.revision {
                    return Err(Error::new(
                        "conflict",
                        "Site changed. Reopen its configuration.",
                    ));
                }
                let row = &doc.rows[doc.position(&reg.id)?];
                if doc
                    .ambiguous_vhost_ids()
                    .contains(&reg.id.to_ascii_lowercase())
                {
                    return Err(Error::new(
                        "conflict",
                        "Multiple site IDs refer to the same virtual host file",
                    ));
                }
                if row["legacyReview"] == true {
                    return Err(Error::new(
                        "missing",
                        "Review this site before configuring it",
                    ));
                }
                let name = engine.relative(&reg.id)?;
                if engine != Engine::Nginx
                    && let Some(file) = self.optional_vhost(&name)?
                {
                    return Ok(file);
                }
                #[cfg(target_os = "macos")]
                let skip = match desktop::active(self, &doc, row) {
                    Ok(Some(file)) if engine == Engine::Nginx => return Ok(file),
                    Err(error) if engine == Engine::Nginx => return Err(error),
                    // Do not create a potentially conflicting Nginx sibling
                    // when the user opens a different server's document.
                    Ok(Some(_)) | Err(_) => Some(Engine::Nginx),
                    Ok(None) => None,
                };
                #[cfg(not(target_os = "macos"))]
                let skip = None;
                if engine == Engine::Nginx
                    && let Some(file) = self.optional_vhost(&name)?
                {
                    return Ok(file);
                }
                if initialize {
                    let mut batch = Batch::new(self);
                    batch.initialize(row, skip)?;
                    let file = self
                        .optional_vhost(&name)?
                        .ok_or_else(|| Error::new("conflict", "Virtual host file was removed"))?;
                    batch.commit()?;
                    return Ok(file);
                }
            }
            (None, Some(ssl)) if engine != Engine::Frankenphp => {
                let name = engine.template(ssl);
                if let Some(file) = self.optional_vhost(&name)? {
                    return Ok(file);
                }
                if initialize {
                    return self.create_vhost(&name, engine.default_template(ssl));
                }
            }
            _ => return Err(Error::new("config", "Invalid site configuration target")),
        }
        Err(Error::new("conflict", "Virtual host file was removed"))
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn reveal_vhost(&self, target: Target) -> Result<PathBuf> {
        let _guard = lock(&self.edit)?;
        Ok(self.open_vhost(&target, OpenMode::Reopen)?.path)
    }

    pub(crate) fn read_vhost(&self, target: Target) -> Result<Reply> {
        let _guard = lock(&self.edit)?;
        // The editor always displays the exact saved bytes, even for a
        // one-line legacy template. Only generation expands old fragments.
        let file = self.open_vhost(&target, OpenMode::Initialize)?;
        Reply::new(file, &target)
    }

    pub(crate) fn save_vhost(&self, args: Save) -> Result<Reply> {
        let _guard = lock(&self.edit)?;
        let previous = self.open_vhost(&args.target, OpenMode::Reopen)?;
        let identity = files::file_id(&previous.path.metadata()?)?;
        if edit_revision(&previous, &identity) != args.revision {
            return Err(Error::new(
                "conflict",
                "Configuration changed on disk. Reopen it before saving.",
            ));
        }
        let native = previous.path.starts_with(&self.directory.path);
        let save = if native {
            files::save_private_config_bound
        } else {
            files::save_exact_private_config_bound
        };
        // open_vhost has already resolved a unique active desktop entry.
        let root = if native {
            &self.directory.path
        } else {
            folder(&previous.path)?
        };
        let file = save(
            &previous.path,
            root,
            &args.text,
            &previous.revision,
            &identity,
        )?;
        Reply::new(file, &args.target)
    }

    /// An exported full document is an archive, never a newly trusted directive
    /// on the receiving machine. Keep the original three companion file types.
    pub(super) fn snapshot_overrides(
        &self,
        row: &mut Value,
        mut active: Option<ConfigFile>,
    ) -> Result<()> {
        let Some(key) = id(row).filter(|_| is_web_site(row)) else {
            return Ok(());
        };
        for field in ["flyenvVhost", "flyenvArchivedVhost", "flyenvSavedVhost"] {
            if !row[field].is_null() && !row[field].is_object() {
                return Err(Error::new("config", "Invalid site configuration snapshot"));
            }
        }
        for engine in ENGINES {
            if let Some(file) = self.optional_vhost(&engine.fragment(&key)?)? {
                engine.parse(&file.text)?;
                row["flyenvVhost"][engine.name()] = Value::String(file.text);
            }
            if matches!(engine, Engine::Nginx | Engine::Apache)
                && let Some(file) = if engine == Engine::Nginx && active.is_some() {
                    active.take()
                } else {
                    self.optional_vhost(&engine.relative(&key)?)?
                }
            {
                // Keep any older imported archive. The companion always
                // represents the latest file, bound to this ID in the JSON.
                let field = if row["flyenvArchivedVhost"][engine.name()].is_null()
                    && row["flyenvSavedVhost"][engine.name()].is_null()
                {
                    "flyenvArchivedVhost"
                } else {
                    "flyenvSavedVhost"
                };
                row[field][engine.name()] = Value::String(file.text);
            }
        }
        Ok(())
    }

    pub fn for_web_server(&self, engine: Engine, skip: impl Fn(&str) -> bool) -> Result<SiteList> {
        self.resolved_sites(engine, |_, site| Ok(skip(&site.id)))
    }

    /// Host/index.ts used the site name before #700 and the stable ID after
    /// it. Leave both forms of the original wildcard include in place.
    pub fn for_nginx(&self, imported: &BTreeSet<String>) -> Result<SiteList> {
        #[cfg(target_os = "macos")]
        if !imported.is_empty()
            && let Some(index) = desktop::Index::for_render(self, imported)?
        {
            return self.resolved_sites(Engine::Nginx, |doc, site| {
                Ok(index.active_path(self, doc, site)?.is_some())
            });
        }
        self.for_web_server(Engine::Nginx, |key| imported.contains(key))
    }

    fn resolved_sites(
        &self,
        engine: Engine,
        skip: impl Fn(&Document, &Site) -> Result<bool>,
    ) -> Result<SiteList> {
        let _guard = lock(&self.edit)?;
        let doc = self.read()?;
        let ambiguous = doc.ambiguous_vhost_ids();
        let mut list = doc.list();
        let mut retained = Vec::with_capacity(list.items.len());
        for item in list.items {
            if !skip(&doc, &item)? {
                retained.push(item);
            }
        }
        list.items = retained;
        let rows = doc
            .rows
            .iter()
            .filter_map(|row| Some((id(row)?, row)))
            .collect::<BTreeMap<_, _>>();
        let mut files = BTreeMap::new();
        for site in list.items.iter().filter(|s| !s.legacy_review) {
            let text = if ambiguous.contains(&site.id.to_ascii_lowercase()) {
                self.generate_vhost(engine, site, rows[&site.id], Generation::Ambiguous)?
            } else if let Some(file) = self.optional_vhost(&engine.relative(&site.id)?)? {
                file.text
            } else {
                self.generate_vhost(engine, site, rows[&site.id], Generation::Existing)?
            };
            files.insert(site.id.clone(), text);
        }
        list.vhosts = Some(Loaded {
            engine,
            base: self.directory.path.clone(),
            files,
        });
        Ok(list)
    }

    #[cfg(unix)]
    pub(super) fn remove_vhosts(&self, id: &str, _rewrite: Option<&str>) -> Result<()> {
        let _guard = lock(&self.edit)?;
        if self
            .read_for_preview()?
            .rows
            .iter()
            .filter_map(super::id)
            .any(|key| key == id || (cfg!(target_os = "macos") && key.eq_ignore_ascii_case(id)))
        {
            return Ok(());
        }
        let mut paths = vec![batch::rewrite_name(id)];
        for engine in ENGINES {
            paths.push(engine.relative(id)?);
            paths.push(engine.fragment(id)?);
        }
        for name in paths {
            if self.optional_vhost(&name)?.is_some() {
                self.unlink_vhost(&name)?;
            }
        }
        #[cfg(target_os = "macos")]
        if let Some(text) = _rewrite {
            self.remove_open_rewrite(id, text)?;
        }
        Ok(())
    }
}

fn site_from(row: &Value) -> Result<Site> {
    Site::from_row(row).ok_or_else(|| Error::new("missing", "Unknown site"))
}

fn edit_revision(file: &ConfigFile, identity: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(file.path.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(identity);
    hash.update(file.revision.as_bytes());
    format!("{:x}", hash.finalize())
}

impl Reply {
    fn new(mut file: ConfigFile, target: &Target) -> Result<Self> {
        file.revision = edit_revision(&file, &files::file_id(&file.path.metadata()?)?);
        Ok(Self {
            file,
            default_text: target
                .ssl
                .map_or("", |ssl| target.engine.default_template(ssl)),
            apply_error: None,
            staged: false,
        })
    }
}

pub(super) struct Loaded {
    engine: Engine,
    base: PathBuf,
    files: BTreeMap<String, String>,
}

impl SiteList {
    pub(crate) fn vhost_base(&self) -> &Path {
        self.vhosts.as_ref().map_or(Path::new(""), |v| &v.base)
    }

    pub(crate) fn document(&self, site: &Site, engine: Engine) -> Result<String> {
        if let Some(loaded) = &self.vhosts
            && loaded.engine == engine
            && let Some(text) = loaded.files.get(&site.id)
        {
            return Ok(text.clone());
        }
        engine.generate(site, self.vhost_base(), |ssl| {
            Ok(engine.default_template(ssl).to_owned())
        })
    }
}

#[cfg(test)]
mod tests;
