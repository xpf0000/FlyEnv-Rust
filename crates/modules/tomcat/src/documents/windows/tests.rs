use super::*;
use serde_json::{Value, json};
use site::{Catalog, Change, Position, Registry, Site};

#[derive(Default)]
struct Sites(Mutex<Vec<Site>>);
impl Registry for Sites {
    fn read(&self) -> Result<Catalog> {
        let items = lock(&self.0)?.clone();
        Ok(Catalog {
            has_sites: !items.is_empty(),
            items,
            revision: "fixture".into(),
            other_names: vec![],
            warning: None,
            certificate_request: None,
            certificate_error: None,
            certificate_needs_helper: None,
            restart: None,
        })
    }
    fn release(&self, _: &str, _: &Site) -> Result<()> {
        unreachable!()
    }
    fn position(&self, _: Position) -> Result<Catalog> {
        unreachable!()
    }
    fn save(
        &self,
        _: Change,
        _: &mut dyn FnMut(&[Site]) -> Result<()>,
    ) -> Result<(Catalog, bool, Option<u64>)> {
        unreachable!()
    }
    fn trust_issued(&self, _: &str, _: u64) -> Result<Option<String>> {
        unreachable!()
    }
    fn deploy(
        &self,
        _: &mut dyn FnMut(&[Site], bool) -> Result<()>,
    ) -> Result<Option<(String, u64)>> {
        unreachable!()
    }
}
#[derive(Default)]
struct Broker {
    pending: Mutex<Option<Resume>>,
    calls: Mutex<Vec<(FileRole, bool)>>,
}
impl Broker {
    fn send(self: &Arc<Self>) -> FileAccess {
        let broker = self.clone();
        Arc::new(move |path, owner, role, write, pause| {
            assert!(role.allows(owner, path, write.map(|w| w.bytes)));
            let mut calls = lock(&broker.calls)?;
            if calls.is_empty() {
                *lock(&broker.pending)? = Some(pause().expect("missing continuation"));
                calls.push((role, false));
                return Err(Error::new("windowsFileChoice", "waiting"));
            }
            calls.push((role, true));
            let snapshot = managed::read(path, owner)?;
            if let Some(write) = write {
                if snapshot.id != write.id
                    || files::config_revision(&snapshot.bytes) != write.digest
                {
                    return Err(conflict());
                }
                fs::write(path, write.bytes)?;
            }
            managed::read(path, owner)
        })
    }
    fn resume(&self) -> Result<Value> {
        let next = lock(&self.pending)?.take().unwrap();
        Ok(serde_json::from_str(&next()?).unwrap())
    }
}

struct Fixture {
    module: Arc<TomcatModule>,
    broker: Arc<Broker>,
    sites: Arc<Sites>,
    doc: Documents,
    _temp: tempfile::TempDir,
}
impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let home = root.join("dist");
        let bin = home.join(discovery::LAUNCHER);
        fs::create_dir_all(home.join("conf")).unwrap();
        fs::write(
            home.join("conf/server.xml"),
            "<Server port=\"8005\"><Service><Connector port=\"8080\"/></Service></Server>",
        )
        .unwrap();
        fs::write(home.join("conf/web.xml"), "<web-app>\r\n</web-app>").unwrap();
        let sites = Arc::new(Sites::default());
        lock(&sites.0).unwrap().push(Site {
            id: 7,
            name: "sample.test".into(),
            ..Default::default()
        });
        let broker = Arc::new(Broker::default());
        let module = TomcatModule::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )
        .unwrap()
        .with_sites(sites.clone())
        .with_file_access(Some(broker.send()));
        let install =
            serde_json::from_value(json!({"home":home,"version":"10.1.63","receipt":[]})).unwrap();
        lock(&module.verified).unwrap().insert(bin.clone(), install);
        module
            .save_preferences(VersionPreferences {
                selected: bin.to_str().unwrap().into(),
                ..Default::default()
            })
            .unwrap();
        let doc = module.documents(&bin).unwrap();
        Self {
            module,
            broker,
            sites,
            doc,
            _temp: tmp,
        }
    }
    fn site_log(&self) -> PathBuf {
        let dir = self.module.owner.path.join("site-logs/7");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sample.test-tomcat_access_log.2026-10-01.log");
        fs::write(&path, "first").unwrap();
        path
    }
}
const SITE: &str = "site:7:sample.test";

#[test]
fn a_console_drawer_keeps_its_calendar_day_and_profile() {
    let current = "11:console:2027-01-01";
    assert_eq!(
        pinned_console(current, "11:console:2026-12-31").unwrap(),
        "catalina.2026-12-31.log"
    );
    assert_eq!(
        pinned_console(current, "11:console").unwrap(),
        "catalina.2027-01-01.log"
    );
    assert!(pinned_console(current, "12:console:2027-01-01").is_none());
    assert!(pinned_console(current, "11:console:2026-02-29").is_none());
    assert!(pinned_console(current, "11:console:../../secret").is_none());
}

