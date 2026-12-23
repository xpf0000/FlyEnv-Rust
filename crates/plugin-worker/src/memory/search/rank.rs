//! c39c72d core/search.ts rankMetadata. Score each term only once, using
//! its strongest matching field, and never read the body or the source.
use super::Snapshot;
use chrono::{DateTime, Utc};
use regex::Regex;
use serde_json::Value;
use std::{collections::HashSet, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

fn normalize(text: &str) -> String {
    text.nfkc().collect::<String>().to_lowercase()
}

fn strings(v: &Value) -> impl Iterator<Item = &str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn stop(word: &str) -> bool {
    matches!(
        word,
        "a" | "an"
            | "the"
            | "is"
            | "are"
            | "was"
            | "were"
            | "to"
            | "of"
            | "in"
            | "on"
            | "for"
            | "and"
            | "or"
            | "we"
            | "our"
            | "i"
            | "it"
            | "what"
            | "how"
            | "why"
            | "did"
            | "do"
            | "does"
            | "which"
            | "when"
            | "with"
            | "should"
    )
}

// JS token.length and token.slice count UTF-16 units, including for Han
// extensions outside the BMP. Preserve the overlapping pairs exactly.
fn terms(text: &str, mut emit: impl FnMut(&[u16])) {
    static TOKEN: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(r"[\p{sc=Han}]+|[\p{L}\p{N}]+(?:[-_./#:+][\p{L}\p{N}]+)*").ok()
    });
    static HAN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\p{sc=Han}+$").ok());
    let mut units = Vec::new();
    let (Some(pattern), Some(han)) = (TOKEN.as_ref(), HAN.as_ref()) else {
        return;
    };
    for token in pattern.find_iter(text) {
        let word = token.as_str();
        if stop(word) {
            continue;
        }
        units.clear();
        units.extend(word.encode_utf16());
        emit(&units);
        if units.len() > 2 && han.is_match(word) {
            for pair in units.windows(2) {
                emit(pair)
            }
        }
    }
}

#[derive(Default)]
struct Query {
    exact: HashSet<Vec<u16>>,
    han: HashSet<Vec<u16>>,
    phrases: HashSet<String>,
}

impl Query {
    fn new(queries: &Value) -> Self {
        static HAN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\p{sc=Han}").ok());
        let mut query = Self::default();
        for value in strings(queries) {
            terms(&normalize(value), |units| {
                let token = String::from_utf16_lossy(units);
                if !HAN.as_ref().is_some_and(|pattern| pattern.is_match(&token)) {
                    query.exact.insert(units.to_vec());
                } else if units.len() <= 2 {
                    query.han.insert(units.to_vec());
                } else {
                    query.phrases.insert(token);
                }
            });
        }
        query
    }
    fn collect(&self, field: &str, hits: &mut HashSet<Vec<u16>>) {
        let field = normalize(field);
        if !self.exact.is_empty() {
            terms(&field, |term| {
                if self.exact.contains(term) {
                    hits.insert(term.to_vec());
                }
            });
        }
        if !self.han.is_empty() {
            let units: Vec<u16> = field.encode_utf16().collect();
            for term in units.windows(1).chain(units.windows(2)) {
                if self.han.contains(term) {
                    hits.insert(term.to_vec());
                }
            }
        }
        for phrase in &self.phrases {
            if field.contains(phrase) {
                hits.insert(phrase.encode_utf16().collect());
            }
        }
    }
    fn score(&self, row: &Value) -> Option<usize> {
        let mut hits = HashSet::new();
        for field in ["title", "topic"] {
            self.collect(string(row, field), &mut hits);
        }
        for tag in strings(&row["tags"]) {
            self.collect(tag, &mut hits)
        }
        let primary = hits.len();
        self.collect(string(row, "summary"), &mut hits);
        (!hits.is_empty()).then_some(primary * 7 + hits.len() * 3)
    }
}

fn string<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

pub(super) struct Hit<'a> {
    record: &'a Value,
    expired: bool,
    score: usize,
}
impl Hit<'_> {
    pub(super) fn value(&self) -> Value {
        let mut value = self.record.clone();
        if self.expired {
            value["expired"] = Value::Bool(true);
        }
        value
    }
}

pub(super) fn rank<'a>(snapshots: &'a [Snapshot], input: &Value, as_of: i64) -> Vec<Hit<'a>> {
    let query = strings(&input["queries"])
        .next()
        .map(|_| Query::new(&input["queries"]));
    let status = input["status"].as_str().unwrap_or("active");
    let topic = input["topic"].as_str().map(normalize);
    let tags: Vec<String> = strings(&input["tags"]).map(normalize).collect();
    let mut hits = Vec::new();
    for row in snapshots.iter().flat_map(|snapshot| &snapshot.records) {
        if (input["scope"] == "global" && row["scope"] != "global")
            || (input["scope"] == "project"
                && row["scope"] == "global"
                && input["include_global"] != true)
            || row["status"] != status
            || (input.get("type").is_some() && input["type"] != row["type"])
            || topic
                .as_ref()
                .is_some_and(|t| *t != normalize(string(row, "topic")))
        {
            continue;
        }
        if !tags.is_empty() {
            let actual: Vec<String> = strings(&row["tags"]).map(normalize).collect();
            if !tags.iter().all(|t| actual.contains(t)) {
                continue;
            }
        }
        let expired = row["expires_at"]
            .as_str()
            .and_then(|s| s.trim().parse::<DateTime<Utc>>().ok())
            .is_some_and(|date| date.timestamp_millis() <= as_of);
        if expired && input["include_expired"] != true {
            continue;
        }
        let score = if let Some(query) = &query {
            let Some(score) = query.score(row) else {
                continue;
            };
            score
        } else {
            usize::from(row["pinned"] == true)
        };
        hits.push(Hit {
            record: row,
            expired,
            score,
        });
    }
    // Stored times are canonical UTC milliseconds, IDs lowercase UUIDs.
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| string(b.record, "updated_at").cmp(string(a.record, "updated_at")))
            .then_with(|| string(a.record, "id").cmp(string(b.record, "id")))
    });
    hits
}
