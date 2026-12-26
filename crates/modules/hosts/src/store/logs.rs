//! A log is selected by registration identity and owner, never by a bridge path.
use super::*;
use flyenv_module_api::files::{LogChunk, LogCursor};
use flyenv_shared::preferences;

const SELECTION: &str = "site-log-kind.json";
const NGINX: &str = "vhost/logs";

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    Caddy,
    Frankenphp,
    #[default]
    NginxAccess,
    NginxError,
    ApacheAccess,
    ApacheError,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Read,
    Clear,
    Reveal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LogRequest {
    id: String,
    revision: String,
    kind: Kind,
    action: Action,
    cursor: Option<LogCursor>,
    #[serde(default)]
    remember: bool,
}

impl Kind {
    fn target(self, id: &str) -> (&'static str, String) {
        match self {
            Self::Caddy => ("caddy/logs", format!("{id}.log")),
            Self::Frankenphp => ("frankenphp/logs", format!("{id}.log")),
            Self::NginxAccess => ("hosts/vhost/logs", format!("{id}.log")),
            Self::NginxError => ("hosts/vhost/logs", format!("{id}.error.log")),
            Self::ApacheAccess => ("apache/common/logs", format!("{id}-access_log")),
            Self::ApacheError => ("apache/common/logs", format!("{id}-error_log")),
        }
    }
}

impl Sites {
    pub fn nginx_site_logs(&self) -> Result<PathBuf> {
        self.directory.create_subdirectory(Path::new(NGINX))
    }

    #[cfg(unix)]
    pub fn retire_nginx_logs(&self) -> Result<()> {
        let pending = self.pending_log_removals(SiteLogOwner::Nginx)?;
        if pending.is_empty() {
            return Ok(());
        }
        let names = pending
            .iter()
            .flat_map(|id| [format!("{id}.log"), format!("{id}.error.log")])
            .collect::<Vec<_>>();
        files::remove_private_files(&self.directory.path, Path::new(NGINX), &names)?;
        self.finish_log_removals(SiteLogOwner::Nginx, &pending)
    }

    pub(crate) fn log_kind(&self) -> Result<Kind> {
        let root = &self.directory.path;
        let path = root.join(SELECTION);
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(Kind::NginxAccess);
        }
        files::checked_private_file(&path, root)?;
        preferences::read(root, SELECTION).map_err(|e| Error::new("siteLog", e))
    }

    pub(crate) fn site_log(&self, args: LogRequest) -> Result<LogChunk> {
        let _guard = lock(&self.edit)?;
        let doc = self.read_for_preview()?;
        if doc.revision != args.revision
            || doc.rows[doc.position(&args.id)?]["legacyReview"] == true
        {
            return Err(Error::new("conflict", "Site changed. Reopen its logs."));
        }
        let (folder, name) = args.kind.target(&args.id);
        let root = self.application_root();
        let dir = root.join(folder);
        if dir.is_symlink() || (dir.try_exists()? && (!dir.is_dir() || dir.canonicalize()? != dir))
        {
            return Err(Error::new("ownership", "Unexpected site log directory"));
        }
        let path = dir.join(&name);
        let kind = format!("{folder}/{name}");
        let cursor = args.cursor.as_ref();
        match args.action {
            Action::Read => {
                let chunk = files::read_log(&path, root, &kind, cursor)?;
                if args.remember {
                    preferences::write(&self.directory.path, SELECTION, args.kind)
                        .map_err(|e| Error::new("siteLog", e))?;
                }
                Ok(chunk)
            }
            Action::Clear => {
                let saved = cursor
                    .filter(|c| c.kind == kind && !c.id.is_empty())
                    .ok_or_else(|| {
                        Error::new("conflict", "Refresh the selected site log before clearing.")
                    })?;
                files::clear_log_if_current(&path, root, &kind, Some(&saved.id))
            }
            Action::Reveal => {
                let path = files::checked_private_file(&path, root)?;
                let chunk = files::read_log(&path, root, &kind, cursor)?;
                #[cfg(target_os = "macos")]
                crate::links::show_in_finder(path)?;
                #[cfg(not(target_os = "macos"))]
                return Err(Error::new("unsupported", "Finder is unavailable"));
                #[cfg(target_os = "macos")]
                Ok(chunk)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_files_are_independent_and_clear_requires_registration_and_file_identity() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let sites = Sites::open(&root).unwrap();
        let path = root.join("hosts/host.json");
        std::fs::write(&path,r#"[{"id":1,"name":"same.test"},{"id":2,"name":"same.test"},{"id":3,"legacyReview":true}]"#).unwrap();
        let list = sites.list().unwrap();
        let request = |site: &str, kind, action, cursor| {
            sites.site_log(LogRequest {
                revision: list.revision.clone(),
                id: site.into(),
                kind,
                action,
                cursor,
                remember: true,
            })
        };
        assert!(
            !request("1", Kind::NginxAccess, Action::Read, None)
                .unwrap()
                .exists
        );
        for kind in [
            Kind::NginxAccess,
            Kind::NginxError,
            Kind::ApacheAccess,
            Kind::ApacheError,
            Kind::Caddy,
            Kind::Frankenphp,
        ] {
            let (dir, file) = kind.target("1");
            std::fs::create_dir_all(root.join(dir)).unwrap();
            let log = root.join(dir).join(file);
            let neighbor = root.join(dir).join(kind.target("2").1);
            std::fs::write(&log, "individual\n").unwrap();
            std::fs::write(&neighbor, "outside").unwrap();
            let first = request("1", kind, Action::Read, None).unwrap();
            assert_eq!(first.text, "individual\n");
            assert_eq!(first.path, log);
            assert_eq!(sites.log_kind().unwrap().target("1"), kind.target("1"));
            assert!(request("2", kind, Action::Clear, first.cursor.clone()).is_err());
            assert!(request("3", kind, Action::Read, None).is_err());
            assert!(request("1", kind, Action::Clear, None).is_err());
            std::fs::rename(&log, log.with_extension("old")).unwrap();
            std::fs::write(&log, "replaced").unwrap();
            assert!(request("1", kind, Action::Clear, first.cursor).is_err());
            let next = request("1", kind, Action::Read, None).unwrap();
            request("1", kind, Action::Clear, next.cursor).unwrap();
            assert_eq!(std::fs::metadata(&log).unwrap().len(), 0);
            assert_eq!(std::fs::read_to_string(&neighbor).unwrap(), "outside");
            #[cfg(unix)]
            {
                std::fs::remove_file(&log).unwrap();
                std::os::unix::fs::symlink(&neighbor, &log).unwrap();
                assert!(request("1", kind, Action::Read, None).is_err());
            }
        }
        std::fs::write(path, "[]").unwrap();
        assert!(request("1", Kind::Caddy, Action::Read, None).is_err());
    }
}
