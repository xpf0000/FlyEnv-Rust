//! The original HTTP include belongs to Nginx. An exact, unique registration
//! under that include may be edited in place. Never infer ownership of the
//! other wildcard entries, or materialize a second configuration for the site.
mod owner;
use super::*;
use crate::store::rewrite::ambiguous;

fn conflict() -> Error {
    Error::new(
        "conflict",
        "The active Nginx virtual host is ambiguous or has changed",
    )
}

pub(in crate::store) struct Index {
    server: &'static Path,
    revision: String,
    files: BTreeSet<String>,
}

impl Index {
    pub(in crate::store) fn read(sites: &Sites) -> Result<Option<Self>> {
        let Some((server, read)) = crate::registry::nginx_source(sites.application_root())? else {
            return Ok(None);
        };
        let (revision, files) = read(server)?;
        Ok(Some(Self {
            server,
            revision,
            files,
        }))
    }

    pub(super) fn for_render(sites: &Sites, imported: &BTreeSet<String>) -> Result<Option<Self>> {
        let Some((server, _)) = crate::registry::nginx_source(sites.application_root())? else {
            return Ok(None);
        };
        Ok(Some(Self {
            server,
            revision: String::new(),
            files: imported.clone(),
        }))
    }

    fn matches<'a>(&'a self, site: &Site) -> impl Iterator<Item = &'a str> + use<'a> {
        let names = [site.id.clone(), site.draft.name.clone()];
        self.files
            .iter()
            .filter(move |file| names.iter().any(|n| n.eq_ignore_ascii_case(file)))
            .map(String::as_str)
    }

    pub(super) fn check_new(&self, site: &Site, old: Option<&Site>) -> Result<()> {
        if self
            .matches(site)
            .any(|s| !old.is_some_and(|prev| s == prev.id || s == prev.draft.name))
        {
            return Err(conflict());
        }
        Ok(())
    }

    /// Nginx already includes this registration by name. Suppressing a
    /// duplicate server does not imply that its directives are safe to edit.
    pub(super) fn active_path(
        &self,
        sites: &Sites,
        doc: &Document,
        site: &Site,
    ) -> Result<Option<PathBuf>> {
        let mut candidates = self.matches(site);
        let Some(stem) = candidates.next() else {
            return Ok(None);
        };
        if candidates.next().is_some()
            || !(stem == site.id
                || stem == site.draft.name && valid_name(stem) && !stem.contains('*'))
            || site.legacy_review
            || !valid_id(&site.id)
            || ambiguous(doc, Some(&site.id), &site.id)
            || ambiguous(doc, Some(&site.id), stem)
            || sites
                .optional_vhost(&Engine::Nginx.relative(&site.id)?)?
                .is_some()
        {
            return Err(conflict());
        }
        let path = self.server.join("vhost/nginx").join(format!("{stem}.conf"));
        Ok(Some(files::checked_private_file(&path, self.server)?))
    }

    pub(in crate::store) fn active(
        &self,
        sites: &Sites,
        doc: &Document,
        site: &Site,
    ) -> Result<Option<ConfigFile>> {
        let Some(path) = self.active_path(sites, doc, site)? else {
            return Ok(None);
        };
        let file = files::read_config(&path, self.server)?;
        owner::verify(&file.text, &site.draft)?;
        Ok(Some(file))
    }
}

pub(in crate::store) fn active(
    sites: &Sites,
    doc: &Document,
    row: &Value,
) -> Result<Option<ConfigFile>> {
    if let Some(index) = Index::read(sites)? {
        index.active(sites, doc, &site_from(row)?)
    } else {
        Ok(None)
    }
}

struct Tracked {
    original: ConfigFile,
    path: PathBuf,
    revision: String,
    identity: String,
}

impl Tracked {
    fn new(file: ConfigFile) -> Result<Self> {
        let item = Self {
            path: file.path.clone(),
            revision: file.revision.clone(),
            identity: files::file_id(&file.path.symlink_metadata()?)?,
            original: file,
        };
        item.check()?;
        Ok(item)
    }

