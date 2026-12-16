use super::*;
use std::collections::BTreeMap;
pub(super) const TEMPLATE: &str = include_str!("n8n.env.default");

// Index.vue and readEnvValue look for the first assignment, while the
// service's parseEnvFile builds a map in file order (last occurrence wins).
fn unquote(value: &str) -> &str {
    let value = value.strip_prefix(['\'', '"']).unwrap_or(value);
    value.strip_suffix(['\'', '"']).unwrap_or(value)
}
pub(super) fn first<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (key, value) = line.trim().split_once('=')?;
        (key.trim() == name).then(|| unquote(value.trim()))
    })
}
pub(super) fn settings(text: &str) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    if text.contains('\0') {
        return Err(invalid());
    }
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        if !key.is_empty() {
            values.insert(key.into(), unquote(value).into());
        }
    }
    Ok(values)
}

pub(super) fn set(text: &str, key: &str, value: &str) -> Result<String> {
    if value.contains(['\n', '\r', '\0']) {
        return Err(invalid());
    }
    let line = format!("{key}=\"{value}\"");
    let matches = |l: &str| {
        l.trim()
            .split_once('=')
            .is_some_and(|(k, _)| k.trim() == key)
    };
    let present = text.lines().any(matches);
    let mut replaced = false;
    let mut next = String::new();
    for original in text.split_inclusive('\n') {
        let commented = original.trim_start().strip_prefix('#').is_some_and(matches);
        if matches(original) || (!present && !replaced && commented) {
            replaced = true;
            next.push_str(&line);
            if original.ends_with("\r\n") {
                next.push_str("\r\n");
            } else if original.ends_with('\n') {
                next.push('\n');
            }
        } else {
            next.push_str(original);
        }
    }
    if !replaced {
        next = format!("{line}\n{text}");
    }
    if first(&next, key) != Some(value)
        || settings(&next)?.get(key).map(String::as_str) != Some(value)
    {
        return Err(invalid());
    }
    Ok(next)
}

pub(super) fn dashboard(text: &str) -> Result<String> {
    let get = |key| first(text, key).filter(|s| !s.is_empty());
    let protocol = get("N8N_PROTOCOL").unwrap_or("http");
    if !matches!(protocol, "http" | "https") {
        return Err(invalid());
    }
    let mut host = get("N8N_HOST").unwrap_or("127.0.0.1");
    if matches!(host, "0.0.0.0" | "::") {
        host = "127.0.0.1";
    }
    if host.contains(['@', '/', '\\', '?', '#']) || host.chars().any(char::is_whitespace) {
        return Err(invalid());
    }
    let host = if let Ok(ip) = host.parse::<std::net::Ipv6Addr>() {
        format!("[{ip}]")
    } else {
        host.to_owned()
    };
    let port = get("N8N_PORT")
        .unwrap_or("5678")
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(invalid)?;
    let path = get("N8N_PATH").unwrap_or("/");
    let slash = if path.starts_with('/') { "" } else { "/" };
    let address = format!("{protocol}://{host}:{port}{slash}{path}");
    url::Url::parse(&address).map_err(|_| invalid())?;
    Ok(address)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_url_and_last_environment_assignment_preserve_equals() -> Result<()> {
        let text = "# N8N_PORT=5678\r\nN8N_PORT='7443'\r\nN8N_PORT=9000\r\nN8N_PROTOCOL=https\r\nN8N_HOST=::\r\nN8N_PATH=\"hook?x=a=b\"\r\n";
        assert_eq!(dashboard(text)?, "https://127.0.0.1:7443/hook?x=a=b");
        assert_eq!(settings(text)?["N8N_PORT"], "9000");
        assert_eq!(dashboard(TEMPLATE)?, "http://127.0.0.1:5678/");
        assert!(dashboard("N8N_PROTOCOL=file").is_err());
        assert!(dashboard("N8N_HOST=demo@host").is_err());
        Ok(())
    }
    #[test]
    fn updates_only_requested_key_and_does_not_expand_dollars() -> Result<()> {
        for text in [
            TEMPLATE,
            "# note\r\nN8N_OWNER_PASSWORD=old\r\nN8N_OWNER_PASSWORD=older\r\n",
            "# note",
        ] {
            let key = "N8N_OWNER_PASSWORD";
            let result = set(text, key, "a$1=b'\"")?;
            assert_eq!(settings(&result)?[key], "a$1=b'\"");
            assert_eq!(first(&result, key), Some("a$1=b'\""));
            assert!(!result.contains("older"));
            assert!(set(text, key, "invalid\nK=1").is_err());
        }
        Ok(())
    }
}
