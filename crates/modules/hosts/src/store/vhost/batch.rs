//! The registration lock covers document generation and the registry commit.
//! Reverse only our own writes if a later sibling or host.json cannot be saved.
use super::*;

struct Written {
    name: PathBuf,
    previous: Option<ConfigFile>,
    revision: String,
}

pub(in crate::store) struct Batch<'a> {
    sites: &'a Sites,
    written: Vec<Written>,
    #[cfg(target_os = "macos")]
    active: Option<desktop::Edit>,
}

pub(super) fn rewrite_name(id: &str) -> PathBuf {
    Path::new("vhost/rewrite").join(format!("{id}.conf"))
}

impl Sites {
    pub(super) fn create_vhost(&self, name: &Path, text: &str) -> Result<ConfigFile> {
        if text.len() as u64 > files::MAX_CONFIG {
            return Err(Error::new("size", "Configuration exceeds 8 MiB"));
        }
        let dir = self.directory.create_subdirectory(folder(name)?)?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        if dir.canonicalize()? != dir {
            return Err(Error::new("ownership", "Virtual host directory changed"));
        }
        file.persist_noclobber(self.directory.path.join(name))
            .map_err(|e| Error::new("conflict", e.error))?;
        Ok(ConfigFile {
            path: self.directory.path.join(name),
            text: text.to_owned(),
            revision: files::config_revision(text.as_bytes()),
        })
    }

    pub(super) fn unlink_vhost(&self, name: &Path) -> Result<()> {
        #[cfg(unix)]
        {
            let filename = name
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| Error::new("path", "Invalid virtual host file"))?;
            files::remove_private_files(&self.directory.path, folder(name)?, &[filename.to_owned()])
        }
        #[cfg(not(unix))]
        {
            let root = &self.directory.path;
            std::fs::remove_file(files::checked_private_file(&root.join(name), root)?)?;
            Ok(())
        }
    }
}

impl<'a> Batch<'a> {
    pub(in crate::store) fn new(sites: &'a Sites) -> Self {
        Self {
            sites,
            written: Vec::new(),
            #[cfg(target_os = "macos")]
            active: None,
        }
    }

    fn write(&mut self, name: PathBuf, previous: Option<ConfigFile>, text: &str) -> Result<()> {
        let file = if let Some(file) = &previous {
            if file.text == text {
                return Ok(());
            }
            files::save_private_config(
                &file.path,
                &self.sites.directory.path,
                text,
                &file.revision,
            )?
        } else {
            self.sites.create_vhost(&name, text)?
        };
        self.written.push(Written {
            name,
            previous,
            revision: file.revision,
        });
        Ok(())
    }

    pub(super) fn initialize(&mut self, row: &Value, skip: Option<Engine>) -> Result<()> {
        let site = site_from(row)?;
        for engine in ENGINES {
            if skip == Some(engine) {
                continue;
            }
            let name = engine.relative(&site.id)?;
            if self.sites.optional_vhost(&name)?.is_some() {
                continue;
            }
            let text = self
                .sites
                .generate_vhost(engine, &site, row, Generation::Existing)?;
            self.write(name, None, &text)?;
            if engine == Engine::Nginx {
                self.rewrite(&site, false)?;
            }
        }
        Ok(())
    }

    fn rewrite(&mut self, site: &Site, changed: bool) -> Result<()> {
        let name = rewrite_name(&site.id);
        let previous = self.sites.optional_vhost(&name)?;
        if previous.is_none() || changed {
            let rule = site
                .draft
                .nginx_rewrite
                .as_deref()
                .unwrap_or_default()
                .trim();
            self.write(name, previous, rule)?;
        }
        Ok(())
    }

    pub(in crate::store) fn registration(
        &mut self,
        _doc: &Document,
        before: Option<&Value>,
        row: &Value,
    ) -> Result<()> {
        let site = site_from(row)?;
        let old = before.and_then(Site::from_row);
        #[cfg(target_os = "macos")]
        let included = if let Some(active) =
            desktop::Edit::select(self.sites, _doc, old.as_ref(), Some(&site))?
        {
            let original = old
                .as_ref()
                .ok_or_else(|| Error::new("conflict", "Site appeared during registration"))?;
            self.active.insert(active).update(original, &site)?;
            true
        } else {
            false
        };
        #[cfg(not(target_os = "macos"))]
        let included = false;
        let mut rebuild = old
            .as_ref()
            .is_none_or(|prev| prev.draft.use_ssl != site.draft.use_ssl || prev.legacy_review);
        let mut current = Vec::new();
        for engine in ENGINES {
            if included && engine == Engine::Nginx {
                continue;
            }
            let name = engine.relative(&site.id)?;
            let file = self.sites.optional_vhost(&name)?;
            if before.is_none() && file.is_some() {
                return Err(Error::new("conflict", "A file already owns this site ID"));
            }
            rebuild |= engine != Engine::Caddy && file.is_none();
            current.push((engine, name, file));
        }
        let rewrite_changed = old
            .as_ref()
            .is_some_and(|s| s.draft.nginx_rewrite != site.draft.nginx_rewrite);
        if !included {
            self.rewrite(&site, rewrite_changed)?;
        }
        // The original generates Caddy, FrankenPHP, Nginx, Apache in this
        // order, and uses Apache, Nginx, Caddy, FrankenPHP for regular edits.
        if rebuild {
            current.rotate_left(if included { 1 } else { 2 });
        } else if !included {
            current.swap(0, 1);
        }
        for (engine, name, file) in current {
            let text = match (&old, &file) {
                (Some(prev), Some(current)) if !rebuild => {
                    engine.update(current.text.clone(), &prev.draft, &site.draft)
                }
                _ => self.sites.generate_vhost(
                    engine,
                    &site,
                    row,
                    if file.is_none() {
                        Generation::Register
                    } else {
                        Generation::Rebuild
                    },
                )?,
            };
            self.write(name, file, &text)?;
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub(in crate::store) fn remove(&mut self, doc: &Document, row: &Value) -> Result<()> {
        if let Some(site) = Site::from_row(row)
            && let Some(active) = desktop::Edit::select(self.sites, doc, Some(&site), None)?
        {
            self.active.insert(active).remove()?;
        }
        Ok(())
    }

    pub(in crate::store) fn check(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        if let Some(active) = &self.active {
            active.check(self.sites)?;
        }
        Ok(())
    }

    pub(in crate::store) fn rollback(&mut self, _error: &mut Error) {
        #[cfg(target_os = "macos")]
        if let Some(active) = &mut self.active {
            active.rollback(_error);
        }
    }

    pub(in crate::store) fn commit(mut self) -> Result<()> {
        self.written.clear();
        #[cfg(target_os = "macos")]
        if let Some(active) = &mut self.active {
            active.commit()?;
        }
        Ok(())
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        for write in self.written.drain(..).rev() {
            let result = if let Some(old) = write.previous {
                files::save_private_config(
                    &old.path,
                    &self.sites.directory.path,
                    &old.text,
                    &write.revision,
                )
                .map(|_| ())
            } else if self
                .sites
                .optional_vhost(&write.name)
                .is_ok_and(|f| f.is_some_and(|f| f.revision == write.revision))
            {
                self.sites.unlink_vhost(&write.name)
            } else {
                continue;
            };
            if let Err(err) = result {
                eprintln!("Could not restore {} ({})", write.name.display(), err.code);
            }
        }
    }
}
