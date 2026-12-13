use crate::Candidate;
use flyenv_platform::discovery::version_components;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
pub struct Row {
    pub(super) identifier: String,
    version: String,
    vendor: Option<String>,
    pub(super) installed: bool,
    local: bool,
    current: bool,
}

pub(super) fn identifier_token(value: &str) -> bool {
    value.len() <= 75
        && value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'+' | b'-'))
}

fn version_token(value: &str) -> bool {
    value.as_bytes().first().is_some_and(u8::is_ascii_digit) && identifier_token(value)
}

fn java(output: &str) -> Vec<Row> {
    let mut vendor = "";
    let mut rows = Vec::new();
    for line in output.lines() {
        let fields = line.split('|').map(str::trim).collect::<Vec<_>>();
        let (name, markers, version, status, identifier) = match fields.as_slice() {
            [name, markers, version, identifier] => (*name, *markers, *version, "", *identifier),
            [name, markers, version, _, status, identifier] => {
                (*name, *markers, *version, *status, *identifier)
            }
            _ => continue,
        };
        let local = markers.contains('+') || status.eq_ignore_ascii_case("local");
        if !identifier_token(identifier) || (!local && !version_token(version)) {
            continue;
        }
        if !name.is_empty() {
            vendor = name;
        }
        rows.push(Row {
            identifier: identifier.to_owned(),
            version: version.to_owned(),
            vendor: (!vendor.is_empty()).then(|| vendor.to_owned()),
            installed: local || markers.contains('*') || status.eq_ignore_ascii_case("installed"),
            local,
            current: markers.contains('>'),
        });
    }
    rows
}

fn versions(output: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in output.lines() {
        if line.contains("===") || line.contains("---") || line.contains("local version") {
            continue;
        }
        // SDKMAN prints a grid, not one version per line. A marker applies only to
        // the next cell, whether it is separated by spaces or joined to the token.
        let mut rest = line.trim_start();
        while !rest.is_empty() {
            let content = rest.trim_start_matches([' ', '\t', '>', '*', '+']);
            let markers = &rest[..rest.len() - content.len()];
            let Some(token) = content.split_ascii_whitespace().next() else {
                break;
            };
            let local = markers.contains('+');
            if !version_token(token) && !(local && identifier_token(token)) {
                break;
            }
            rows.push(Row {
                identifier: token.into(),
                version: token.into(),
                vendor: None,
                installed: local || markers.contains('*'),
                local,
                current: markers.contains('>'),
            });
            rest = content[token.len()..].trim_start();
        }
    }
    rows.sort_by_cached_key(|row| {
        let (version, suffix) = row.version.split_once('-').unwrap_or((&row.version, ""));
        let number = suffix
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .parse::<u32>()
            .ok();
        std::cmp::Reverse((version_components(version), suffix.is_empty(), number))
    });
    rows
}

pub(crate) fn parse(candidate: Candidate, text: &str) -> Vec<Row> {
    let mut rows = match candidate {
        Candidate::Java => java(text),
        Candidate::Maven | Candidate::Gradle => versions(text),
    };
    let mut seen = BTreeSet::new();
    rows.retain(|r| seen.insert(r.identifier.clone()));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modern_and_legacy_java_rows_inherit_vendor_and_preserve_local_identity() {
        let rows = java(
            "Corretto | | 21.0.2 | 21.0.2-amzn\n\
                        | > + | 8.0.472 | 8.0.472-amzn\n\
                        Temurin | > | 17.0.10 | tem | installed | 17.0.10-tem\n",
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].vendor.as_deref(), Some("Corretto"));
        assert!(rows[1].current && rows[1].installed && rows[1].local);
        assert!(rows[2].current && rows[2].installed && !rows[2].local);
    }

    #[test]
    fn maven_markers_belong_only_to_the_first_cell() {
        let rows = parse(
            Candidate::Maven,
            "> * 4.0.0-rc-5    3.9.8    3.8.3\n   4.0.0-rc-12    3.9.9\n",
        );
        assert_eq!(rows[0].identifier, "4.0.0-rc-12");
        assert_eq!(rows[1].identifier, "4.0.0-rc-5");
        assert!(rows[1].current && rows[1].installed);
        assert!(!rows[3].current && !rows[3].installed);
    }

    #[test]
    fn gradle_columns_keep_markers_with_the_exact_candidate() {
        let rows = parse(
            Candidate::Gradle,
            "Available Gradle Versions\n================\n  7.6    > * 8.14.3   *8.14.30\n\
             8.14  9.0.0-rc-2  9.0.0\r\n  + local-dev  8.14.3\n\
             + - local version\n  9.0;false   9.9\n",
        );
        assert_eq!(Candidate::Gradle.name(), "gradle");
        assert_eq!(
            rows.iter()
                .map(|r| r.identifier.as_str())
                .collect::<Vec<_>>(),
            [
                "9.0.0",
                "9.0.0-rc-2",
                "8.14.30",
                "8.14.3",
                "8.14",
                "7.6",
                "local-dev"
            ]
        );
        assert!(
            rows.iter()
                .all(|r| r.vendor.is_none() && r.version == r.identifier)
        );
        assert!(rows[2].installed && !rows[2].current);
        assert!(rows[3].installed && rows[3].current);
        assert!(!rows[4].installed && !rows[5].installed);
        assert!(rows[6].local && rows[6].installed);
    }

    #[test]
    fn markers_in_a_later_maven_column_do_not_leak_to_an_adjacent_release() {
        let rows = parse(Candidate::Maven, "3.9.14    >*3.9.11   3.9.1\n");
        assert_eq!(rows.len(), 3);
        assert!(rows[1].installed && rows[1].current);
        assert!(!rows[0].installed && !rows[2].installed);
    }
}
