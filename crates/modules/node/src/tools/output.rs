use super::Tool;
use flyenv_platform::discovery::version_components;
use std::{cmp::Reverse, path::PathBuf};

// Read just the literal directory. The rest of fnm env sets up an interactive
// shell and must never be evaluated by a discovery request.
pub(super) fn fnm_dir(text: &str) -> Option<PathBuf> {
    let mut exports = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("export FNM_DIR="));
    let raw = exports.next()?.trim_end_matches(';');
    let value = raw
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(raw);
    let path = PathBuf::from(value);
    (exports.next().is_none()
        && path.is_absolute()
        && !value
            .chars()
            .any(|c| c.is_control() || matches!(c, '$' | '`' | '\\' | '"')))
    .then_some(path)
}

pub(super) fn plain(text: &[u8]) -> String {
    let text = String::from_utf8_lossy(text);
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.next_if_eq(&'[').is_some() {
            chars.find(|c| ('@'..='~').contains(c));
        } else if !c.is_control() || c.is_ascii_whitespace() {
            out.push(c);
        }
    }
    out
}

fn release(word: &str) -> Option<&str> {
    let word = word.trim_matches(['(', ')', ',']);
    let value = word.strip_prefix('v').unwrap_or(word);
    version_components(value).map(|_| value)
}

pub(super) fn listing(tool: Tool, text: &str) -> (Vec<String>, String) {
    let mut versions = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let Some(mut first) = words.next() else {
            continue;
        };
        if first == "default" && tool == Tool::Nvm {
            // Prefer the final resolved release over a partial alias such as "22.3".
            current = words
                .filter_map(release)
                .next_back()
                .unwrap_or_default()
                .into();
            break;
        }
        if matches!(first, "*" | "->") {
            first = words.next().unwrap_or_default();
        }
        if let Some(release) = release(first) {
            versions.push(release.to_owned());
            if tool == Tool::Fnm && words.any(|s| s.trim_matches(['(', ')', ',']) == "default") {
                current = release.to_owned();
            }
        }
    }
    versions.sort_by_cached_key(|v| Reverse(version_components(v)));
    versions.dedup();
    (versions, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_aliases_and_keeps_resolved_default() {
        let nvm = plain(b"-> v8.1.1\n   \x1b[32mv22.3.4\x1b[0m\n system\ndefault -> 22.3 (-> v22.3.4)\nlts/* -> v24.0.0\n");
        assert_eq!(
            listing(Tool::Nvm, &nvm),
            (vec!["22.3.4".into(), "8.1.1".into()], "22.3.4".into())
        );
        let fnm = " * v20.1.0 default, lts-iron\n * v20.10.0\n * system";
        assert_eq!(
            listing(Tool::Fnm, fnm),
            (vec!["20.10.0".into(), "20.1.0".into()], "20.1.0".into())
        );
        assert_eq!(
            listing(Tool::Nvm, "system\nnode -> stable (-> v22.3.4)")
                .0
                .len(),
            0
        );
    }

    #[test]
    fn fnm_exports_are_data() {
        assert_eq!(
            fnm_dir("export FNM_DIR=\"/tmp/Path Space\";\nfalse"),
            Some("/tmp/Path Space".into())
        );
        assert!(fnm_dir("export FNM_DIR=\"/tmp/$(false)\"").is_none());
        assert!(fnm_dir("export FNM_DIR=relative").is_none());
    }
}
