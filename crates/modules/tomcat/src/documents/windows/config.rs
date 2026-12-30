use super::*;

impl TomcatModule {
    pub(super) fn xml_target(&self, kind: Option<&str>, role: FileRole) -> Result<Target> {
        let doc = self.selected_documents()?;
        let (key, mut path) = Self::document_path(&doc, kind)?;
        if role == FileRole::Default {
            path.set_extension("xml.default");
        }
        Ok(Target {
            path,
            kind: key.to_owned(),
            role,
            root: doc.directory,
        })
    }

    pub(super) fn reveal_xml(&self, kind: &str) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let target = self.xml_target(Some(kind), FileRole::Xml)?;
        let path = files::checked_private_file(&target.path, &target.root)?;
        managed::selected_id(&path)?;
        Ok(path)
    }

    fn opened(&self, edits: &mut Edits, target: &Target, file: Readback) -> Result<ConfigFile> {
        let text = files::config_text(&file.bytes)?;
        let observed = Revision::from_read(&file)?;
        let revision = observed.revision(&target.kind);
        edits.insert(target.kind.clone(), observed);
        Ok(ConfigFile {
            path: target.path.clone(),
            text,
            revision,
        })
    }

    pub(super) fn read_xml(&self, kind: Option<&str>) -> Result<ConfigFile> {
        let mut edits = lock(&self.files)?;
        let target = self.xml_target(kind, FileRole::Xml)?;
        match self.ordinary(&target, || managed::read(&target.path, &target.root)) {
            Ok(file) => self.opened(&mut edits, &target, file),
            Err(e) => self.after_denial(&mut edits, &target, e, None, Self::opened),
        }
    }

    pub(super) fn read_default_xml(&self, kind: &str) -> Result<Option<String>> {
        let mut edits = lock(&self.files)?;
        let target = self.xml_target(Some(kind), FileRole::Default)?;
        let decode = |_: &Self, _: &mut Edits, _: &Target, file: Readback| {
            if file.bytes.len() as u64 > MAX_FILE {
                return Err(Error::new(
                    "size",
                    "Tomcat's configuration must be at most one MiB",
                ));
            }
            files::config_text(&file.bytes).map(Some)
        };
        match self.ordinary(&target, || managed::read(&target.path, &target.root)) {
            Ok(file) => decode(self, &mut edits, &target, file),
            Err(e) if e.code == "missing" => Ok(None),
            Err(e) => self.after_denial(&mut edits, &target, e, None, decode),
        }
    }

    pub(super) fn save_xml(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let mut edits = lock(&self.files)?;
        let (kind, _) = revision.split_once('|').ok_or_else(conflict)?;
        let target = self.xml_target(Some(kind), FileRole::Xml)?;
        if kind.ends_with(":server.xml") {
            server_xml::listeners(text)?;
        } else {
            server_xml::validate_web_xml(text)?;
        }
        if !edits.contains_key(kind) {
            // Recover encoding only after checking the original document revision.
            match self.ordinary(&target, || managed::read(&target.path, &target.root)) {
                Ok(file) => {
                    let observed = Revision::from_read(&file)?;
                    if observed.revision(kind) != revision {
                        return Err(conflict());
                    }
                    edits.insert(kind.to_owned(), observed);
                }
                Err(denial) => {
                    let revision = revision.to_owned();
                    let text = text.to_owned();
                    return self.after_denial(
                        &mut edits,
                        &target,
                        denial,
                        None,
                        move |module, edits, target, file| {
                            let snapshot = Revision::from_read(&file)?;
                            if snapshot.revision(&target.kind) != revision {
                                return Err(conflict());
                            }
                            edits.insert(target.kind.clone(), snapshot);
                            module.update_xml(edits, target, &text, &revision)
                        },
                    );
                }
            }
        }
        self.update_xml(&mut edits, &target, text, revision)
    }

    fn update_xml(
        &self,
        edits: &mut Edits,
        target: &Target,
        text: &str,
        revision: &str,
    ) -> Result<ConfigFile> {
        let before = edits.get(&target.kind).ok_or_else(conflict)?;
        if before.revision(&target.kind) != revision {
            return Err(conflict());
        }
        let bytes = files::config_bytes(&before.newline, text)?;
        match self.ordinary(target, || {
            managed::save(&target.path, &target.root, text, before, &bytes)
        }) {
            Ok(next) => self.opened(edits, target, next),
            Err(e) => {
                let (id, digest) = (before.id.clone(), before.digest.clone());
                let write = Write {
                    id: &id,
                    digest: &digest,
                    bytes: &bytes,
                };
                self.after_denial(edits, target, e, Some(write), Self::opened)
            }
        }
    }
}

#[cfg(windows)]
impl ConfigProvider for TomcatModule {
    fn config_path_for_reveal(&self, kind: &str) -> Result<PathBuf> {
        self.reveal_xml(kind)
    }
    fn read(&self) -> Result<ConfigFile> {
        self.read_xml(None)
    }
    fn read_target(&self, kind: &str) -> Result<ConfigFile> {
        self.read_xml(Some(kind))
    }
    fn default_for_target(&self, kind: &str) -> Result<Option<String>> {
        self.read_default_xml(kind)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        self.save_xml(text, revision)
    }
}
