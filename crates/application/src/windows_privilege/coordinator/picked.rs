//! Only the native picker can introduce a path. A preview remains bound to
//! its generation, and a waiting action can only consume its own choice.
use super::{Error, Path, Result};
use std::{collections::HashMap, path::PathBuf};

#[derive(Clone)]
struct Target {
    path: PathBuf,
    stamp: String,
    // Populated only for an image that did not exist at dialog close.
    #[cfg(windows)]
    parents: Vec<(PathBuf, String)>,
}

pub(super) struct Action {
    target: Target,
    image: Option<Vec<u8>>,
}

pub(super) type Resume = Box<dyn FnOnce() -> Result<String> + Send>;

pub(super) enum Job {
    Picker(Action),
    Document(Resume),
}

struct Pending {
    choice: String,
    confirmed: bool,
    action: Job,
}

#[derive(Default)]
pub(super) struct Selections {
    previews: HashMap<String, Target>,
    waiting: HashMap<String, Pending>,
}

fn expired() -> Error {
    Error::new("expired", "No matching file selection")
}

impl Selections {
    fn preview(&mut self, id: &str, path: &Path) -> Option<Target> {
        if self.previews.get(id)?.path != path {
            return None;
        }
        self.previews.remove(id)
    }

    fn issue(&mut self, choice: &str, action: Action) -> Result<String> {
        self.hold(choice, Job::Picker(action))
    }
    pub(super) fn hold(&mut self, choice: &str, action: Job) -> Result<String> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce)
            .map_err(|_| Error::new("random", "Unable to prepare file selection"))?;
        let ticket = format!("{:032x}", u128::from_ne_bytes(nonce));
        self.waiting.insert(
            ticket.clone(),
            Pending {
                choice: choice.to_owned(),
                confirmed: false,
                action,
            },
        );
        Ok(ticket)
    }
    pub(super) fn confirm(&mut self, choice: Option<&str>) {
        self.waiting.retain(|_, v| {
            // A preference selection outside the original prompt is not
            // approval for a previously pending file operation.
            if v.confirmed || Some(v.choice.as_str()) != choice {
                return false;
            }
            v.confirmed = true;
            true
        });
    }
    pub(super) fn cancel(&mut self, id: &str) {
        self.waiting.retain(|_, v| v.choice != id);
    }
    pub(super) fn take(&mut self, ticket: &str, cancel: bool) -> Result<Option<Job>> {
        if cancel {
            self.waiting.remove(ticket);
            return Ok(None);
        }
        if !self.waiting.get(ticket).is_some_and(|p| p.confirmed) {
            return Err(expired());
        }
        Ok(Some(
            self.waiting.remove(ticket).ok_or_else(expired)?.action,
        ))
    }
}

fn under(root: &Path, path: &Path, image: bool) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return false;
    };
    let Some(text) = relative.to_str() else {
        return false;
    };
    if text.is_empty()
        || text.contains(':')
        || text.split(['/', '\\']).any(|s| {
            s.is_empty()
                || s == "."
                || s == ".."
                || s.ends_with([' ', '.'])
                || s.chars().any(char::is_control)
        })
    {
        return false;
    }
    if !image {
        return true;
    }
    // ImageCompress already excludes its own data tree. Never expand this
    // to other exports or allow the generic file API to bypass its root.
    if text
        .split(['/', '\\'])
        .next()
        .is_some_and(|s| s.eq_ignore_ascii_case("tools"))
    {
        return false;
    }
    relative
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|s| {
            matches!(
                s.to_ascii_lowercase().as_str(),
                "jpeg" | "jpg" | "png" | "webp" | "avif" | "gif" | "tiff" | "heif"
            )
        })
}

const IMPORT_LIMIT: usize = 5 * 1024 * 1024;

// The retry has its own consistency check, but even a stable ordinary
// read is stale if it no longer refers to the file which was selected.
fn checked_retry(expected: &Target, current: Result<Target>, value: String) -> Result<String> {
    if current.is_ok_and(|now| now.path == expected.path && now.stamp == expected.stamp) {
        Ok(value)
    } else {
        Err(Error::new("importConflict", "The selected file changed"))
    }
}

fn import_readback(raw: &str, expected: &str) -> Result<Vec<u8>> {
    let (id, bytes) = super::documents::bounded_readback(raw, IMPORT_LIMIT)?;
    let length = expected
        .split_once('.')
        .filter(|(file, attrs)| {
            file == &id
                && attrs.len() == 32
                && attrs
                    .bytes()
                    .all(|v| v.is_ascii_digit() || (b'a'..=b'f').contains(&v))
        })
        .and_then(|(_, attrs)| u64::from_str_radix(&attrs[16..], 16).ok());
    if length != Some(bytes.len() as u64) {
        return Err(Error::new(
            "windows_helper_unconfirmed",
            "Incomplete file import",
        ));
    }
    Ok(bytes)
}

