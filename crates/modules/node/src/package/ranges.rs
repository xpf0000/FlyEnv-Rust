//! npm-check-updates 18.3.1 semantics for registry declarations. Evaluate each
//! declaration separately even when production and development share a name.
use semver::Version;
use serde_json::Value;
use std::cmp::Reverse;

pub(super) fn preferred<'a>(declarations: impl Iterator<Item = &'a str>) -> String {
    // getPreferredWildcard uses a stable sort of the groups in discovery order.
    let mut groups = [
        ("^", 0usize, usize::MAX),
        ("~", 0, usize::MAX),
        (".*", 0, usize::MAX),
        (".x", 0, usize::MAX),
    ];
    for (i, declaration) in declarations.enumerate() {
        if let Some((_, count, first)) = groups.iter_mut().find(|(s, ..)| declaration.contains(*s))
        {
            *count += 1;
            *first = i.min(*first);
        }
    }
    groups
        .into_iter()
        .max_by_key(|&(_, count, first)| (count, Reverse(first)))
        .filter(|&(_, count, _)| count > 0)
        .map_or("^", |group| group.0)
        .to_owned()
}

// A registry lookup is always a single package, possibly scoped. Never turn a
// file, Git URL, workspace path, or an arbitrary alias into a registry path.
fn valid_name(name: &str) -> bool {
    fn part(s: &str) -> bool {
        !s.is_empty()
            && !matches!(s, "." | "..")
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.~".contains(&c))
    }
    name.len() <= 214
        && match name.strip_prefix('@') {
            Some(scoped) => scoped
                .split_once('/')
                .is_some_and(|(scope, pkg)| part(scope) && part(pkg)),
            None => part(name),
        }
}

struct Comparator<'a> {
    operator: &'a str,
    prefix: &'a str,
    base: Version,
    digits: usize,
    wild: &'a str,
}

fn checked_version(text: &str) -> Option<Version> {
    if text.len() > 256 {
        return None;
    }
    let version = Version::parse(text).ok()?;
    // node-semver accepts integer components up to Number.MAX_SAFE_INTEGER.
    [version.major, version.minor, version.patch]
        .into_iter()
        .all(|n| n < 1 << 53)
        .then_some(version)
}

impl<'a> Comparator<'a> {
    fn parse(operator: &'a str, value: &'a str) -> Option<Self> {
        if value.len() > 256 {
            return None;
        }
        let prefix = if value.starts_with('v') && operator.len() <= 1 {
            "v"
        } else {
            ""
        };
        let value = value.strip_prefix('v').unwrap_or(value);
        let core = value.split(['+', '-']).next()?;
        let mut numeric = core;
        while let Some((head, "x" | "*" | "X")) = numeric.rsplit_once('.') {
            numeric = head;
        }
        let digits = numeric.split('.').count();
        if core.split('.').count() > 3 || (digits < 3 && value != core) {
            return None;
        }
        // semver-utils drops trailing uppercase placeholders when rendering.
        let wild = core[numeric.len()..].split(".X").next()?;
        let base = if digits == 3 {
            checked_version(value)?
        } else {
            checked_version(&format!("{numeric}{}", ".0".repeat(3 - digits)))?
        };
        Some(Self {
            operator,
            prefix,
            base,
            digits,
            wild,
        })
    }

    fn parts(&self) -> usize {
        self.digits
            + self.wild.len() / 2
            + usize::from(!self.base.pre.is_empty())
            + usize::from(!self.base.build.is_empty())
    }

    fn upgradeable(&self, latest: &Version) -> bool {
        // Ignore the operator when checking whether the written numbers are
        // stale, except that a strict upper bound excludes its own value.
        if self.operator == "<" {
            return !latest.cmp_precedence(&self.base).is_lt();
        }
        match self.digits {
            1 => latest.major > self.base.major,
            2 => (latest.major, latest.minor) > (self.base.major, self.base.minor),
            _ => latest.cmp_precedence(&self.base).is_gt(),
        }
    }
}

