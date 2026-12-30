//! Tool.win/path.ts and util/PATH.win.ts, c39c72df. These keys are used
//! exclusively for comparisons. Never write a normalized key to the registry.
use flyenv_shared::{Error, Result};
use std::collections::HashSet;

pub(super) fn plain(path: &str) -> String {
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(path).to_owned()
    }
}

pub(super) fn identity(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let lower = plain(value).replace('/', "\\").to_lowercase();
    let bytes = lower.as_bytes();
    let (mut root, body) = if let Some(unc) = lower.strip_prefix(r"\\")
        && !unc.starts_with('\\')
        && let Some((server, tail)) = unc.split_once('\\')
        && !tail.trim_start_matches('\\').is_empty()
    {
        let (share, rest) = tail
            .trim_start_matches('\\')
            .split_once('\\')
            .unwrap_or((tail.trim_start_matches('\\'), ""));
        (format!(r"\\{server}\{share}\"), rest)
    } else if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let size = if bytes.get(2) == Some(&b'\\') { 3 } else { 2 };
        (lower[..size].to_owned(), &lower[size..])
    } else if lower.starts_with('\\') {
        ("\\".to_string(), lower.as_str())
    } else {
        (String::new(), lower.as_str())
    };
    let mut parts = Vec::new();
    for part in body.split('\\') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if root.ends_with('\\') => {}
            _ => parts.push(part),
        }
    }
    if parts.is_empty() && !root.ends_with('\\') {
        root.push('.')
    }
    root.push_str(&parts.join("\\"));
    root
}

pub(super) fn prefer(entries: Vec<String>, priority: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut next: Vec<_> = priority
        .into_iter()
        .filter(|value| seen.insert(identity(value)))
        .collect();
    next.extend(
        entries
            .into_iter()
            .filter(|value| !seen.contains(&identity(value))),
    );
    next
}

pub(super) fn absolute(key: &str) -> bool {
    key.starts_with(r"\\")
        || (key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && key.as_bytes().get(1..3) == Some(b":\\"))
}

// Resolve the pair together when both exist. An escaped junction is never
// silently removed just because the spelling starts with the managed path.
pub(super) fn managed(entry: &str, root: &str, resolve: impl Fn(&str) -> Option<String>) -> bool {
    let (mut value, mut base) = (identity(entry), identity(root));
    if !absolute(&value) || !absolute(&base) {
        return false;
    }
    if let (Some(actual), Some(parent)) = (resolve(entry), resolve(root)) {
        value = identity(&actual);
        base = identity(&parent);
    }
    value == base
        || value
            .strip_prefix(&base)
            .is_some_and(|tail| tail.starts_with('\\'))
}

#[derive(Clone, Debug)]
pub(super) struct Link {
    pub name: String,
    pub root: String,
    pub resolved: Option<String>,
}

impl Link {
    pub fn matches(&self, expected: &str) -> bool {
        self.resolved
            .as_ref()
            .is_some_and(|target| identity(target) == identity(expected))
    }
}

pub(super) fn order(links: &mut [Link]) {
    links.sort_by_cached_key(|link| (link.name.to_lowercase(), link.name.clone()))
}

pub(super) fn priorities(links: &[Link], exists: impl Fn(&str) -> bool) -> Vec<String> {
    let mut entries = vec![];
    for link in links.iter().filter(|link| link.resolved.is_some()) {
        let root = &link.root;
        for folder in ["bin", "sbin"] {
            let item = format!(r"{root}\{folder}");
            if exists(&item) {
                entries.push(item)
            }
        }
        if exists(&format!(r"{root}\python.exe")) && exists(&format!(r"{root}\Scripts\pip.exe")) {
            entries.push(format!(r"{root}\Scripts"));
        }
        entries.push(root.clone());
    }
    entries
}

