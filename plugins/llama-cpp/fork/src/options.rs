//! Launch argument and capability parsing from plugins/llamacpp at c39c72d.
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;

pub(crate) struct Token<'a> {
    pub(crate) raw: &'a str,
    pub(crate) value: String,
    pub(crate) quoted: bool,
}

pub(crate) fn tokenize(text: &str) -> Result<Vec<Token<'_>>, String> {
    const MAX_TEXT_BYTES: usize = 64 * 1024;
    if text.len() > MAX_TEXT_BYTES || text.contains('\0') {
        return Err("Invalid startup argument text".into());
    }
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, first)) = chars.next() {
        if first.is_whitespace() {
            continue;
        }
        let mut current = Some((start, first));
        let mut end = text.len();
        let mut value = String::new();
        let mut quote = None;
        let mut quoted = false;
        while let Some((position, c)) = current {
            match quote {
                Some(delimiter) if c == delimiter => quote = None,
                Some('"') if c == '\\' && chars.peek().is_some_and(|(_, next)| *next == '"') => {
                    chars.next();
                    value.push('"');
                }
                Some(_) => value.push(c),
                None if c == '"' || c == '\'' => {
                    quote = Some(c);
                    quoted = true;
                }
                None if c.is_whitespace() => {
                    end = position;
                    break;
                }
                None => value.push(c),
            }
            current = chars.next();
        }
        if quote.is_some() {
            return Err(format!(
                "Unclosed quote at character {}",
                text[..start].encode_utf16().count()
            ));
        }
        if !quoted
            && matches!(
                value.as_str(),
                "|" | "||" | "&&" | ";" | ">" | ">>" | "<" | "<<"
            )
        {
            return Err("Only startup arguments are accepted, not shell operators".into());
        }
        tokens.push(Token {
            raw: &text[start..end],
            value,
            quoted,
        });
    }
    Ok(tokens)
}

