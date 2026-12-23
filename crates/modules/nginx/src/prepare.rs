//! Inspect simple, line-oriented legacy configurations without regenerating
//! the file. Ambiguous syntax stays with nginx's own parser.
use super::*;
use flyenv_core::files;

const TEMPS: [&str; 5] = ["client_body", "proxy", "fastcgi", "uwsgi", "scgi"];

struct Http<'a> {
    offset: usize,
    names: BTreeSet<&'a str>,
    sites: bool,
    other_include: bool,
    has_user: bool,
}

fn inspect(text: &str) -> Option<Http<'_>> {
    // Quotes and escapes can hide block delimiters, comments or semicolons.
    let mut quote = None;
    let mut escaped = false;
    let mut comment = false;
    let mut variable = false;
    let mut depth = 0usize;
    let mut start = 0;
    let mut inside = false;
    let mut http = None;
    let mut has_user = false;
    for (i, ch) in text.char_indices() {
        if comment {
            if ch == '\n' {
                start = i + 1;
                comment = false;
            }
            continue;
        }
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if let Some(end) = quote {
            if ch == end {
                quote = None;
            }
            continue;
        }
        if variable {
            if ch == '}' {
                variable = false;
            } else if !ch.is_ascii_alphanumeric() && ch != '_' {
                return None;
            }
            continue;
        }
        match ch {
            '{' if text[..i].ends_with('$') => variable = true,
            '"' | '\'' => quote = Some(ch),
            '#' => {
                if !text[start..i].trim().is_empty() {
                    return None;
                }
                comment = true;
            }
            '}' => {
                if !text[start..i].trim().is_empty() {
                    return None;
                }
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    inside = false;
                }
                start = i + 1;
            }
            '{' => {
                if depth == 0 && text[start..i].trim() == "http" {
                    if http.is_some() {
                        return None;
                    }
                    inside = true;
                    let rest = &text[i + 1..];
                    let header = rest.split_once('\n').map(|(line, _)| line);
                    let offset = header
                        .filter(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
                        .map_or(0, |line| i + 2 + line.len());
                    http = Some(Http {
                        offset,
                        names: BTreeSet::new(),
                        sites: false,
                        other_include: false,
                        has_user: false,
                    });
                }
                depth += 1;
                start = i + 1;
            }
            ';' => {
                if depth == 0 && text[start..i].split_whitespace().next() == Some("user") {
                    has_user = true;
                }
                if inside && depth == 1 {
                    let block = http.as_mut()?;
                    let body = text[start..i].trim();
                    let name = body.split_whitespace().next()?;
                    block.names.insert(name);
                    if name == "include" {
                        match body.strip_prefix(name)?.trim() {
                            "flyenv-sites.conf"
                            | "\"flyenv-sites.conf\""
                            | "'flyenv-sites.conf'" => block.sites = true,
                            "mime.types" => (),
                            _ => block.other_include = true,
                        }
                    }
                }
                start = i + 1;
            }
            _ => (),
        }
    }
    if depth == 0 && quote.is_none() && !escaped && !variable {
        let mut block = http?;
        block.has_user = has_user;
        Some(block)
    } else {
        None
    }
}

fn account() -> Option<String> {
    use nix::unistd::{User, geteuid};
    let uid = geteuid();
    if uid.is_root() {
        return None;
    }
    let user = User::from_uid(uid).ok()??.name;
    (!user.is_empty()
        && user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b)))
    .then_some(user)
}

fn repaired(text: &str) -> Option<String> {
    repair_with(text, account)
}

// Only exact factory output may be upgraded to a managed site include.
// Older private installations already have all paths but no user directive.
pub(super) fn started_factory(text: &str) -> bool {
    legacy_factory(text) || repaired(FACTORY).as_deref() == Some(text)
}

fn legacy_factory(text: &str) -> bool {
    repair_with(FACTORY, || None).as_deref() == Some(text)
}

fn repair_with(text: &str, account: impl FnOnce() -> Option<String>) -> Option<String> {
    // The shared writer preserves a single line-ending convention. Avoid
    // normalizing unrelated user edits when the old file mixes both.
    if text.contains("\r\n") && text.replace("\r\n", "").contains('\n') {
        return None;
    }
    let http = inspect(text)?;
    if http.offset == 0 || http.other_include {
        return None;
    }
    let newline = if text[..http.offset].ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut missing = String::new();
    for name in TEMPS {
        let key = format!("{name}_temp_path");
        if !http.names.contains(key.as_str()) {
            missing.push_str(&format!("    {key} run/{name}_temp;{newline}"));
        }
    }
    if missing.is_empty() {
        return None;
    }
    let mut result = text.to_owned();
    result.insert_str(http.offset, &missing);
    if !http.has_user
        && let Some(name) = account()
    {
        result.insert_str(0, &format!("user {name};{newline}"));
    }
    Some(result)
}