// Only managed rebuilds and addPath can retry a single, explicit conflict.
// A successful reply, cancellation, timeout or transport failure is terminal.
pub(super) fn rebuild(
    mut snapshot: impl FnMut() -> Result<String>,
    mut plan: impl FnMut(&str) -> Result<Vec<String>>,
    mut commit: impl FnMut(&[String], &str) -> Result<()>,
    skip_identical: bool,
) -> Result<bool> {
    for attempt in 0..2 {
        let raw = snapshot()?;
        let entries = plan(&raw)?;
        if skip_identical && entries.iter().map(String::as_str).eq(raw.split(';')) {
            return Ok(false);
        }
        match commit(&entries, &raw) {
            Ok(()) => return Ok(true),
            Err(e)
                if attempt == 0
                    && (e.code == "system_path_changed" || e.message == "system_path_changed") => {}
            Err(e) => return Err(e),
        }
    }
    Err(Error::new("system_path_changed", "system_path_changed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority_moves_only_matching_entries_and_preserves_unc_empty_and_legacy_values() {
        let old = r";C:\java\bin;;C:\Java\bin\;c:\JAVAC;A;A;..\rel;\\HOST\share\;"
            .split(';')
            .map(String::from)
            .collect();
        let next = prefer(
            old,
            vec![
                "C:/JAVA/./bin".into(),
                r"C:\java\bin".into(),
                r"\\host\share".into(),
            ],
        );
        assert_eq!(
            next.join(";"),
            r"C:/JAVA/./bin;\\host\share;;;c:\JAVAC;A;A;..\rel;"
        );
        assert_eq!(identity(r"\\?\UNC\x\y\z"), identity(r"\\X\y\z\"));
        assert_ne!(identity(r"x:"), identity(r"x:\"));
        assert!(managed(r"C:\JaVa\bin", r"c:\java", |_| None));
        assert!(!managed(r"C:\javac", r"c:\java", |_| None));
        assert!(!managed(r"C:\java\..\mine", r"C:\java", |_| None));
        assert!(!managed("java", r"c:\java", |_| None));
        assert!(!managed(r"C:\java\bin", r"c:\java", |path| Some(
            if path.ends_with("bin") {
                r"C:\mine".to_owned()
            } else {
                path.into()
            }
        )));
    }

    #[test]
    fn junctions_sort_before_promotion_and_unresolved_roots_are_skipped() {
        let make = |s: &str| Link {
            name: s.into(),
            root: format!(r"C:\env\{s}"),
            resolved: Some(format!(r"D:\Apps\{s}")),
        };
        let mut links = vec![make("python"), make("Java"), make("MISSING")];
        links[2].resolved = None;
        order(&mut links);
        assert!(links[0].matches(r"d:/apps/java"));
        assert!(!links[1].matches(r"d:/apps/MISSING"));
        let result = priorities(&links, |path| {
            path.contains("python") || path.ends_with(r"\bin")
        });
        assert_eq!(
            result.join(";"),
            r"C:\env\Java\bin;C:\env\Java;C:\env\python\bin;C:\env\python\sbin;C:\env\python\Scripts;C:\env\python"
        );
    }

    #[test]
    fn managed_path_rebuilds_only_on_an_explicit_first_conflict() {
        for reason in ["ok", "system_path_changed", "helperUncertain", "other"] {
            let mut attempts = 0;
            let mut requested = vec![];
            let result = rebuild(
                || {
                    attempts += 1;
                    Ok(format!("{attempts};user;"))
                },
                |raw| {
                    Ok(prefer(
                        raw.split(';').map(String::from).collect(),
                        vec!["managed".into()],
                    ))
                },
                |entries, snapshot| {
                    requested.push(snapshot.to_owned());
                    assert_eq!(entries.join(";"), format!("managed;{snapshot}"));
                    if reason == "ok" {
                        Ok(())
                    } else {
                        Err(Error::new(reason, reason))
                    }
                },
                false,
            );
            assert_eq!(
                attempts,
                if reason == "system_path_changed" {
                    2
                } else {
                    1
                }
            );
            assert_eq!(attempts, requested.len());
            assert_eq!(result.is_ok(), reason == "ok");
        }
        assert!(
            !rebuild(
                || Ok("a;;b".into()),
                |raw| Ok(raw.split(';').map(String::from).collect()),
                |_, _| panic!("no-op"),
                true
            )
            .unwrap()
        );
    }
}
