//! Interpret the Java properties syntax used by Neo4j's Config.Builder.
use flyenv_shared::{Error, Result};

pub(super) fn parse(text: &str) -> Result<Vec<(String, String)>> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut result = Vec::new();
    let mut line = String::new();
    for fragment in text.split('\n') {
        let fragment = fragment.trim_start_matches(is_space);
        if line.is_empty() && (fragment.is_empty() || fragment.starts_with(['!', '#'])) {
            continue;
        }
        line.push_str(fragment);
        if continued_line(fragment) {
            line.pop();
        } else if !line.is_empty() {
            result.push(assignment(&line)?);
            line.clear();
        }
    }
    if !line.is_empty() {
        result.push(assignment(&line)?);
    }
    Ok(result)
}

pub(super) fn continued_line(line: &str) -> bool {
    line.bytes().rev().take_while(|&b| b == b'\\').count() % 2 != 0
}

fn is_space(value: char) -> bool {
    matches!(value, ' ' | '\t' | '\u{000C}')
}

fn assignment(line: &str) -> Result<(String, String)> {
    let mut escaped = false;
    let split = line.char_indices().find(|&(_, c)| {
        let separator = !escaped && (is_space(c) || matches!(c, '=' | ':'));
        escaped = c == '\\' && !escaped;
        separator
    });
    let (key, value) = split.map_or((line, ""), |(index, _)| {
        let rest = line[index..].trim_start_matches(is_space);
        let rest = rest.strip_prefix(['=', ':']).unwrap_or(rest);
        (&line[..index], rest.trim_start_matches(is_space))
    });
    Ok((decode(key)?, decode(value)?))
}

fn decode(value: &str) -> Result<String> {
    if !value.contains('\\') {
        return Ok(value.to_owned());
    }
    let invalid = || Error::new("config", "Invalid Unicode escape in Neo4j configuration");
    let mut units = Vec::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        let decoded = if c == '\\' {
            match chars.next() {
                Some('u') => {
                    let mut unit = 0;
                    for _ in 0..4 {
                        let hex = chars
                            .next()
                            .and_then(|c| c.to_digit(16))
                            .ok_or_else(invalid)?;
                        unit = (unit << 4) | hex as u16;
                    }
                    units.push(unit);
                    continue;
                }
                Some('f') => '\u{000C}',
                Some('t') => '\t',
                Some('n') => '\n',
                Some('r') => '\r',
                Some(other) => other,
                None => break,
            }
        } else {
            c
        };
        units.extend_from_slice(decoded.encode_utf16(&mut [0; 2]));
    }
    String::from_utf16(&units).map_err(|_| invalid())
}