impl NginxModule {
    pub(super) fn prepare_temp_paths(&self) -> Result<()> {
        flyenv_shared::managed::ManagedDirectory {
            path: self.root.clone(),
            lease: Arc::clone(&self.instance),
        }
        .create_subdirectory(Path::new("common/run"))?;
        let _write = lock(&self.file_write)?;
        let config = self.read_config()?;
        if let Some(text) = repaired(&config.text) {
            files::save_private_config(&self.config(), &self.root, &text, &config.revision)?;
        }
        Ok(())
    }

    pub(super) fn restore_template(&self, text: String) -> Result<String> {
        if (text == FACTORY || legacy_factory(&text))
            && inspect(&self.read_config()?.text).is_some_and(|http| http.sites)
        {
            return Ok(sites::with_site_include(&text));
        }
        Ok(text)
    }
}

#[test]
fn legacy_paths_preserve_user_values_and_skip_ambiguous_configs() {
    let original = "# http {\r\nhttp { # old\r\n  proxy_temp_path custom;\r\n  server {\r\n    fastcgi_temp_path local;\r\n  }\r\n}\r\n";
    let result = repaired(original).expect("missing paths");
    assert!(result.ends_with(&original[original.find("  proxy").unwrap()..]));
    assert_eq!(result.matches("_temp_path run/").count(), 4);
    assert_eq!(result.matches('\n').count(), result.matches("\r\n").count());
    assert_eq!(repaired(&result), None);
    for complex in [
        "http {\r\n}\n",
        "http {\n",
        "http {\n}\nhttp {\n}\n",
        "http {\n include custom.conf;\n}",
        "http { proxy_temp_path p; }",
    ] {
        assert_eq!(repaired(complex), None);
    }
}

#[test]
fn restore_finds_only_direct_site_includes() {
    for name in [
        "flyenv-sites.conf",
        "\"flyenv-sites.conf\"",
        "'flyenv-sites.conf'",
    ] {
        let config = format!(
            "http {{\n include {name}; # managed\n server {{ root /var/www/${{host}}; return 200 \"ok # }};\"; }}\n}}"
        );
        assert!(inspect(&config).is_some_and(|http| http.sites));
    }
    for text in [
        "http { # include flyenv-sites.conf;\n}",
        "http { server { include flyenv-sites.conf; } }",
        "http { server { return 200 'include flyenv-sites.conf;'; } }",
    ] {
        assert!(!inspect(text).is_some_and(|http| http.sites));
    }
}

impl NginxModule {
    pub(super) fn prepare_php(&self, versions: &[u32]) -> Result<()> {
        let mut seen = BTreeSet::new();
        let dir = self.prefix().join("conf");
        for &version in versions {
            if version == 0 || !seen.insert(version) {
                continue;
            }
            let target = dir.join(format!("enable-php-{version}.conf"));
            if target.is_symlink() || target.try_exists()? {
                continue;
            }
            if dir.canonicalize()? != dir {
                return Err(Error::new("ownership", dir.display()));
            }
            // Legacy user includes only. Managed sites use the PHP owner's socket.
            let content =
                include_str!("macos/enable-php.conf").replace("##VERSION##", &version.to_string());
            let mut file = tempfile::NamedTempFile::new_in(&dir)?;
            file.write_all(content.as_bytes())?;
            file.persist_noclobber(target).map_err(|err| err.error)?;
        }
        Ok(())
    }
}

#[test]
fn only_exact_factory_text_is_auto_upgraded() {
    assert!(started_factory(&repaired(FACTORY).unwrap()));
    assert!(started_factory(&repair_with(FACTORY, || None).unwrap()));
    assert!(!started_factory(&format!(
        "{}# custom",
        repaired(FACTORY).unwrap()
    )));
    let custom = "user own staff;\nhttp {\n}\n";
    let fixed = repair_with(custom, || panic!("explicit user must be preserved")).unwrap();
    assert!(fixed.starts_with("user own staff;\n"));
    assert_eq!(fixed.matches("_temp_path run/").count(), 5);
    assert!(repair_with(&fixed, || panic!("must not rewrite")).is_none());
}

#[test]
fn restore_legacy_default_keeps_live_sites_but_does_not_rewrite_user_copies() -> Result<()> {
    let root = tempfile::tempdir()?;
    let module = NginxModule::open(root.path().into())?;
    let legacy = repair_with(FACTORY, || None).unwrap();
    let main = module.config();
    let backup = main.with_file_name("nginx.conf.default");
    fs::write(&main, sites::with_site_include(&legacy))?;
    fs::write(&backup, &legacy)?;
    use flyenv_module_api::module::ConfigProvider;
    assert_eq!(
        module.default_text()?,
        Some(sites::with_site_include(&legacy))
    );
    assert_eq!(fs::read_to_string(&backup)?, legacy);
    let custom = format!("{legacy}# edited\n");
    fs::write(&backup, &custom)?;
    assert_eq!(module.default_text()?, Some(custom));
    fs::write(main, &legacy)?;
    fs::write(backup, &legacy)?;
    assert_eq!(module.default_text()?, Some(legacy));
    Ok(())
}