    fn check(&self) -> Result<()> {
        let root = folder(&self.path)?;
        files::checked_private_file(&self.path, root)?;
        if files::file_id(&self.path.symlink_metadata()?)? != self.identity
            || files::read_config(&self.path, root)?.revision != self.revision
        {
            return Err(conflict());
        }
        Ok(())
    }

    fn write(&mut self, text: &str) -> Result<()> {
        if files::config_revision(text.as_bytes()) != self.revision {
            let file = files::save_exact_private_config_bound(
                &self.path,
                folder(&self.path)?,
                text,
                &self.revision,
                &self.identity,
            )?;
            self.revision = file.revision;
            self.identity = files::file_id(&self.path.symlink_metadata()?)?;
        }
        Ok(())
    }

    fn rename(&mut self, name: &str) -> Result<()> {
        files::move_private_file(&self.path, name, &self.revision, &self.identity)?;
        self.path.set_file_name(name);
        Ok(())
    }

    fn retire(&mut self) -> Result<()> {
        let name = format!(".flyenv-remove-{}", self.identity);
        self.rename(&name)
    }

    fn undo(&mut self) -> Result<()> {
        if self.path != self.original.path {
            let previous = filename(&self.original.path)?.to_owned();
            self.rename(&previous)?;
        }
        if self.original.revision != self.revision {
            self.write(&self.original.text.clone())?;
        }
        Ok(())
    }

    fn cleanup(&self, server: &Path) -> Result<()> {
        self.check()?;
        let dir = folder(&self.path)?
            .strip_prefix(server)
            .map_err(|_| conflict())?;
        files::remove_private_files(server, dir, &[filename(&self.path)?.to_owned()])
    }
}

fn filename(path: &Path) -> Result<&str> {
    path.file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(conflict)
}

/// One registration edit per transaction. Children and unrelated wildcard
/// files are never adopted. Keep the original bytes until host.json commits.
pub(super) struct Edit {
    index: Index,
    conf: Tracked,
    rewrite: Option<Tracked>,
    removed: bool,
    committed: bool,
}

impl Edit {
    pub(super) fn select(
        sites: &Sites,
        doc: &Document,
        old: Option<&Site>,
        next: Option<&Site>,
    ) -> Result<Option<Self>> {
        let Some(index) = Index::read(sites)? else {
            return Ok(None);
        };
        if let Some(site) = next {
            index.check_new(site, old)?;
        }
        let Some(old) = old else { return Ok(None) };
        let Some(file) = index.active(sites, doc, old)? else {
            return Ok(None);
        };
        let rewrite = owner::rule(&index, &file, old)?;
        Ok(Some(Self {
            index,
            conf: Tracked::new(file)?,
            rewrite,
            removed: false,
            committed: false,
        }))
    }

    pub(super) fn update(&mut self, old: &Site, new: &Site) -> Result<()> {
        let mut updated = update(&self.conf.original.text, &old.draft, &new.draft)?;
        let old_rule = old
            .draft
            .nginx_rewrite
            .as_deref()
            .unwrap_or_default()
            .trim();
        let rule = new
            .draft
            .nginx_rewrite
            .as_deref()
            .unwrap_or_default()
            .trim();
        if old_rule != rule {
            let rewrite = self.rewrite.as_mut().ok_or_else(conflict)?;
            if rewrite.original.text.trim() != old_rule && rewrite.original.text.trim() != rule {
                return Err(conflict());
            }
            rewrite.write(rule)?;
        }
        if old.draft.name != new.draft.name
            && filename(&self.conf.path)? != format!("{}.conf", old.id)
        {
            let name = format!("{}.conf", old.id);
            if let Some(rewrite) = &mut self.rewrite {
                let previous = path_value(&rewrite.path);
                rewrite.rename(&name)?;
                updated = owner::relocate(&updated, &previous, &rewrite.path);
            }
            self.index.files.remove(
                self.conf
                    .path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(conflict)?,
            );
            self.conf.rename(&name)?;
            self.index.files.insert(old.id.clone());
        }
        self.conf.write(&updated)
    }