#[test]
fn fixed_roles_limit_saves_templates_and_exact_log_names() {
    use FileRole::*;
    let root = Path::new("tomcat");
    for (role, file, write, allowed) in [
        (Xml, "profiles/tomcat10/conf/server.xml", Some("edit"), true),
        (Xml, "profiles/tomcat10/conf/web.xml", Some("edit"), true),
        (Xml, "profiles/tomcat10/conf/context.xml", None, false),
        (Xml, "profiles/tomcat10/../conf/web.xml", None, false),
        (
            Default,
            "profiles/tomcat10/conf/server.xml.default",
            None,
            true,
        ),
        (
            Default,
            "profiles/tomcat10/conf/server.xml.default",
            Some(""),
            false,
        ),
        (
            Console,
            "profiles/tomcat10/logs/catalina.2024-02-29.log",
            Some(""),
            true,
        ),
        (
            Console,
            "profiles/tomcat10/logs/catalina.2024-02-29.log",
            Some("edit"),
            false,
        ),
        (
            Console,
            "profiles/tomcat10/logs/catalina.2025-02-29.log",
            None,
            false,
        ),
        (
            SiteLog,
            "site-logs/7/a.test-tomcat_access_log.2024-01-01.log",
            Some(""),
            true,
        ),
        (
            SiteLog,
            "site-logs/7/a.test-tomcat_access_log.log",
            None,
            true,
        ),
        (
            SiteLog,
            "site-logs/7/a.test-tomcat_access_log.log",
            Some("edit"),
            false,
        ),
        (
            SiteLog,
            "site-logs/7/a.test-tomcat_access_log.log.exe",
            None,
            false,
        ),
    ] {
        let content = write.map(str::as_bytes);
        assert_eq!(
            role.allows(root, &root.join(file), content),
            allowed,
            "{file}"
        );
        assert!(!role.allows(root, &Path::new("external").join(file), content));
    }
}

#[test]
fn ordinary_xml_and_log_operations_are_bound_to_physical_files() {
    let f = Fixture::new();
    let m = &f.module;
    let opened = m.read_xml(Some(&f.doc.web)).unwrap();
    assert_eq!(m.reveal_xml(&f.doc.web).unwrap(), opened.path);
    assert!(m.save_xml("<Server/>", &opened.revision).is_err());
    let next = m
        .save_xml("<web-app>\n<!--next-->\n</web-app>", &opened.revision)
        .unwrap();
    assert!(next.text.contains("\r\n"));
    assert!(m.read_default_xml(&f.doc.server).unwrap().is_none());
    let path = next.path;
    fs::rename(&path, path.with_extension("old")).unwrap();
    fs::write(&path, &next.text).unwrap();
    assert!(m.save_xml("<web-app/>", &next.revision).is_err());
    let first = f.site_log();
    let console = f.doc.directory.join("logs").join(console_name());
    fs::write(&console, "console").unwrap();
    for (key, path) in [(&*f.doc.console_log, console), (SITE, first)] {
        let log = m.read_bound_log(key, None).unwrap();
        assert_eq!(m.reveal_file(key).unwrap(), path);
        let cursor = log.cursor.unwrap();
        assert!(!m.read_bound_log(key, Some(&cursor)).unwrap().reset);
        fs::rename(&path, path.with_extension("old")).unwrap();
        fs::write(&path, "replacement").unwrap();
        assert!(m.clear_bound_log(key, Some(&cursor.id)).is_err());
        let current = m.read_bound_log(key, None).unwrap().cursor.unwrap();
        let alias = path.with_extension("alias");
        fs::hard_link(&path, &alias).unwrap();
        assert!(m.clear_bound_log(key, Some(&current.id)).is_err());
        assert!(m.read_bound_log(key, None).is_err());
        assert_eq!(fs::read(&alias).unwrap(), b"replacement");
        fs::remove_file(alias).unwrap();
        m.clear_bound_log(key, Some(&current.id)).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"");
    }
    assert!(lock(&f.broker.calls).unwrap().is_empty());
}

