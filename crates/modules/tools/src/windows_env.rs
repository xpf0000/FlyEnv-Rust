//! Windows System Env edits the raw machine PATH. Expansion, per-entry
//! errors and validation are display concerns only. The client never gets
//! an elevated shell or a generic registry setter.
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[cfg(windows)]
#[path = "windows_env/native.rs"]
mod native;

pub type WindowsPathAuthorization = Arc<dyn Fn(&[String], &str) -> Result<()> + Send + Sync>;

#[derive(Default)]
pub(super) struct WindowsEnvironment {
    pub(super) commit: Option<WindowsPathAuthorization>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Update {
    paths: Vec<String>,
    expected_path: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    path: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    path: String,
    raw: String,
    error: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Listing {
    raw_path: String,
    list: Vec<Entry>,
}

fn unsupported() -> Error {
    Error::new("platform", "Windows machine PATH is unavailable")
}

#[cfg(any(test, windows))]
fn listing(raw_path: String, mut display: impl FnMut(&str) -> (String, bool)) -> Listing {
    let list = raw_path
        .split(';')
        .map(|path| {
            let (raw, error) = display(path);
            Entry {
                path: path.to_owned(),
                raw,
                error,
            }
        })
        .collect();
    Listing { raw_path, list }
}

#[cfg(any(test, windows))]
fn expand(value: &str, variable: impl Fn(&str) -> Option<String>) -> String {
    // Match only the two tokens in Tool.win/path.ts. A substitution is not
    // recursively evaluated in the same pass, and unknown names survive.
    let replace = |text: &str, prefix: &str, paired: bool| {
        let mut out = String::with_capacity(text.len());
        let mut cursor = 0;
        while let Some(ch) = text[cursor..].chars().next() {
            let rest = &text[cursor..];
            if rest
                .get(..prefix.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
            {
                let start = cursor + prefix.len();
                let len = text.as_bytes()[start..]
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                    .count();
                if len > 0 && (!paired || text.as_bytes().get(start + len) == Some(&b'%')) {
                    let end = start + len + usize::from(paired);
                    let value = variable(&text[start..start + len].to_ascii_lowercase());
                    out.push_str(value.as_deref().unwrap_or(&text[cursor..end]));
                    cursor = end;
                    continue;
                }
            }
            cursor += ch.len_utf8();
            out.push(ch);
        }
        out
    };
    replace(&replace(value, "%", true), "$env:", false)
}

impl WindowsEnvironment {
    pub(super) fn update(&self, input: Update) -> Result<bool> {
        let commit = self.commit.as_ref().ok_or_else(unsupported)?;
        if input.paths.iter().any(|entry| entry.contains('\0'))
            || input.expected_path.contains('\0')
        {
            return Err(Error::new("argument", "Invalid Windows PATH"));
        }
        commit(&input.paths, &input.expected_path)?;
        // Best-effort post-commit notification. No environment values, user
        // input, elevated work, cache reload or retry in the notifying process.
        #[cfg(all(windows, not(test)))]
        flyenv_platform::windows_environment::notify();
        Ok(true)
    }
}

pub(super) fn list() -> Result<Listing> {
    #[cfg(windows)]
    return native::list();
    #[cfg(not(windows))]
    Err(unsupported())
}

pub(super) fn check(input: Selection) -> Result<String> {
    #[cfg(windows)]
    return native::check(&input.path);
    #[cfg(not(windows))]
    {
        let _ = input.path;
        Err(unsupported())
    }
}

pub(super) fn open(input: Selection) -> Result<bool> {
    #[cfg(windows)]
    return native::open(&input.path);
    #[cfg(not(windows))]
    {
        let _ = input.path;
        Err(unsupported())
    }
}

pub(super) fn properties() -> Result<bool> {
    #[cfg(windows)]
    return native::properties();
    #[cfg(not(windows))]
    Err(unsupported())
}

#[cfg(test)]
#[path = "windows_env/tests.rs"]
mod tests;
