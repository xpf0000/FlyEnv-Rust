use super::*;
pub const STORED: &str = "<stored-credential>";
pub const USER: &str = "MINIO_ROOT_USER";
pub const PASSWORD: &str = "MINIO_ROOT_PASSWORD";

pub struct Settings {
    pub api: u16,
    pub console: Option<u16>,
    pub user: String,
    pub password: String,
    pub env: BTreeMap<String, String>,
}

fn assignment(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.trim().split_once('=')?;
    Some((key.trim(), value.trim()))
}
fn unquote(value: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|s| s.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

pub fn project(text: &str, mut replace: impl FnMut(bool, &str, &str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let active = body.trim_start().strip_prefix('#').unwrap_or(body);
        if let Some((name, original)) = assignment(active)
            && matches!(name, USER | PASSWORD)
        {
            let split = body.find('=').expect("matched assignment") + 1;
            let value = &body[split..];
            let leading = value.len() - value.trim_start().len();
            let suffix = &value[leading..];
            let trailing = suffix.trim_end().len();
            out.push_str(&body[..split + leading]);
            out.push_str(&replace(body.trim_start().starts_with('#'), name, original));
            out.push_str(&suffix[trailing..]);
            out.push_str(&line[body.len()..]);
        } else {
            out.push_str(line);
        }
    }
    out
}
pub fn masked(text: &str) -> String {
    project(text, |_, _, _| STORED.into())
}
pub fn restored(raw: &str, draft: &str) -> Result<String> {
    let mut prior = BTreeMap::<(bool, String), std::collections::VecDeque<String>>::new();
    project(raw, |commented, k, v| {
        prior
            .entry((commented, k.into()))
            .or_default()
            .push_back(v.into());
        v.into()
    });
    // Identical markers cannot identify a removed duplicate. Never restore a
    // different private value silently when the number of duplicates changed.
    let mut counts = BTreeMap::<(bool, String), usize>::new();
    project(draft, |commented, k, v| {
        *counts.entry((commented, k.into())).or_default() += 1;
        v.into()
    });
    let ambiguous: Vec<_> = prior
        .iter()
        .filter(|(k, seq)| {
            seq.len() > 1
                && counts.get(k).copied().unwrap_or(0) != seq.len()
                && seq.iter().any(|v| Some(v) != seq.front())
        })
        .map(|(k, _)| k.clone())
        .collect();
    let mut missing = false;
    let result = project(draft, |commented, k, v| {
        let key = (commented, k.into());
        if v == STORED && ambiguous.contains(&key) {
            missing = true;
        }
        let previous = prior.get_mut(&key).and_then(|p| p.pop_front());
        if v == STORED {
            previous.unwrap_or_else(|| {
                missing = true;
                String::new()
            })
        } else {
            v.into()
        }
    });
    if missing {
        return Err(Error::new(
            "credential",
            "Enter the MinIO credential explicitly after changing its assignments",
        ));
    }
    Ok(result)
}
impl Settings {
    pub fn parse(text: &str) -> Result<Self> {
        let mut env = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, raw) = assignment(line)
                .ok_or_else(|| Error::new("config", "Expected a MinIO configuration assignment"))?;
            let value = unquote(raw);
            if value.chars().any(char::is_control) {
                return Err(Error::new(
                    "config",
                    "Invalid control character in MinIO setting",
                ));
            }
            match name {
                USER
                | PASSWORD
                | "MINIO_ADDRESS"
                | "MINIO_CONSOLE_ADDRESS"
                | "MINIO_BROWSER"
                | "MINIO_SITE_NAME"
                | "MINIO_SITE_COMMENT" => {}
                "MINIO_SITE_REGION" if value == "us-east-1" => {}
                _ => {
                    return Err(Error::new(
                        "config",
                        "Unsupported MinIO setting in the local object store",
                    ));
                }
            }
            env.insert(name.to_owned(), value.to_owned());
        }
        let user = env.remove(USER).filter(|s| s.len() >= 3).ok_or_else(|| {
            Error::new(
                "credential",
                "MinIO needs a root access key of at least three characters",
            )
        })?;
        let password = env
            .remove(PASSWORD)
            .filter(|s| s.len() >= 8)
            .ok_or_else(|| {
                Error::new(
                    "credential",
                    "MinIO needs a root secret of at least eight characters",
                )
            })?;
        if [user.as_str(), password.as_str()]
            .iter()
            .any(|v| v.len() > 4096 || *v == STORED || !v.bytes().all(|c| (32..=126).contains(&c)))
            || user.contains(['/', ',', ' '])
        {
            return Err(Error::new("credential", "Invalid MinIO root credential"));
        }
        let port = |value: Option<String>, fallback: u16| -> Result<u16> {
            let Some(v) = value.filter(|v| !v.is_empty()) else {
                return Ok(fallback);
            };
            let number = v
                .strip_prefix("127.0.0.1:")
                .or_else(|| v.strip_prefix(':'))
                .unwrap_or(&v);
            number
                .parse::<u16>()
                .ok()
                .filter(|p| *p >= 1024)
                .ok_or_else(|| Error::new("listen", "Use a nonprivileged loopback port"))
        };
        let api = port(env.remove("MINIO_ADDRESS"), 9000)?;
        let console = port(env.remove("MINIO_CONSOLE_ADDRESS"), 9001)?;
        let browser = match env.remove("MINIO_BROWSER").as_deref() {
            None | Some("on") => true,
            Some("off") => false,
            _ => return Err(Error::new("config", "MINIO_BROWSER must be on or off")),
        };
        if browser && api == console {
            return Err(Error::new("listen", "Use different S3 and Console ports"));
        }
        Ok(Self {
            api,
            console: browser.then_some(console),
            user,
            password,
            env,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_roundtrip_preserves_quotes_equals_comments_whitespace_and_crlf() {
        let original = "# MINIO_ROOT_USER = note\r\nMINIO_ROOT_USER = account\r\nMINIO_ROOT_PASSWORD=  \"private=credential \"  \r\n";
        let public = masked(original);
        assert!(
            !public.contains("private") && !public.contains("account") && !public.contains("note")
        );
        assert_eq!(restored(original, &public).unwrap(), original);
        let parsed = Settings::parse(original).unwrap();
        assert_eq!(parsed.password, "private=credential ");
        let duplicate = "MINIO_ROOT_USER=first\nMINIO_ROOT_USER=second\n";
        assert!(restored(duplicate, "MINIO_ROOT_USER=<stored-credential>\n").is_err());
    }
}
