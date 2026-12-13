//! PHP settings read by the macOS installation actions. A PHP section
//! overrides the global key, regardless of later extension sections.
pub(super) fn directive<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut section = "";
    let mut global = None;
    let mut php = None;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|s| s.split_once(']')) {
            section = name.0.trim();
            continue;
        }
        if !matches!(section, "" | "PHP") {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let raw = value.trim();
        let value = match raw.chars().next() {
            Some(quote @ ('"' | '\'')) => raw[1..].split_once(quote).map(|v| v.0),
            _ => raw.split(';').next().map(str::trim),
        };
        if section == "PHP" {
            php = value;
        } else {
            global = value;
        }
    }
    php.or(global)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn php_section_wins_even_when_empty() {
        let get = |text| directive(text, "error_log");
        assert_eq!(get("; error_log = other"), None);
        assert_eq!(
            get("error_log = global ; comment\n[other]\nerror_log = unrelated"),
            Some("global")
        );
        assert_eq!(get("error_log = global\n[PHP]\nerror_log = "), Some(""));
        assert_eq!(
            get("[PHP]\r\nerror_log = \"a ; b.log\" ; test"),
            Some("a ; b.log")
        );
    }
}
