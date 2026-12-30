// The same state machine runs with ordinary files and an explicit permission
// seam. No test invokes the computer's system hosts, DNS or Windows tasks.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    fs, io,
    sync::atomic::{AtomicUsize, Ordering},
};

const INITIAL: &str = "\u{feff}127.0.0.1 localhost\r\n# 本机注释\r\n";
const ID: &str = "deadcafe1234567890abcdef";

struct Fixture {
    _dir: tempfile::TempDir,
    writer: Writer,
    sites: Sites,
    flushes: Arc<AtomicUsize>,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let sites = Sites::open(dir.path()).unwrap();
        let path = dir.path().join("hosts 文件");
        fs::write(&path, INITIAL).unwrap();
        let flushes = Arc::new(AtomicUsize::new(0));
        let count = flushes.clone();
        let source = path.clone();
        let access = Access {
            open: Box::new(move |write| {
                Ok((
                    fs::File::options().read(true).write(write).open(&source)?,
                    ID.into(),
                ))
            }),
            authorize: Some(Arc::new(|_, _, _| {
                panic!("ordinary operation must not ask")
            })),
            flush: Box::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }),
        };
        let result = Self {
            _dir: dir,
            sites,
            writer: Writer {
                access,
                target: path,
                state: Mutex::default(),
            },
            flushes,
        };
        result.register("project.test");
        result
    }
    fn register(&self, domain: &str) {
        fs::write(
            self._dir.path().join("hosts/host.json"),
            serde_json::json!([{"id":1,"name":domain}]).to_string(),
        )
        .unwrap();
    }
    fn content(&self) -> String {
        fs::read_to_string(&self.writer.target).unwrap()
    }
    fn prepare(&self, action: Action, content: Option<String>) -> String {
        self.writer
            .prepare(
                &self.sites,
                Prepare {
                    action,
                    digest: digest(&self.content()),
                    content,
                },
            )
            .unwrap()
            .id
    }
}
#[test]
fn ordinary_preview_edit_sync_no_change_and_exit_keep_bytes_outside_the_block() {
    let f = Fixture::new();
    let w = &f.writer;
    let preview = serde_json::to_value(w.preview(&f.sites).unwrap()).unwrap();
    assert_eq!(preview["content"], INITIAL);
    assert!(
        preview["merged"]
            .as_str()
            .unwrap()
            .contains("::1     project.test")
    );
    let added = format!("{INITIAL}# manual\r\n");
    let id = f.prepare(Action::Replace, Some(added.clone()));
    let result = serde_json::to_value(w.commit(&f.sites, &id).unwrap()).unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(result["saved"]["content"], added);
    assert_eq!(result["saved"]["digest"], digest(&added));
    assert_eq!(result["saved"]["path"], f.writer.target.to_str().unwrap());
    let status = serde_json::to_value(w.status(&f.sites).unwrap()).unwrap();
    assert_eq!(status["path"], result["saved"]["path"]);
    assert!(w.commit(&f.sites, &id).is_err());
    assert_eq!(f.flushes.load(Ordering::SeqCst), 0);
    assert!(w.sync(&f.sites).unwrap());
    assert!(f.content().starts_with(&added));
    assert!(!w.sync(&f.sites).unwrap());
    assert_eq!(f.flushes.load(Ordering::SeqCst), 1);
    f.register("next.test");
    assert!(w.sync(&f.sites).unwrap());
    assert!(f.content().contains("next.test"));
    w.shutdown().unwrap();
    assert_eq!(f.content(), added);
    assert_eq!(f.flushes.load(Ordering::SeqCst), 3);
    assert!(w.sync(&f.sites).is_err());
    w.shutdown().unwrap();
}
#[test]
fn preview_tickets_reject_renames_stale_registration_expiry_and_manual_edits() {
    let mut f = Fixture::new();
    let id = f.prepare(Action::Sync, None);
    assert!(!f.writer.cancel("different").unwrap());
    assert!(f.writer.cancel(&id).unwrap());
    assert!(f.writer.commit(&f.sites, &id).is_err());
    let id = f.prepare(Action::Sync, None);
    f.writer
        .state
        .lock()
        .unwrap()
        .pending
        .as_mut()
        .unwrap()
        .expires = Instant::now();
    assert!(f.writer.commit(&f.sites, &id).is_err());
    let id = f.prepare(Action::Sync, None);
    f.register("replacement.test");
    assert!(f.writer.commit(&f.sites, &id).is_err());
    let id = f.prepare(Action::Clear, None);
    let file = f.writer.target.clone();
    f.writer.access.open = Box::new(move |write| {
        Ok((
            fs::File::options().read(true).write(write).open(&file)?,
            "other identity".into(),
        ))
    });
    assert!(f.writer.commit(&f.sites, &id).is_err());
    assert_eq!(f.content(), INITIAL);
    assert!(f.writer.sync(&f.sites).unwrap());
    let foreign = f.content().replace("replacement.test", "manual.test");
    fs::write(&f.writer.target, &foreign).unwrap();
    assert!(f.writer.sync(&f.sites).is_err());
    assert!(f.writer.shutdown().is_err());
    assert_eq!(f.content(), foreign);
}
#[test]
fn permission_before_dispatch_preserves_ticket_but_an_unknown_result_consumes_it() {
    let mut f = Fixture::new();
    let id = f.prepare(Action::Replace, Some("replacement".into()));
    let count = Arc::new(AtomicUsize::new(0));
    let requests = count.clone();
    let file = f.writer.target.clone();
    f.writer.access.open = Box::new(move |write| {
        if write {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok((fs::File::open(&file)?, ID.into()))
    });
    f.writer.access.authorize = Some(Arc::new(move |expected, data, closing| {
        assert_eq!(expected, format!("{}.{}", ID, digest(INITIAL)));
        assert_eq!(data.unwrap(), STANDARD.encode("replacement"));
        assert!(!closing);
        let code = if requests.fetch_add(1, Ordering::SeqCst) == 0 {
            "windowsHostsChoice"
        } else {
            "helperUncertain"
        };
        Err(Error::new(code, "fixture"))
    }));
    for code in ["windowsHostsChoice", "helperUncertain", "hostsChanged"] {
        assert_eq!(f.writer.commit(&f.sites, &id).err().unwrap().code, code);
    }
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(f.content(), INITIAL);
}
#[test]
fn protected_manual_editor_authorizes_each_read_and_write_once_and_checks_even_no_op() {
    let mut f = Fixture::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    f.writer.access.open = Box::new(|_| Err(io::ErrorKind::PermissionDenied.into()));
    f.writer.access.authorize = Some(Arc::new(move |expected, data, closing| {
        assert!(!closing);
        match counter.fetch_add(1, Ordering::SeqCst) {
            0 => {
                assert!(data.is_none());
                assert_eq!(expected, "hosts-v1");
                Ok(format!("{ID}.{}", STANDARD.encode(INITIAL)))
            }
            1 => {
                assert_eq!(expected, format!("{ID}.{}", digest(INITIAL)));
                assert_eq!(data.unwrap(), STANDARD.encode("manual"));
                Ok("changed".into())
            }
            2 => {
                assert_eq!(expected, format!("{ID}.{}", digest("manual")));
                assert_eq!(data.unwrap(), STANDARD.encode("manual"));
                Ok("unchanged".into())
            }
            3 => Err(conflict()),
            _ => panic!("unexpected protected call"),
        }
    }));
    f.writer.preview(&f.sites).unwrap();
    let save = |previous: &str| {
        let plan = f.writer.prepare(
            &f.sites,
            Prepare {
                action: Action::Replace,
                digest: digest(previous),
                content: Some("manual".into()),
            },
        )?;
        f.writer.commit(&f.sites, &plan.id)
    };
    assert!(save(INITIAL).unwrap().changed);
    assert!(!save("manual").unwrap().changed);
    assert!(save("manual").is_err());
    assert!(save(INITIAL).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    assert_eq!(f.flushes.load(Ordering::SeqCst), 0);
}

#[test]
fn manual_replace_checks_the_shown_identity_at_prepare_and_again_before_no_op() {
    let mut f = Fixture::new();
    f.writer.preview(&f.sites).unwrap();
    let first = f.prepare(Action::Replace, Some(INITIAL.to_owned()));
    let path = f.writer.target.clone();
    f.writer.access.open = Box::new(move |write| {
        Ok((
            fs::File::options().read(true).write(write).open(&path)?,
            "replaced".into(),
        ))
    });
    assert!(f.writer.commit(&f.sites, &first).is_err());
    assert!(
        f.writer
            .prepare(
                &f.sites,
                Prepare {
                    action: Action::Replace,
                    digest: digest(INITIAL),
                    content: Some("different".into()),
                }
            )
            .is_err()
    );
    assert_eq!(f.content(), INITIAL);
}

#[test]
fn only_denied_reads_can_fall_back_and_invalid_results_are_rejected() {
    let mut f = Fixture::new();
    for reason in [
        io::ErrorKind::NotFound,
        io::ErrorKind::Other,
        io::ErrorKind::WouldBlock,
    ] {
        f.writer.access.open = Box::new(move |_| Err(reason.into()));
        assert!(f.writer.preview(&f.sites).is_err());
    }
    f.writer.access.open = Box::new(|_| Err(io::ErrorKind::PermissionDenied.into()));
    for bad in [
        "",
        "wrong.aGk=",
        "deadcafe1234567890abcdef.???",
        "deadcafe1234567890abcdef.AA==",
    ] {
        f.writer.access.authorize = Some(Arc::new(move |_, _, _| Ok(bad.to_string())));
        assert!(f.writer.preview(&f.sites).is_err());
    }
    f.writer.access.authorize = Some(Arc::new(|method, data, closing| {
        assert_eq!(method, "hosts-v1");
        assert!(data.is_none() && !closing);
        Ok(format!("{ID}.{}", STANDARD.encode(INITIAL)))
    }));
    let preview = serde_json::to_value(f.writer.preview(&f.sites).unwrap()).unwrap();
    assert_eq!(preview["content"], INITIAL);
    f.writer.access.authorize = None;
    assert!(!f.writer.status(&f.sites).unwrap().available);
    assert!(!f.writer.sync(&f.sites).unwrap());
}