    pub(super) fn remove(&mut self) -> Result<()> {
        self.removed = true;
        self.index.files.remove(
            self.conf
                .path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(conflict)?,
        );
        self.conf.retire()?;
        if let Some(rewrite) = &mut self.rewrite {
            rewrite.retire()?;
        }
        Ok(())
    }

    pub(super) fn check(&self, sites: &Sites) -> Result<()> {
        let now = Index::read(sites)?.ok_or_else(conflict)?;
        if self.index.server != now.server
            || self.index.revision != now.revision
            || self.index.files != now.files
        {
            return Err(conflict());
        }
        self.conf.check()?;
        if let Some(rewrite) = &self.rewrite {
            rewrite.check()?;
        }
        Ok(())
    }

    pub(super) fn rollback(&mut self, error: &mut Error) {
        self.committed = true;
        for item in self.rewrite.iter_mut().chain([&mut self.conf]) {
            if let Err(failure) = item.undo() {
                error.message.push_str(&format!(
                    "\nCould not restore {} from {} ({})",
                    item.original.path.display(),
                    item.path.display(),
                    failure.message
                ));
            }
        }
    }

    pub(super) fn commit(&mut self) -> Result<()> {
        self.committed = true;
        if self.removed {
            self.conf.cleanup(self.index.server)?;
            if let Some(rewrite) = &self.rewrite {
                rewrite.cleanup(self.index.server)?;
            }
        }
        Ok(())
    }
}

impl Drop for Edit {
    fn drop(&mut self) {
        if !self.committed {
            for item in self.rewrite.iter_mut().chain([&mut self.conf]) {
                if let Err(error) = item.undo() {
                    eprintln!(
                        "Could not restore active Nginx configuration ({})",
                        error.code
                    );
                }
            }
        }
    }
}

fn update(text: &str, old: &SiteDraft, new: &SiteDraft) -> Result<String> {
    let engine = Engine::Nginx;
    let updated = engine.edit_fields(text.to_owned(), old, new, false);
    if old.reverse_proxy.as_deref().unwrap_or_default()
        != new.reverse_proxy.as_deref().unwrap_or_default()
    {
        let rules = new.reverse_proxy.as_deref().unwrap_or_default();
        if !rules.is_empty() && !updated.contains(&engine.proxy_block(rules)) {
            return Err(conflict());
        }
    }
    // A form edit must update the actual top-level directives. Do not
    // overwrite a custom configuration when its layout cannot be inferred.
    let has = |value: &str| updated.lines().any(|line| line.trim() == value);
    if old.use_ssl != new.use_ssl
        || render::names(old) != render::names(new)
            && !has(&format!("server_name {};", render::names(new).join(" ")))
        || old.http_port != new.http_port && !has(&format!("listen {};", new.http_port))
        || new.use_ssl
            && old.https_port != new.https_port
            && !has(&format!("listen {} ssl;", new.https_port))
            && !has(&format!("listen {} ssl http2;", new.https_port))
        || old.root != new.root && !has(&format!("root \"{}\";", path_value(&new.root)))
        || engine.php(old) != engine.php(new) && !has(&engine.php(new))
        || new.use_ssl
            && [
                (old.cert != new.cert, "ssl_certificate", &new.cert),
                (old.key != new.key, "ssl_certificate_key", &new.key),
            ]
            .iter()
            .any(|(changed, key, path)| {
                *changed
                    && ![" ", "    "]
                        .into_iter()
                        .any(|gap| has(&format!("{key}{gap}\"{}\";", path_value(path))))
            })
    {
        return Err(conflict());
    }
    owner::verify(&updated, new)?;
    Ok(updated)
}