#[cfg(target_os = "macos")]
mod permissions {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    fn mode(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn resume_xml_read_write_template_and_cancelled_selection() {
        for action in ["editor", "save", "default", "changed", "replaced", "stale"] {
            let f = Fixture::new();
            let m = &f.module;
            let opened = m.read_xml(Some(&f.doc.web)).unwrap();
            let mut path = opened.path.clone();
            let key = &f.doc.web;
            let role = if action == "default" {
                path.set_extension("xml.default");
                fs::write(&path, "<web-app/>").unwrap();
                FileRole::Default
            } else {
                FileRole::Xml
            };
            let saving = matches!(action, "save" | "changed" | "replaced" | "stale");
            mode(&path, if saving { 0o400 } else { 0 });
            let previous = m.document_state(key).unwrap();
            assert_eq!(m.reveal_xml(key).unwrap(), opened.path);
            assert_eq!(previous.exists, action == "default");
            assert!(lock(&f.broker.calls).unwrap().is_empty());
            let outcome = if saving {
                m.save_xml("<web-app>\n<!--draft-->\n</web-app>", &opened.revision)
                    .unwrap_err()
            } else if action == "default" {
                m.read_default_xml(key).unwrap_err()
            } else {
                m.read_xml(Some(key)).unwrap_err()
            };
            assert_eq!(outcome.code, "windowsFileChoice", "{outcome}");
            mode(&path, 0o600);
            match action {
                "replaced" => {
                    fs::rename(&path, path.with_extension("other")).unwrap();
                    fs::write(&path, &opened.text).unwrap();
                }
                "changed" => fs::write(&path, "<web-app>external</web-app>").unwrap(),
                "stale" => {
                    m.save_preferences(VersionPreferences::default()).unwrap();
                }
                _ => (),
            }
            let result = f.broker.resume();
            assert!(lock(&f.broker.pending).unwrap().is_none());
            match action {
                "editor" => assert_eq!(result.unwrap()["revision"], opened.revision),
                "save" => {
                    let saved = result.unwrap();
                    assert_eq!(saved["text"], "<web-app>\r\n<!--draft-->\r\n</web-app>");
                    assert_eq!(fs::read_to_string(&path).unwrap(), saved["text"]);
                    assert_ne!(saved["revision"], opened.revision);
                }
                "default" => assert_eq!(result.unwrap(), "<web-app/>"),
                _ => {
                    assert!(result.is_err());
                    assert!(!fs::read_to_string(&path).unwrap().contains("draft"));
                }
            }
            let actual = lock(&f.broker.calls).unwrap();
            if matches!(action, "stale" | "replaced") {
                assert_eq!(*actual, [(role, false)]);
            } else {
                assert_eq!(*actual, [(role, false), (role, true)]);
            }
        }
    }

    #[test]
    fn a_log_choice_is_bound_to_its_registered_site_and_opened_file() {
        for action in ["read", "clear", "rotate", "deregister"] {
            let f = Fixture::new();
            let m = &f.module;
            let path = f.site_log();
            let first = m.read_bound_log(SITE, None).unwrap();
            mode(&path, if action == "read" { 0 } else { 0o400 });
            let before = m.document_state(SITE).unwrap();
            assert!(before.exists);
            assert_eq!(m.reveal_file(SITE).unwrap(), path);
            assert!(lock(&f.broker.calls).unwrap().is_empty());
            let outcome = if action == "read" {
                m.read_bound_log(SITE, None).unwrap_err()
            } else {
                m.clear_bound_log(SITE, Some(&first.cursor.unwrap().id))
                    .unwrap_err()
            };
            assert_eq!(outcome.code, "windowsFileChoice", "{outcome}");
            mode(&path, 0o600);
            if action == "rotate" {
                fs::write(
                    path.with_file_name("sample.test-tomcat_access_log.2026-10-02.log"),
                    "second",
                )
                .unwrap();
            }
            if action == "deregister" {
                lock(&f.sites.0).unwrap().clear();
            }
            let resumed = f.broker.resume();
            match action {
                "read" => assert_eq!(resumed.unwrap()["text"], "first"),
                "clear" => {
                    assert_eq!(resumed.unwrap()["cursor"]["offset"], 0);
                    assert_eq!(fs::read(&path).unwrap(), b"");
                }
                _ => {
                    assert!(resumed.is_err());
                    assert_eq!(lock(&f.broker.calls).unwrap().len(), 1);
                    assert_eq!(fs::read_to_string(&path).unwrap(), "first");
                }
            }
        }
    }

    #[test]
    fn a_choice_cannot_retain_the_module_or_its_directory_lease() {
        let f = Fixture::new();
        let opened = f.module.read_xml(Some(&f.doc.web)).unwrap();
        mode(&opened.path, 0);
        assert_eq!(
            f.module.read_xml(Some(&f.doc.web)).unwrap_err().code,
            "windowsFileChoice"
        );
        let weak = Arc::downgrade(&f.module);
        drop(f.module);
        assert!(weak.upgrade().is_none());
        assert_eq!(f.broker.resume().unwrap_err().code, "expired");
        assert_eq!(lock(&f.broker.calls).unwrap().len(), 1);
    }
}

#[test]
fn the_right_to_read_one_site_cannot_follow_a_new_registration() {
    let f = Fixture::new();
    let m = &f.module;
    f.site_log();
    let target = m.log_file(SITE).unwrap();
    let error = m
        .after_denial(
            &mut lock(&m.files).unwrap(),
            &target,
            Error::new("permission", "test"),
            None,
            |_, _, _, _| Ok(true),
        )
        .unwrap_err();
    assert_eq!(error.code, "windowsFileChoice");
    lock(&f.sites.0).unwrap()[0].name = "replacement.test".into();
    assert!(f.broker.resume().is_err());
    assert_eq!(lock(&f.broker.calls).unwrap().len(), 1);
}