pub(crate) fn argument_values(text: &str) -> Result<Vec<String>, String> {
    tokenize(text).map(|tokens| tokens.into_iter().map(|token| token.value).collect())
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
enum Arity {
    Required(u8),
    Optional(&'static str),
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OptionSpec {
    canonical_name: String,
    help_line: String,
    aliases: Vec<String>,
    arity: Arity,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    values: Vec<String>,
    negative: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Capabilities {
    status: &'static str,
    by_alias: BTreeMap<String, OptionSpec>,
    help: String,
}

fn canonical(name: &str) -> &str {
    match name {
        "gpu-layers" => "n-gpu-layers",
        "model-draft" => "spec-draft-model",
        "n-gpu-layers-draft" | "gpu-layers-draft" => "spec-draft-ngl",
        "device-draft" => "spec-draft-device",
        "threads-draft" => "spec-draft-threads",
        "draft-max" => "spec-draft-n-max",
        "draft-min" => "spec-draft-n-min",
        name => name,
    }
}

fn values(value: &str) -> Vec<String> {
    value
        .trim_matches(|c| matches!(c, '[' | ']' | '{' | '}' | '<' | '>'))
        .split([',', '|'])
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn parse_help(help: &str) -> Result<Capabilities, regex::Error> {
    let alias = Regex::new(r"^-{1,2}[A-Za-z][\w-]*")?;
    let placeholder = Regex::new(
        r"^(\[[^\]]+\]|<[^>]+>|\{[^}]+\}|[A-Z][A-Z0-9_-]*|(?:[a-z][a-z0-9_-]*,)+[a-z][a-z0-9_-]*)",
    )?;
    let second = Regex::new(r"^\s+[A-Z][A-Z0-9_-]*\s{2,}")?;
    let allowed = Regex::new(r"(?i)allowed values:\s*([^()]+)")?;
    let bullet = Regex::new(r"(?i)^- ([a-z][a-z0-9_+\-]*):")?;
    let continuation = Regex::new(r"^[a-z0-9_]+(?:,|\s*$)")?;
    let at_margin = help
        .lines()
        .filter(|line| alias.is_match(line.trim_start()))
        .map(|line| line.len() - line.trim_start().len())
        .min();
    let mut by_alias: BTreeMap<String, OptionSpec> = BTreeMap::new();
    let mut previous = Vec::<String>::new();
    let mut continued = false;
    for line in help.lines() {
        let trimmed = line.trim_start();
        let indentation = line.len() - trimmed.len();
        if at_margin != Some(indentation) || !alias.is_match(trimmed) {
            let listed = allowed.captures(line).and_then(|m| m.get(1));
            for key in &previous {
                if let Some(spec) = by_alias.get_mut(key) {
                    spec.help_line.push('\n');
                    spec.help_line.push_str(line);
                    if let Some(m) = &listed {
                        spec.values = values(m.as_str());
                    } else if let Some(m) = bullet.captures(trimmed).and_then(|m| m.get(1)) {
                        spec.values.push(m.as_str().into());
                    } else if continued && continuation.is_match(trimmed) {
                        spec.values.extend(values(trimmed));
                    }
                }
            }
            continued = (listed.is_some() || continued && continuation.is_match(trimmed))
                && line.trim_end().ends_with(',');
            continue;
        }
        let mut remainder = trimmed;
        let mut aliases = Vec::new();
        while let Some(m) = alias.find(remainder) {
            aliases.push(m.as_str().to_owned());
            let rest = &remainder[m.end()..];
            remainder = rest.strip_prefix(',').unwrap_or(rest).trim_start();
        }
        let Some(long) = aliases
            .iter()
            .find(|a| a.starts_with("--"))
            .or(aliases.first())
        else {
            continue;
        };
        let name = long.trim_start_matches('-');
        let name = canonical(name.strip_prefix("no-").unwrap_or(name));
        let value = placeholder.find(remainder).filter(|m| {
            remainder[m.end()..]
                .chars()
                .next()
                .is_none_or(char::is_whitespace)
        });
        let arity = match &value {
            Some(m) if second.is_match(&remainder[m.end()..]) => Arity::Required(2),
            Some(m) if m.as_str().starts_with('[') => Arity::Optional("optional"),
            Some(_) => Arity::Required(1),
            None => Arity::Required(0),
        };
        let values_in_line = allowed.captures(line).and_then(|m| m.get(1));
        let known_values = values_in_line.as_ref().map_or_else(
            || {
                value
                    .filter(|m| !m.as_str().starts_with('<') && m.as_str().contains([',', '|']))
                    .map_or_else(Vec::new, |m| values(m.as_str()))
            },
            |m| values(m.as_str()),
        );
        for spelling in &aliases {
            by_alias.insert(
                spelling.clone(),
                OptionSpec {
                    canonical_name: name.to_owned(),
                    help_line: line.to_owned(),
                    aliases: aliases.clone(),
                    arity,
                    values: known_values.clone(),
                    negative: spelling.starts_with("--no-")
                        || matches!(spelling.as_str(), "-nkvo" | "-nocb" | "-no-kvu"),
                },
            );
        }
        previous = aliases;
        continued = values_in_line.is_some() && line.trim_end().ends_with(',');
    }
    Ok(Capabilities {
        status: if by_alias.contains_key("--model") {
            "known"
        } else {
            "unknown"
        },
        by_alias,
        help: help.to_owned(),
    })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParsedOption {
    pub flag: String,
    pub canonical_name: String,
    pub values: Vec<String>,
    pub negative: bool,
}

impl Capabilities {
    pub(crate) fn known(&self) -> bool {
        self.status == "known"
    }

    pub(crate) fn contains(&self, flag: &str) -> bool {
        self.by_alias.contains_key(flag)
    }

    pub(crate) fn takes_value(&self, flag: &str) -> bool {
        self.by_alias
            .get(flag)
            .is_some_and(|spec| spec.arity != Arity::Required(0))
    }

    pub(crate) fn describes(&self, flag: &str, word: &str) -> bool {
        self.by_alias.get(flag).is_some_and(|spec| {
            spec.help_line
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .any(|value| value == word)
        })
    }

    pub(crate) fn form_argument(
        &self,
        flag: &str,
        value: Option<String>,
    ) -> Result<ParsedOption, String> {
        let spec = self
            .by_alias
            .get(flag)
            .ok_or_else(|| format!("This runtime does not support {flag}"))?;
        let values: Vec<_> = value.into_iter().collect();
        if (matches!(spec.arity, Arity::Required(n) if values.len() != usize::from(n)))
            || !spec.values.is_empty() && values.iter().any(|value| !spec.values.contains(value))
        {
            return Err(format!("Unsupported value for {flag}"));
        }
        Ok(ParsedOption {
            flag: flag.into(),
            canonical_name: spec.canonical_name.clone(),
            values,
            negative: spec.negative,
        })
    }

    pub(crate) fn parse_extra(&self, text: &str) -> Result<Vec<ParsedOption>, String> {
        let tokens = tokenize(text)?;
        let mut pending = tokens.into_iter().peekable();
        let mut options = Vec::new();
        while let Some(token) = pending.next() {
            let (flag, inline) = token
                .value
                .split_once('=')
                .map_or((token.value.as_str(), None), |(key, value)| {
                    (key, Some(value))
                });
            let spec = self
                .by_alias
                .get(flag)
                .ok_or_else(|| format!("Unknown or unverifiable option: {flag}"))?;
            let mut values = Vec::new();
            if let Some(value) = inline {
                if spec.arity == Arity::Required(0) {
                    return Err(format!("Option does not accept a value: {flag}"));
                }
                values.push(value.to_owned());
            }
            match spec.arity {
                Arity::Required(count) => {
                    while values.len() < usize::from(count) {
                        let token = pending.next().filter(|next| {
                            next.quoted
                                || !self
                                    .by_alias
                                    .contains_key(next.value.split('=').next().unwrap_or_default())
                        });
                        let value = token.ok_or_else(|| format!("Missing value for {flag}"))?;
                        values.push(value.value);
                    }
                }
                Arity::Optional(_)
                    if inline.is_none()
                        && pending
                            .peek()
                            .is_some_and(|next| next.quoted || !next.value.starts_with('-')) =>
                {
                    if let Some(next) = pending.next() {
                        values.push(next.value);
                    }
                }
                Arity::Optional(_) => (),
            }
            if !spec.values.is_empty() && values.iter().any(|v| !spec.values.contains(v)) {
                return Err(format!("Unsupported value for {flag}"));
            }
            options.push(ParsedOption {
                flag: flag.to_owned(),
                canonical_name: spec.canonical_name.clone(),
                values,
                negative: spec.negative,
            });
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{error::Error, result::Result as StdResult};

    #[test]
    fn tokenizes_literal_paths_and_json_without_shell_expansion() -> StdResult<(), String> {
        assert_eq!(
            argument_values(r#"--template "/tmp/with space" --opts '{"s":"\"$HOME\""}' ''"#)?,
            [
                "--template",
                "/tmp/with space",
                "--opts",
                r#"{"s":"\"$HOME\""}"#,
                ""
            ],
        );
        assert!(argument_values("x && y").is_err());
        assert!(argument_values("x 'unterminated").is_err());
        assert_eq!(argument_values("'|'")?, ["|"]);
        Ok(())
    }

    #[test]
    fn description_cannot_replace_argument_and_aliases_share_identity()
    -> StdResult<(), Box<dyn Error>> {
        let caps = parse_help(concat!(
            "--model FILE  model\n",
            "-t,    --threads N                      number of CPU threads\n",
            "        (env: LLAMA_ARG_THREADS)\n",
            "--spec-draft-threads, -td, --threads-draft N\n",
            "        number of CPU threads (default: same as\n",
            "        --threads)\n",
            "--mmap  enable memory mapping\n",
            "--no-mmap  disable memory mapping\n",
            "--lora-scaled FILE SCALE  add adapter\n",
            "--flash-attn {auto,on,off}  attention mode\n",
        ))?;
        assert_eq!(caps.status, "known");
        assert_eq!(caps.by_alias["--threads"].help_line.lines().count(), 2);
        let parsed = caps.parse_extra(r#"-td 3 --lora-scaled="/tmp/a b" 0.4 --no-mmap"#)?;
        assert_eq!(parsed[0].canonical_name, "spec-draft-threads");
        assert_eq!(parsed[1].values, ["/tmp/a b", "0.4"]);
        assert_eq!(parsed[2].canonical_name, "mmap");
        assert!(parsed[2].negative);
        assert!(caps.parse_extra("--threads --no-mmap").is_err());
        assert!(caps.parse_extra("--flash-attn impossible").is_err());
        Ok(())
    }
}
