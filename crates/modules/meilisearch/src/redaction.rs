//! Project private TOML into editable text. A placeholder only restores the same
//! field in the revision that produced it. Comments never become TOML values.
use crate::settings;
use flyenv_shared::{Error, Result};
use std::{collections::BTreeMap, ops::Range};
use toml_edit::ImDocument;

const FIELD: &str = "<keep-existing-private-field>";
const COMMENT: &str = "# [private Meilisearch comment ";

enum Token<'a> {
    Value(&'a str, Option<&'a str>),
    Comment,
}

// The parser supplies exact key/value ranges, including quoted or multiline
// strings. Only a # outside both ranges starts a TOML comment.
fn rewrite(
    input: &str,
    mut edit: impl FnMut(Token<'_>, &str) -> Result<Option<String>>,
) -> Result<String> {
    let doc = ImDocument::parse(input).map_err(|_| settings::invalid())?;
    let mut result = String::with_capacity(input.len());
    let mut offset = 0;
    fn copy_gap(
        input: &str,
        range: Range<usize>,
        result: &mut String,
        edit: &mut impl FnMut(Token<'_>, &str) -> Result<Option<String>>,
    ) -> Result<()> {
        for line in input[range].split_inclusive('\n') {
            let content = line.trim_end_matches(['\r', '\n']);
            if let Some(start) = content.find('#') {
                let comment = &content[start..];
                result.push_str(&content[..start]);
                result.push_str(edit(Token::Comment, comment)?.as_deref().unwrap_or(comment));
                result.push_str(&line[content.len()..]);
            } else {
                result.push_str(line);
            }
        }
        Ok(())
    }
    // Gaps
    // before keys include prefix comments, gaps after values include suffixes.
    let mut tokens = vec![];
    for (name, item) in doc.as_table().iter() {
        let (key, _) = doc
            .as_table()
            .get_key_value(name)
            .ok_or_else(settings::invalid)?;
        let key = key.span().ok_or_else(settings::invalid)?;
        let value = item.as_value().ok_or_else(settings::invalid)?;
        if value.is_array() || value.is_inline_table() {
            return Err(settings::invalid());
        }
        let span = value.span().ok_or_else(settings::invalid)?;
        tokens.push((key, None));
        tokens.push((span, Some(Token::Value(name, value.as_str()))));
    }
    tokens.sort_by_key(|(span, _)| span.start);
    for (span, token) in tokens {
        copy_gap(input, offset..span.start, &mut result, &mut edit)?;
        let raw = &input[span.clone()];
        match token {
            Some(token) => result.push_str(&edit(token, raw)?.unwrap_or_else(|| raw.to_owned())),
            None => result.push_str(raw),
        }
        offset = span.end;
    }
    copy_gap(input, offset..input.len(), &mut result, &mut edit)?;
    Ok(result)
}

pub(super) struct Projection {
    pub text: String,
    fields: BTreeMap<String, String>,
    comments: BTreeMap<String, String>,
}

impl Projection {
    pub fn new(input: &str) -> Result<Self> {
        let parsed = settings::document(input)?;
        let secret = settings::key(&parsed)?.filter(|s| !s.is_empty());
        let mut fields = BTreeMap::new();
        let mut comments = BTreeMap::new();
        let text = rewrite(input, |part, raw| match part {
            Token::Value(name, value)
                if name == "master_key"
                    || secret.is_some_and(|s| {
                        raw.contains(s) || value.is_some_and(|v| v.contains(s))
                    }) =>
            {
                fields.insert(name.to_owned(), raw.to_owned());
                let marker = if name == "master_key" {
                    settings::MASK
                } else {
                    FIELD
                };
                Ok(Some(format!("\"{marker}\"")))
            }
            Token::Comment
                if secret.is_some_and(|s| raw.contains(s))
                    || (raw
                        .trim_start_matches('#')
                        .trim_start()
                        .starts_with("master_key")
                        && raw.contains('=')
                        && raw.trim() != "# master_key = \"YOUR_MASTER_KEY_VALUE\"") =>
            {
                let marker = format!("{COMMENT}{}]", comments.len() + 1);
                comments.insert(marker.clone(), raw.to_owned());
                Ok(Some(marker))
            }
            _ => Ok(None),
        })?;
        Ok(Self {
            text,
            fields,
            comments,
        })
    }

    pub fn restore(&self, draft: &str) -> Result<String> {
        let unknown = || {
            Error::new(
                "config",
                "Replace the edited private placeholder with an explicit value",
            )
        };
        rewrite(draft, |token, raw| match token {
            Token::Value(name, Some(value))
                if value.contains(settings::MASK) || value.contains(FIELD) =>
            {
                let expected = if name == "master_key" {
                    settings::MASK
                } else {
                    FIELD
                };
                if value != expected {
                    return Err(unknown());
                }
                Ok(Some(self.fields.get(name).ok_or_else(unknown)?.clone()))
            }
            Token::Comment if raw.starts_with(COMMENT) => {
                Ok(Some(self.comments.get(raw).ok_or_else(unknown)?.clone()))
            }
            _ => Ok(None),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_repeated_secrets_in_their_own_fields_and_comments() {
        let input = "# master_key = 'previous'\nmaster_key = 'private#token'\ndb_path = 'data/private#token' # private#token\n# private#token\n";
        let public = Projection::new(input).unwrap();
        assert!(!public.text.contains("private#token"));
        assert!(!public.text.contains("previous"));
        assert_eq!(public.restore(&public.text).unwrap(), input);
        assert!(
            public
                .restore(&public.text.replace("db_path", "dump_dir"))
                .is_err()
        );
        let overridden = public
            .text
            .replace(FIELD, "different")
            .replace(settings::MASK, "fresh");
        let restored = public.restore(&overridden).unwrap();
        let doc = settings::document(&restored).unwrap();
        assert_eq!(doc["db_path"].as_str(), Some("different"));
        assert_eq!(doc["master_key"].as_str(), Some("fresh"));
    }
}
