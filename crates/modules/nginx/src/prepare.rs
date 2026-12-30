//! Inspect simple, line-oriented legacy configurations without regenerating
//! the file. Ambiguous syntax stays with nginx's own parser.
use super::*;
use flyenv_core::files;
use std::{io::Read, os::unix::fs::OpenOptionsExt};

const TEMPS: [&str; 5] = ["client_body", "proxy", "fastcgi", "uwsgi", "scgi"];

struct Http<'a> {
    offset: usize,
    names: BTreeSet<&'a str>,
    sites: bool,
    other_include: bool,
    original_vhosts: bool,
    has_user: bool,
}

fn inspect(text: &str) -> Option<Http<'_>> {
    inspect_with(text, None)
}

fn inspect_with<'a>(text: &'a str, vhost: Option<&str>) -> Option<Http<'a>> {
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
                        original_vhosts: false,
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
                            path if vhost.is_some_and(|pattern| {
                                path == pattern
                                    || ['\'', '"'].into_iter().any(|q| {
                                        path.strip_prefix(q).and_then(|s| s.strip_suffix(q))
                                            == Some(pattern)
                                    })
                            }) =>
                            {
                                block.original_vhosts = true
                            }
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

pub(super) fn original_vhosts(root: &Path, text: &str) -> Result<BTreeSet<String>> {
    // Only an active HTTP include of the selected RunPath counts. Neither a
    // commented-out pattern nor unrelated .conf files own a registration.
    let mut loaded = BTreeSet::new();
    let Some(server) = root.parent() else {
        return Ok(loaded);
    };
    let path = server.join("vhost/nginx");
    let raw = path.join("*.conf");
    let quoted = crate::files::vhost_pattern(root)?;
    if inspect(text).is_none()
        && (text.contains(&quoted) || raw.to_str().is_some_and(|p| text.contains(p)))
    {
        return Err(Error::new(
            "conflict",
            "Cannot verify the active virtual host include",
        ));
    }
    if ![raw.to_str(), Some(&quoted)]
        .into_iter()
        .flatten()
        .any(|pattern| inspect_with(text, Some(pattern)).is_some_and(|h| h.original_vhosts))
    {
        return Ok(loaded);
    }
    if server.join("vhost").is_symlink() {
        return Err(Error::new("ownership", path.display()));
    }
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(loaded);
    }
    if path.canonicalize()? != path {
        return Err(Error::new("ownership", path.display()));
    }
    for item in fs::read_dir(path)? {
        let item = item?;
        if let Some(name) = item
            .file_name()
            .to_str()
            .and_then(|s| s.strip_suffix(".conf"))
            && !name.starts_with('.')
            && !name.is_empty()
        {
            loaded.insert(name.to_owned());
        }
    }
    Ok(loaded)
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

const ORIGINAL_USER: &str = "user root owner;\n";

// Electron substituted both paths literally and never replaced a previously
// installed nginx.conf. Compare against the complete shipped texts, never a
// wildcard or a few directives that might also occur in a custom file.
fn original_factory(root: &Path, text: &str) -> bool {
    // The earlier archive (6427e638, ade8411f) used keepalive_timeout 65
    // and had no body-size override. 924d7d10 only changed new installations.
    const TEMPLATES: [&str; 2] = [
        include_str!("macos/nginx.conf.in"),
        include_str!("macos/nginx-legacy.conf.in"),
    ];
    let (Some(prefix), Some(server)) = (root.to_str(), root.parent()) else {
        return false;
    };
    let vhost = server.join("vhost/nginx");
    let Some(vhost) = vhost.to_str() else {
        return false;
    };
    let pattern = format!("{vhost}/*.conf");
    TEMPLATES.into_iter().any(|template| {
        let installed = template
            .replace("#PREFIX#", prefix)
            .replace("#VHostPath#", vhost);
        if text == installed {
            return true;
        }
        let Some(started) = repaired(&installed, &pattern) else {
            return false;
        };
        // Native keeps the commented user. Electron's _fixConf removed both
        // user lines before adding the current account and five temp paths.
        text == started
            || (started.starts_with("user ")
                && text == started.replacen("\n#user  nobody;\n", "\n", 1))
    })
}

fn repaired(text: &str, pattern: &str) -> Option<String> {
    repair_with(
        text.strip_prefix(ORIGINAL_USER).unwrap_or(text),
        Some(pattern),
        account,
    )
}

