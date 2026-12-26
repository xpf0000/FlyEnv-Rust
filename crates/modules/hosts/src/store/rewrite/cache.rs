//! One bounded preview per Sites instance. No background readers, file handles
//! or file contents survive a poll. A hit can only omit unchanged data. Every
//! open, changed body and template selection rechecks its real path/owner.
use super::*;

#[derive(Default)]
pub(in crate::store) struct Cache {
    #[cfg(test)]
    pub(super) preview_reads: usize,
    #[cfg(test)]
    pub(super) scans: usize,
    pub(super) catalog: Option<Catalog>,
    pub(super) preview: Option<Preview>,
}

pub(super) struct Preview {
    pub(super) registration: Registration,
    pub(super) registry: String,
    pub(super) paths: Vec<PathBuf>,
    pub(super) stamp: String,
}

impl Preview {
    pub(super) fn unchanged(
        &self,
        site: &Registration,
        registry: &str,
        known: Option<&str>,
    ) -> bool {
        if &self.registration != site || registry != self.registry || known != Some(&self.stamp) {
            return false;
        }
        // Earlier candidates take precedence if they appear between polls.
        for path in &self.paths {
            match path.symlink_metadata() {
                Ok(info) => {
                    return info.is_file() && info.nlink() == 1 && stamp(&info) == self.stamp;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return false,
            }
        }
        self.stamp.is_empty()
    }
}

pub(super) struct Catalog {
    directories: Vec<(PathBuf, String)>,
    items: Vec<Template>,
    version: String,
    cursor: usize,
}

impl Catalog {
    fn scan(root: &Path) -> Result<Self> {
        let mut items = Vec::new();
        let mut directories = Vec::new();
        let mut dirs = vec![root.to_owned()];
        while let Some(dir) = dirs.pop() {
            let meta = dir.symlink_metadata()?;
            if !meta.is_dir() || dir.canonicalize()? != dir {
                return Err(Error::new(
                    "ownership",
                    "Rewrite template directory changed",
                ));
            }
            directories.push((dir.clone(), stamp(&meta)));
            for item in fs::read_dir(&dir)? {
                let item = item?;
                let kind = item.file_type()?;
                let path = item.path();
                if kind.is_dir() {
                    dirs.push(path);
                } else if kind.is_file()
                    && let Ok(name) = path.strip_prefix(root)
                    && let Some(name) = name.to_str()
                    && let Ok(metadata) = path.symlink_metadata()
                    && metadata.is_file()
                    && metadata.nlink() == 1
                {
                    items.push(Template {
                        path: name.to_owned(),
                        stamp: stamp(&metadata),
                    });
                }
            }
        }
        items.sort_by(|a, b| a.path.encode_utf16().cmp(b.path.encode_utf16()));
        let version = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&items).map_err(|e| Error::new("rewrite", e))?)
        );
        Ok(Self {
            directories,
            items,
            version,
            cursor: 0,
        })
    }

    fn unchanged(&mut self, root: &Path) -> bool {
        // Directory metadata catches creates, removes and atomic replacements.
        // Rotate a bounded sample for in-place edits. Selecting a file always
        // reads its current contents even if it has not yet been revisited.
        if !self.directories.iter().all(|(dir, known)| {
            dir.symlink_metadata()
                .is_ok_and(|meta| meta.is_dir() && stamp(&meta) == *known)
        }) {
            return false;
        }
        for _ in 0..self.items.len().min(128) {
            let item = &self.items[self.cursor];
            self.cursor = (self.cursor + 1) % self.items.len();
            if !root
                .join(&item.path)
                .symlink_metadata()
                .is_ok_and(|meta| meta.is_file() && meta.nlink() == 1 && stamp(&meta) == item.stamp)
            {
                return false;
            }
        }
        true
    }
}

impl Cache {
    pub(super) fn templates(
        &mut self,
        root: &Path,
        known: Option<&str>,
    ) -> Result<(String, Option<Vec<Template>>)> {
        if !self
            .catalog
            .as_mut()
            .is_some_and(|cache| cache.unchanged(root))
        {
            #[cfg(test)]
            {
                self.scans += 1;
            }
            self.catalog = Some(Catalog::scan(root)?);
        }
        let catalog = self.catalog.as_ref().expect("catalog initialized");
        let items = (known != Some(&catalog.version)).then(|| catalog.items.clone());
        Ok((catalog.version.clone(), items))
    }
}
