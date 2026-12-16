//! FrankenPHP runs the embedded PHP SAPI in its own foreground Caddy engine.
use super::*;
use flyenv_platform::discovery::version_components;
use flyenv_shared::Error;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "frankenphp",
    capabilities: &["installations", "service", "check", "config", "logs"],
};

pub fn new(
    root: &Path,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
) -> Result<CaddyModule> {
    CaddyModule::for_engine(Engine::FrankenPhp, root, cache, environment)
}

pub(super) fn banner(text: &str) -> Option<String> {
    let text = text.replace("(Homebrew)", " ");
    let words: Vec<_> = text.split_whitespace().collect();
    let fields = words
        .windows(6)
        .find(|w| w[0] == "FrankenPHP" && w[2] == "PHP" && w[4] == "Caddy")?;
    let components =
        [fields[1], fields[3], fields[5]].map(|token| token.strip_prefix('v').unwrap_or(token));
    components
        .iter()
        .all(|value| valid_version(value))
        .then(|| components.join(" "))
}

fn valid_version(value: &str) -> bool {
    // Upstream reports development versions such as 8.5.0RC1. Every accepted
    // byte must also be valid in a single version-specific startup filename.
    if value.len() > 80
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
    {
        return false;
    }
    let numeric = value
        .trim_end_matches('.')
        .split_once(|c: char| c != '.' && !c.is_ascii_digit())
        .map_or(value, |(prefix, _)| prefix);
    version_components(numeric).is_some()
}

pub(super) fn versions(cached: &str) -> Option<(&str, BTreeMap<String, String>)> {
    let words: Vec<_> = cached.split_whitespace().collect();
    let [main, php, caddy] = words.as_slice() else {
        return None;
    };
    if words.iter().any(|v| !valid_version(v)) {
        return None;
    }
    Some((
        main,
        BTreeMap::from([
            ("php".into(), (*php).into()),
            ("caddy".into(), (*caddy).into()),
        ]),
    ))
}

pub(super) fn startup_name(version: &str, stream: &str) -> Result<String> {
    if !valid_version(version) || !matches!(stream, "out" | "error") {
        return Err(Error::new("argument", "Invalid FrankenPHP startup log"));
    }
    Ok(format!("frankenphp-{version}-start-{stream}.log"))
}

pub(super) fn existing_logs(
    module: &super::CaddyModule,
) -> Result<Vec<(String, std::path::PathBuf)>> {
    let main = module.private_log(module.engine.journal())?;
    let mut files = Vec::new();
    if main.is_file() {
        files.push(("frankenphp".into(), main));
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&module.owner.path)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with("frankenphp-") && name.ends_with(".log") && entry.file_type()?.is_file()
        {
            names.push(name);
        }
    }
    names.sort();
    for name in names {
        files.push((
            name.trim_end_matches(".log").into(),
            module.private_log(&name)?,
        ));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upstream_banner_accepts_homebrew_and_prereleases_and_rejects_unrelated_or_path_tokens() {
        assert_eq!(
            banner("FrankenPHP v1.12.2 (Homebrew) PHP 8.5.0RC1 Caddy v2.11.2 h1:digest").as_deref(),
            Some("1.12.2 8.5.0RC1 2.11.2")
        );
        assert!(banner("Caddy v2.11.2 other PHP 8.5.0 FrankenPHP v1.12.2").is_none());
        assert!(banner("FrankenPHP 1.2.3/file PHP 8.5.5 Caddy 2.11.2").is_none());
        assert!(startup_name("1.2.3/../other", "out").is_err());
    }
}