// Only exact factory output may be upgraded to a managed site include.
// Older private installations already have all paths but no user directive.
pub(super) fn started_factory(root: &Path, text: &str) -> Result<bool> {
    let factory = crate::files::factory_text(root)?;
    Ok(legacy_factory(text)
        || text == factory
        || original_factory(root, text)
        || repaired(FACTORY, "").as_deref() == Some(text)
        || repaired(&factory, &crate::files::vhost_pattern(root)?).as_deref() == Some(text))
}

fn legacy_factory(text: &str) -> bool {
    repair_with(FACTORY, None, || None).as_deref() == Some(text)
}

fn repair_with(
    text: &str,
    pattern: Option<&str>,
    account: impl FnOnce() -> Option<String>,
) -> Option<String> {
    // The shared writer preserves a single line-ending convention. Avoid
    // normalizing unrelated user edits when the old file mixes both.
    if text.contains("\r\n") && text.replace("\r\n", "").contains('\n') {
        return None;
    }
    let http = inspect_with(text, pattern)?;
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
        if let Some(text) = repaired(&config.text, &crate::files::vhost_pattern(&self.root)?) {
            files::save_private_config(&self.config(), &self.root, &text, &config.revision)?;
        }
        Ok(())
    }

    pub(super) fn restore_template(
        &self,
        template: flyenv_module_api::files::ConfigFile,
    ) -> Result<String> {
        let text = template.text;
        // read_config decodes the BOM. Only a byte-exact copy may inherit the
        // managed include when the user previews a restore.
        if template.revision == files::config_revision(text.as_bytes())
            && (text == FACTORY || started_factory(&self.root, &text)?)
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
    let result = repaired(original, "").expect("missing paths");
    assert!(result.ends_with(&original[original.find("  proxy").unwrap()..]));
    assert_eq!(result.matches("_temp_path run/").count(), 4);
    assert_eq!(result.matches('\n').count(), result.matches("\r\n").count());
    assert_eq!(repaired(&result, ""), None);
    for complex in [
        "http {\r\n}\n",
        "http {\n",
        "http {\n}\nhttp {\n}\n",
        "http {\n include custom.conf;\n}",
        "http { proxy_temp_path p; }",
    ] {
        assert_eq!(repaired(complex, ""), None);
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

const PHP_INCLUDE: &str = include_str!("macos/enable-php.conf");
const PRE_PATHINFO_PHP_INCLUDE: &str = include_str!("macos/enable-php-before-pathinfo.conf");
const LEGACY_PHP_SOCKET: &str = "/tmp/phpwebstudy-php-cgi-##VERSION##.sock";

fn private_php_socket(path: &str) -> bool {
    let Some((directory, file)) = path
        .strip_prefix("/tmp/flyenv-fpm-")
        .or_else(|| path.strip_prefix("/private/tmp/flyenv-fpm-"))
        .and_then(|path| path.split_once('/'))
    else {
        return false;
    };
    directory.len() == 6
        && directory.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && file.strip_suffix(".sock").is_some_and(|stem| {
            stem.len() == 16 && stem.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn generated_php_include(text: &str, template: &str) -> bool {
    let Some((prefix, suffix)) = template.split_once(LEGACY_PHP_SOCKET) else {
        return false;
    };
    text.strip_prefix(prefix)
        .and_then(|text| text.strip_suffix(suffix))
        .is_some_and(|endpoint| {
            private_php_socket(endpoint)
                || endpoint
                    .strip_prefix("/tmp/phpwebstudy-php-cgi-")
                    .and_then(|path| path.strip_suffix(".sock"))
                    .is_some_and(|minor| {
                        !minor.is_empty() && minor.bytes().all(|byte| byte.is_ascii_digit())
                    })
        })
}

fn php_endpoint(socket: &Path) -> Result<&str> {
    socket
        .to_str()
        .filter(|path| private_php_socket(path))
        .ok_or_else(|| Error::new("ownership", "Unknown PHP-FPM socket path"))
}

fn publish_php_include_at(dir: &Path, endpoint: &str) -> Result<()> {
    if dir.canonicalize()? != dir {
        return Err(Error::new("ownership", dir.display()));
    }
    let target = dir.join("enable-php.conf");
    match target.symlink_metadata() {
        Ok(info) => {
            files::checked_private_file(&target, dir)?;
            let file = File::options()
                .read(true)
                .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
                .open(&target)?;
            let identity = files::file_id(&info)?;
            if files::file_id(&file.metadata()?)? != identity {
                return Err(Error::new("conflict", "PHP include was replaced"));
            }
            let mut bytes = Vec::new();
            // Leave files larger than either shipped template unexamined.
            let limit = PHP_INCLUDE.len() + 128;
            file.take(limit as u64).read_to_end(&mut bytes)?;
            if bytes.len() == limit {
                return Ok(());
            }
            let Ok(previous) = std::str::from_utf8(&bytes) else {
                return Ok(());
            };
            let Some(template) = [PHP_INCLUDE, PRE_PATHINFO_PHP_INCLUDE]
                .into_iter()
                .find(|template| generated_php_include(previous, template))
            else {
                return Ok(());
            };
            let text = template.replace(LEGACY_PHP_SOCKET, endpoint);
            crate::files::install_php_support(dir)?;
            if previous != text {
                let revision = files::config_revision(&bytes);
                files::save_private_config_bound(&target, dir, &text, &revision, &identity)?;
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            crate::files::install_php_support(dir)?;
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            let text = PHP_INCLUDE.replace(LEGACY_PHP_SOCKET, endpoint);
            file.write_all(text.as_bytes())?;
            file.as_file().sync_all()?;
            if dir.canonicalize()? != dir {
                return Err(Error::new("ownership", dir.display()));
            }
            file.persist_noclobber(target)
                .map_err(|error| error.error)?;
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

impl NginxModule {
    /// Publish the generic include after PHP-FPM reports its owned pool ready.
    pub fn publish_php_include(&self, socket: &Path) -> Result<()> {
        let _write = lock(&self.file_write)?;
        publish_php_include_at(&self.prefix().join("conf"), php_endpoint(socket)?)
    }

    /// Use the same managed prefix without activating the Nginx module.
    pub fn publish_php_include_in_profile(profile: &Path, socket: &Path) -> Result<()> {
        let endpoint = php_endpoint(socket)?;
        let shared = flyenv_platform::paths::ServerPaths::for_profile(profile)?;
        let owner = ManagedDirectory::open(profile, "nginx")?;
        let runtime = ManagedDirectory {
            path: server_directory(&owner, shared)?,
            lease: owner.lease,
        };
        let dir = runtime.create_subdirectory(Path::new("common/conf"))?;
        publish_php_include_at(&dir, endpoint)
    }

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
            let content = PHP_INCLUDE.replace("##VERSION##", &version.to_string());
            let mut file = tempfile::NamedTempFile::new_in(&dir)?;
            file.write_all(content.as_bytes())?;
            file.persist_noclobber(target).map_err(|err| err.error)?;
        }
        Ok(())
    }
}

#[test]
fn only_exact_factory_text_is_auto_upgraded() {
    let root = Path::new("/tmp/old profile/server/nginx");
    let old = include_str!("macos/nginx.conf.in")
        .replace("#PREFIX#", "/tmp/old profile/server/nginx")
        .replace("#VHostPath#", "/tmp/old profile/server/vhost/nginx");
    assert!(started_factory(root, &old).unwrap());
    assert!(!started_factory(root, &format!("{old}# edited")).unwrap());
    let factory = crate::files::factory_text(root).unwrap();
    let started = repaired(&factory, &crate::files::vhost_pattern(root).unwrap()).unwrap();
    assert!(started_factory(root, &started).unwrap());
    assert!(started_factory(root, &repair_with(FACTORY, None, || None).unwrap()).unwrap());
    assert!(!started_factory(root, &format!("{started}# custom")).unwrap());
    let custom = "user own staff;\nhttp {\n}\n";
    let fixed = repair_with(custom, None, || panic!("explicit user must be preserved")).unwrap();
    assert!(fixed.starts_with("user own staff;\n"));
    assert_eq!(fixed.matches("_temp_path run/").count(), 5);
    assert!(repair_with(&fixed, None, || panic!("must not rewrite")).is_none());
}

#[test]
fn restore_legacy_default_keeps_live_sites_but_does_not_rewrite_user_copies() -> Result<()> {
    let root = tempfile::tempdir()?;
    let module = NginxModule::open(root.path().into())?;
    let legacy = repair_with(FACTORY, None, || None).unwrap();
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
    let original = format!(
        "{ORIGINAL_USER}{}",
        crate::files::factory_text(&module.root)?
    );
    fs::write(&backup, &original)?;
    assert_eq!(
        module.default_text()?,
        Some(sites::with_site_include(&original))
    );
    assert_eq!(fs::read_to_string(&backup)?, original);
    let edited = format!("{original}# user setting\n");
    fs::write(&backup, &edited)?;
    assert_eq!(module.default_text()?, Some(edited));
    fs::write(main, &legacy)?;
    fs::write(backup, &legacy)?;
    assert_eq!(module.default_text()?, Some(legacy));
    Ok(())
}
