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

fn maven(output: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in output.lines() {
        let content = line.trim_start_matches([' ', '\t', '>', '*', '+']);
        let markers = &line[..line.len() - content.len()];
        for (index, token) in content.split_ascii_whitespace().enumerate() {
            let local = index == 0 && markers.contains('+');
            if !version_token(token) && !(local && identifier_token(token)) {
                break;
            }
            rows.push(Row {
                identifier: token.into(),
                version: token.into(),
                vendor: None,
                installed: local || index == 0 && markers.contains('*'),
                local,
                current: index == 0 && markers.contains('>'),
            });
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
        Candidate::Maven => maven(text),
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
        let rows = maven("> * 4.0.0-rc-5    3.9.8    3.8.3\n   4.0.0-rc-12    3.9.9\n");
        assert_eq!(rows[0].identifier, "4.0.0-rc-12");
        assert_eq!(rows[1].identifier, "4.0.0-rc-5");
        assert!(rows[1].current && rows[1].installed);
        assert!(!rows[3].current && !rows[3].installed);
    }
}
