//! FrankenPHP runs the embedded PHP SAPI in its own foreground Caddy engine.
use super::*;
use flyenv_platform::discovery::version_components;
use flyenv_shared::Error;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "frankenphp",
    capabilities: &[
        "installations",
        "packageCatalog",
        #[cfg(target_os = "macos")]
        "versions",
        "service",
        "check",
        "config",
        "logs",
    ],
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

// FlyEnv 96a8f0bf keeps legacy root-owned logs without changing their owner
// or mode. Only operate inside the already assigned, writable parent.
pub(super) fn prepare_log(root: &Path, name: &str) -> Result<()> {
    use std::fs::{self, File};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let path = root.join(name);
    if !path.try_exists()? && !path.is_symlink() {
        return Ok(());
    }
    flyenv_core::files::checked_private_file(&path, root)?;
    let error = match File::options()
        .append(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(_) => return Ok(()),
        Err(error) => error,
    };
    let meta = path.symlink_metadata()?;
    if error.kind() != std::io::ErrorKind::PermissionDenied
        || !meta.is_file()
        || meta.uid() != 0
        || meta.nlink() != 1
    {
        return Err(error.into());
    }
    let backup = tempfile::Builder::new()
        .prefix(&format!("{name}.previous-{}-", std::process::id()))
        .tempfile_in(root)?
        .into_temp_path();
    let saved = backup.keep().map_err(|error| error.error)?;
    if let Err(error) = fs::rename(&path, &saved) {
        fs::remove_file(saved)?;
        return Err(error.into());
    }
    File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?;
    Ok(())
}

pub(super) fn prepare_site_logs(module: &CaddyModule) -> Result<()> {
    let directory = module.vhosts()?.with_file_name("logs");
    if !directory.try_exists()? {
        return Ok(());
    }
    if directory.canonicalize()? != directory {
        return Err(Error::new("ownership", "Linked vhost log directory"));
    }
    for entry in std::fs::read_dir(&directory)? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && let Some(name) = entry.file_name().to_str()
            && name.ends_with(".frankenphp.log")
            && !name.contains(".previous-")
        {
            prepare_log(&directory, name)?;
        }
    }
    Ok(())
}