#[cfg(windows)]
mod native;
#[cfg(windows)]
pub(crate) use native::preview_access;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_signed_import_must_match_both_the_selected_file_and_its_size() {
        let id = "ab".repeat(12);
        let stamp = |size: u64| format!("{id}.0123456789abcdef{size:016x}");
        let reply = |payload: &str| format!("{id}.{payload}");
        assert!(import_readback(&reply(""), &stamp(0)).unwrap().is_empty());
        assert_eq!(import_readback(&reply("YWJj"), &stamp(3)).unwrap(), b"abc");
        for (data, expected) in [
            (reply("YQ=="), stamp(3)),
            (reply(""), stamp(3)),
            (reply("YWJj"), stamp(1)),
            (reply("YWJj"), stamp(3).replace("ab", "ca")),
            (reply("YWJj"), format!("{id}.bad")),
            (reply("bad"), stamp(3)),
        ] {
            assert!(import_readback(&data, &expected).is_err());
        }
    }

    fn target(path: &str) -> Target {
        Target {
            path: PathBuf::from(path),
            stamp: "ID".into(),
            #[cfg(windows)]
            parents: Vec::new(),
        }
    }
    #[test]
    fn a_readable_replacement_cannot_finish_a_denied_import() {
        let selected = target("old.ini");
        let mut changed = target("old.ini");
        changed.stamp = "second".into();
        for mismatch in [
            Ok(changed),
            Ok(target("other.ini")),
            Err(Error::new("permission", "denied")),
        ] {
            assert_eq!(
                checked_retry(&selected, mismatch, "different".into())
                    .unwrap_err()
                    .code,
                "importConflict"
            );
        }
        assert_eq!(
            checked_retry(&selected, Ok(selected.clone()), "kept".into()).unwrap(),
            "kept"
        );
    }
    fn action() -> Action {
        Action {
            target: target("config.ini"),
            image: None,
        }
    }
    #[test]
    fn selected_documents_reject_ambiguous_paths_wrong_roles_and_the_protected_image_root() {
        let root = Path::new("profile");
        for path in [
            "profile",
            "other/a",
            "profile/a/../b",
            "profile/s:x",
            "profile/trailing.",
        ] {
            assert!(!under(root, Path::new(path), false), "{path}");
        }
        for path in [
            "profile/Tools/preview.jpg",
            "profile/tools/a.png",
            "profile/a.ini",
            "profile/a.png.exe",
        ] {
            assert!(!under(root, Path::new(path), true), "{path}");
        }
        assert!(under(root, Path::new("profile/php/a.ini"), false));
        assert!(under(root, Path::new("profile/export/a.JpG"), true));
    }
    #[test]
    fn abandoned_document_jobs_release_their_data_without_running() {
        use std::sync::Arc;

        for end in ["cancel", "withdraw", "new_choice", "settings", "shutdown"] {
            let mut selected = Selections::default();
            let data = Arc::new(vec![42u8; 1024]);
            let witness = Arc::downgrade(&data);
            let job = Job::Document(Box::new(move || {
                drop(data);
                panic!("a withdrawn selection must never run");
            }));
            let ticket = selected.hold("batch", job).unwrap();
            if end != "cancel" {
                selected.confirm(Some("batch"));
            }
            assert!(witness.upgrade().is_some());
            match end {
                "cancel" => selected.cancel("batch"),
                "withdraw" => assert!(selected.take(&ticket, true).unwrap().is_none()),
                "new_choice" => selected.confirm(Some("next")),
                "settings" => selected.confirm(None),
                "shutdown" => drop(std::mem::take(&mut selected)),
                _ => unreachable!(),
            }
            assert!(witness.upgrade().is_none(), "{end}");
            assert!(selected.take(&ticket, false).is_err(), "{end}");
        }
    }

    #[test]
    fn import_and_preview_selection_are_independent_single_use_and_never_substitute_paths() {
        let mut selected = Selections::default();
        selected.previews.insert("21".into(), target("first.png"));
        assert!(selected.preview("20", Path::new("first.png")).is_none());
        assert!(selected.preview("21", Path::new("second.png")).is_none());
        let out = selected.preview("21", Path::new("first.png")).unwrap();
        assert!(selected.preview("21", Path::new("first.png")).is_none());
        let preview = selected
            .issue(
                "file-0-1",
                Action {
                    target: out,
                    image: Some(vec![1, 2]),
                },
            )
            .unwrap();
        let import = selected.issue("file-0-1", action()).unwrap();
        let unrelated = selected.issue("file-0-2", action()).unwrap();
        assert_ne!(import, preview);
        assert!(selected.take(&import, false).is_err());
        selected.confirm(Some("file-0-1"));
        assert!(selected.take(&unrelated, false).is_err());
        let Some(Job::Picker(resumed)) = selected.take(&preview, false).unwrap() else {
            panic!("wrong action")
        };
        assert_eq!(resumed.target.path, Path::new("first.png"));
        assert_eq!(resumed.target.stamp, "ID");
        assert_eq!(resumed.image, Some(vec![1, 2]));
        assert!(selected.take(&preview, false).is_err());
        assert!(selected.take(&import, true).unwrap().is_none());
        assert!(selected.take(&import, false).is_err());
        let abandoned = selected.issue("file-1-3", action()).unwrap();
        selected.cancel("file-1-3");
        selected.confirm(Some("file-1-3"));
        assert!(selected.take(&abandoned, false).is_err());
    }
}