struct Declaration<'a> {
    alias: Option<&'a str>,
    first: Comparator<'a>,
    shortest: Option<Comparator<'a>>,
    mixed: bool,
}
impl Declaration<'_> {
    fn render(&self, latest: &Version, wildcard: &str) -> String {
        let shape = self.shortest.as_ref().unwrap_or(&self.first);
        let version = match shape.digits {
            1 => latest.major.to_string(),
            2 => format!("{}.{}", latest.major, latest.minor),
            _ => latest.to_string(),
        };
        let operator =
            if shape.wild.is_empty() && (self.mixed || matches!(shape.operator, "<" | "<=")) {
                match wildcard {
                    ".*" | ".x" => return format!("{}{wildcard}", latest.major),
                    "~" => "~",
                    _ => "^",
                }
            } else if shape.operator == ">" {
                ">="
            } else {
                shape.operator
            };
        format!("{operator}{}{version}{}", shape.prefix, shape.wild)
    }
}

fn parse(declaration: &str) -> Option<Declaration<'_>> {
    let (alias, range) = match declaration.strip_prefix("npm:") {
        Some(value) => {
            let (name, spec) = value.rsplit_once('@')?;
            if !valid_name(name) {
                return None;
            }
            (Some(name), spec)
        }
        None => (None, declaration),
    };
    let mut first: Option<Comparator<'_>> = None;
    let mut shortest: Option<Comparator<'_>> = None;
    let mut mixed = false;
    for branch in range.split("||") {
        let mut tokens = branch.split_ascii_whitespace();
        let mut word = tokens.next()?;
        let mut initial = true;
        let mut interval = false;
        loop {
            let operator = [">=", "<=", "~>", "^", "~", ">", "<", "="]
                .into_iter()
                .find(|s| word.starts_with(s))
                .unwrap_or("");
            let mut value = &word[operator.len()..];
            if value.is_empty() {
                value = tokens.next()?;
            }
            if interval && !operator.is_empty() {
                return None;
            }
            let item = Comparator::parse(operator, value)?;
            if let Some(current) = &first {
                mixed |= current.operator != item.operator;
                if item.parts() < shortest.as_ref().unwrap_or(current).parts() {
                    shortest = Some(item);
                }
            } else {
                first = Some(item);
            }
            let Some(next) = tokens.next() else { break };
            if interval {
                return None;
            }
            interval = next == "-";
            if interval && (!initial || !operator.is_empty()) {
                return None;
            }
            initial = false;
            word = if interval { tokens.next()? } else { next };
        }
    }
    Some(Declaration {
        alias,
        first: first?,
        shortest,
        mixed,
    })
}

pub(super) fn target(name: &str, declaration: &str) -> Option<String> {
    let actual = parse(declaration)?.alias.unwrap_or(name);
    valid_name(actual).then(|| actual.to_owned())
}

fn latest(metadata: &Value, current: &Version) -> Option<Version> {
    let versions = metadata.get("versions").and_then(Value::as_object);
    let candidate = |key: &str| {
        if let Some(versions) = versions {
            let entry = versions.get(key)?;
            if !entry.is_object() && !entry.is_null() {
                return None;
            }
            if let Some(version) = entry.get("version")
                && version != key
            {
                return None;
            }
        }
        let version = checked_version(key.strip_prefix('v').unwrap_or(key))?;
        (!current.pre.is_empty() || version.pre.is_empty()).then_some(version)
    };
    metadata
        .get("dist-tags")
        .and_then(|tags| tags.get("latest"))
        .and_then(Value::as_str)
        .and_then(candidate)
        .or_else(|| {
            versions?
                .keys()
                .filter_map(|key| candidate(key))
                .max_by(Version::cmp_precedence)
        })
}

pub(super) fn suggestion(declaration: &str, metadata: &Value, wildcard: &str) -> Option<String> {
    let range = parse(declaration)?;
    let latest = latest(metadata, &range.first.base)?;
    if !range.first.upgradeable(&latest) {
        return None;
    }
    let version = range.render(&latest, wildcard);
    Some(match range.alias {
        Some(name) => format!("npm:{name}@{version}"),
        None => version,
    })
}

#[cfg(test)]
mod tests;
