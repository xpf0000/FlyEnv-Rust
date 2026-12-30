//! Only a verified profile or a registered site can select a document.
//! Ordinary I/O runs first. Waiting for the first choice holds neither the
//! file lock nor a strong reference to the module or the application.
use super::*;
use files::windows::{self as managed, Readback, Resume, Revision, Write};
use std::sync::Weak;
mod config;
mod logs;

pub type FileAccess = managed::FileAccess<FileRole>;

pub(crate) struct Access {
    owner: Weak<TomcatModule>,
    send: FileAccess,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileRole {
    Xml,
    Default,
    Console,
    SiteLog,
}
impl FileRole {
    pub fn name(self) -> &'static str {
        match self {
            Self::Xml => "tomcat-xml",
            Self::Default => "tomcat-default",
            Self::Console => "tomcat-console",
            Self::SiteLog => "tomcat-site-log",
        }
    }

    pub fn allows(self, owner: &Path, file: &Path, content: Option<&[u8]>) -> bool {
        fn numeric(s: &str) -> bool {
            !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
        }
        if (self == Self::Default && content.is_some())
            || self != Self::Xml && content.is_some_and(|b| !b.is_empty())
        {
            return false;
        }
        let Ok(rel) = file.strip_prefix(owner) else {
            return false;
        };
        let Some(parts) = rel.iter().map(|p| p.to_str()).collect::<Option<Vec<_>>>() else {
            return false;
        };
        match parts.as_slice() {
            ["profiles", major, dir, name] if major.strip_prefix("tomcat").is_some_and(numeric) => {
                match (self, *dir, *name) {
                    (Self::Xml, "conf", "server.xml" | "web.xml")
                    | (Self::Default, "conf", "server.xml.default" | "web.xml.default") => true,
                    (Self::Console, "logs", name) => name
                        .strip_prefix("catalina.")
                        .and_then(|s| s.strip_suffix(".log"))
                        .is_some_and(access_log_date),
                    _ => false,
                }
            }
            ["site-logs", id, name] if self == Self::SiteLog && numeric(id) => {
                let Some((host, suffix)) = name.rsplit_once("-tomcat_access_log.") else {
                    return false;
                };
                !host.is_empty()
                    && !host.starts_with('.')
                    && !host.ends_with('.')
                    && !host.contains("..")
                    && host
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
                    && (suffix == "log" || suffix.strip_suffix(".log").is_some_and(access_log_date))
            }
            _ => false,
        }
    }
}

#[derive(PartialEq, Eq, Clone)]
struct Target {
    kind: String,
    role: FileRole,
    path: PathBuf,
    root: PathBuf,
}

fn conflict() -> Error {
    Error::new(
        "conflict",
        "The Tomcat document changed. Reopen it before continuing",
    )
}

impl TomcatModule {
    pub fn with_file_access(mut self, send: Option<FileAccess>) -> Arc<Self> {
        Arc::new_cyclic(move |owner| {
            self.document_access = send.map(|send| Access {
                owner: owner.clone(),
                send,
            });
            self
        })
    }
    fn resolve_file(&self, kind: &str, role: FileRole) -> Result<Target> {
        match role {
            FileRole::Xml | FileRole::Default => self.xml_target(Some(kind), role),
            FileRole::Console | FileRole::SiteLog => self.log_file(kind),
        }
    }

    fn may_access(&self, target: &Target) -> bool {
        self.document_access.is_some() && target.role.allows(&self.owner.path, &target.path, None)
    }

    fn ordinary<T>(&self, target: &Target, mut action: impl FnMut() -> Result<T>) -> Result<T> {
        match action() {
            Err(error) if error.code == "permission" && self.may_access(target) => action(),
            result => result,
        }
    }

    fn send_file(
        &self,
        target: &Target,
        bound: Option<&str>,
        write: Option<Write<'_>>,
        pause: &dyn Fn() -> Option<Resume>,
    ) -> Result<Readback> {
        let access = self.document_access.as_ref().ok_or_else(conflict)?;
        if !target
            .role
            .allows(&self.owner.path, &target.path, write.map(|w| w.bytes))
            || bound
                .zip(write)
                .is_some_and(|(expected, w)| expected != w.id)
        {
            return Err(conflict());
        }
        let result = (access.send)(&target.path, &self.owner.path, target.role, write, pause)?;
        if bound.is_some_and(|id| result.id != id) {
            return Err(conflict());
        }
        Ok(result)
    }

    fn after_denial<T: Serialize>(
        &self,
        edits: &mut Edits,
        target: &Target,
        denial: Error,
        write: Option<Write<'_>>,
        finish: impl Fn(&Self, &mut Edits, &Target, Readback) -> Result<T> + Clone + Send + 'static,
    ) -> Result<T> {
        if denial.code != "permission" || !self.may_access(target) {
            return Err(denial);
        }
        let bound = match managed::selected_id(&target.path) {
            Ok(id) => Some(id),
            // A protected read can be the first opportunity to obtain the file
            // index. Every write still needs the identity and digest seen on open.
            Err(e) if e.code == "permission" => write.map(|w| w.id.to_owned()),
            Err(e) => return Err(e),
        };
        let value = self.send_file(target, bound.as_deref(), write, &|| {
            let owner = self.document_access.as_ref()?.owner.clone();
            let original = target.clone();
            let bound = bound.clone();
            let draft = write.map(|w| (w.id.to_owned(), w.digest.to_owned(), w.bytes.to_vec()));
            let finish = finish.clone();
            Some(Box::new(move || {
                let this = owner
                    .upgrade()
                    .ok_or_else(|| Error::new("expired", "Tomcat document owner closed"))?;
                let mut edits = lock(&this.files)?;
                let current = this.resolve_file(&original.kind, original.role)?;
                if current != original {
                    return Err(conflict());
                }
                if let Some(previous) = &bound {
                    match managed::selected_id(&current.path) {
                        Ok(id) if id == *previous => (),
                        Err(error) if error.code == "permission" => (),
                        _ => return Err(conflict()),
                    }
                }
                let write = draft
                    .as_ref()
                    .map(|(id, digest, bytes)| Write { id, digest, bytes });
                let file = this.send_file(&current, bound.as_deref(), write, &|| None)?;
                let result = finish(&this, &mut edits, &current, file)?;
                serde_json::to_string(&result).map_err(|e| Error::new("wire", e))
            }))
        })?;
        finish(self, edits, target, value)
    }
}

#[cfg(test)]
mod tests;
