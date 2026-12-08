use super::*;
use std::{env, process::Command};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Installed {
    pub bin: PathBuf,
    version: String,
    source: &'static str,
    in_path: bool,
    aliases: Vec<String>,
    install_dir: PathBuf,
    config_path: PathBuf,
    access_log: PathBuf,
    error_log: PathBuf,
}

pub(crate) fn version(bin: &Path) -> Result<String> {
    let output = Command::new(bin).arg("-v").output()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    text.split("nginx/")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .filter(|v| output.status.success() && valid_version(v))
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", text))
}

pub(crate) fn valid_version(version: &str) -> bool {
    let parts: Vec<_> = version.split('.').collect();
    (2..=5).contains(&parts.len())
        && parts
            .iter()
            .all(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()))
}

fn dirs(root: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
}

fn candidates(set: &mut BTreeMap<PathBuf, &'static str>, root: &Path, source: &'static str) {
    let name = if cfg!(windows) { "nginx.exe" } else { "nginx" };
    for dir in [root.to_owned(), root.join("bin"), root.join("sbin")] {
        if let Ok(bin) = dir.join(name).canonicalize()
            && bin.is_file()
        {
            set.entry(bin).or_insert(source);
        }
    }
}
fn package_dirs(set: &mut BTreeMap<PathBuf, &'static str>, root: &Path, source: &'static str) {
    for dir in dirs(root).filter(|d| {
        d.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("nginx"))
    }) {
        candidates(set, &dir, source);
        if cfg!(windows) {
            for nested in dirs(&dir) {
                candidates(set, &nested, source);
            }
        }
    }
}

fn resolved_path(paths: &[PathBuf]) -> Option<PathBuf> {
    let name = if cfg!(windows) { "nginx.exe" } else { "nginx" };
    paths
        .iter()
        .filter_map(|p| p.join(name).canonicalize().ok())
        .find(|bin| {
            let Ok(meta) = bin.metadata() else {
                return false;
            };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 == 0 {
                    return false;
                }
            }
            meta.is_file()
        })
}

fn existing_aliases(roots: &[PathBuf]) -> BTreeMap<PathBuf, Vec<String>> {
    let mut aliases: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for root in roots {
        let Ok(scripts) = fs::read_dir(root.join("alias")) else {
            continue;
        };
        for file in scripts.flatten() {
            let path = file.path();
            let Ok(meta) = file.metadata() else {
                continue;
            };
            if !meta.is_file() || path.is_symlink() || meta.len() > 8192 {
                continue;
            }
            let Ok(script) = fs::read_to_string(&path) else {
                continue;
            };
            // FlyEnv's generated wrappers end in an absolute quoted command with
            // an argument-forwarding token. Never evaluate script text.
            let Some(line) = script.lines().last().map(str::trim) else {
                continue;
            };
            let Some(command) = line
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix("\" $@").or_else(|| s.strip_suffix("\" %*")))
            else {
                continue;
            };
            let bin = Path::new(command);
            if !bin.is_absolute()
                || !matches!(
                    bin.file_name().and_then(|n| n.to_str()),
                    Some("nginx" | "nginx.exe")
                )
            {
                continue;
            }
            if let Ok(bin) = bin.canonicalize() {
                let name = file.file_name();
                let name = name.to_string_lossy();
                let name = if cfg!(windows) {
                    name.strip_suffix(".bat").unwrap_or(&name)
                } else {
                    &name
                };
                aliases.entry(bin).or_default().push(name.to_owned());
            }
        }
    }
    for names in aliases.values_mut() {
        names.sort();
        names.dedup();
    }
    aliases
}

impl Backend {
    pub(crate) fn scan(&self, args: &Value) -> Result<Value> {
        let mut bins = BTreeMap::new();
        package_dirs(&mut bins, &self.packages(), "PoC");
        let mut roots = Vec::new();
        if let Some(p) = env::var_os("FLYENV_DATA_ROOT") {
            roots.push(PathBuf::from(p));
        }
        if let Some(home) = env::var_os("HOME") {
            let home = PathBuf::from(home);
            #[cfg(target_os = "macos")]
            roots.extend(["Library/PhpWebStudy", "Library/FlyEnv"].map(|s| home.join(s)));
            #[cfg(target_os = "linux")]
            roots.push(
                env::var_os("XDG_CONFIG_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(".config"))
                    .join("FlyEnv"),
            );
            #[cfg(windows)]
            drop(home);
        }
        #[cfg(windows)]
        if let Some(p) = env::var_os("PORTABLE_EXECUTABLE_DIR") {
            roots.extend(
                ["FlyEnv-Data", "PhpWebStudy-Data"].map(|name| PathBuf::from(&p).join(name)),
            );
        }
        let mut aliases = existing_aliases(&roots);
        for root in roots {
            package_dirs(&mut bins, &root.join("app"), "FlyEnv");
        }
        let path: Vec<_> = env::var_os("PATH")
            .map(|v| env::split_paths(&v).collect())
            .unwrap_or_default();
        #[cfg(unix)]
        {
            let mut brew_dirs = path.clone();
            for prefix in ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"] {
                brew_dirs.push(PathBuf::from(prefix).join("bin"));
            }
            if let Some(prefix) = env::var_os("HOMEBREW_PREFIX") {
                brew_dirs.push(PathBuf::from(prefix).join("bin"));
            }
            if let Some(home) = env::var_os("HOME") {
                brew_dirs.push(PathBuf::from(home).join(".nanobrew/bin"));
            }
            let mut cellar_dirs = std::collections::BTreeSet::new();
            let mut checked = std::collections::BTreeSet::new();
            for dir in brew_dirs {
                for name in ["brew", "nanobrew"] {
                    if let Ok(brew) = dir.join(name).canonicalize()
                        && checked.insert(brew.clone())
                        && let Ok(out) = Command::new(brew).arg("--cellar").output()
                        && out.status.success()
                    {
                        cellar_dirs
                            .insert(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()));
                    }
                }
            }
            if let Some(cellar) = env::var_os("HOMEBREW_CELLAR") {
                cellar_dirs.insert(cellar.into());
            }
            for cellar in cellar_dirs {
                for formula in dirs(&cellar).filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().contains("nginx"))
                }) {
                    for installed in dirs(&formula) {
                        candidates(&mut bins, &installed, "Homebrew");
                    }
                }
            }
            candidates(&mut bins, Path::new("/opt/local"), "MacPorts");
            for p in ["/usr", "/usr/local", "/opt/nginx", "/usr/local/nginx"] {
                candidates(&mut bins, Path::new(p), "System");
            }
        }
        let path_command = resolved_path(&path);
        for dir in path {
            candidates(&mut bins, &dir, "PATH");
        }
        if let Some(list) = args["dirs"].as_array() {
            for item in list.iter().filter_map(Value::as_str) {
                let root = Path::new(item);
                candidates(&mut bins, root, "Custom");
                for dir in dirs(root) {
                    candidates(&mut bins, &dir, "Custom");
                }
            }
        }
        let mut list = vec![];
        for (bin, source) in bins {
            let Ok(version) = version(&bin) else {
                continue;
            };
            let dir = bin.parent().unwrap_or_else(|| Path::new(""));
            let install = if dir.ends_with("sbin") || dir.ends_with("bin") {
                dir.parent().unwrap_or(dir)
            } else {
                dir
            };
            list.push(Installed {
                install_dir: install.to_owned(),
                in_path: path_command.as_ref() == Some(&bin),
                aliases: aliases.remove(&bin).unwrap_or_default(),
                bin,
                version,
                source,
                config_path: self.config(),
                access_log: self.prefix().join("logs/access.log"),
                error_log: self.prefix().join("logs/error.log"),
            });
        }
        let parts = |v: &str| {
            v.split('.')
                .filter_map(|n| n.parse::<u32>().ok())
                .collect::<Vec<_>>()
        };
        list.sort_by_key(|v| (std::cmp::Reverse(parts(&v.version)), v.source != "PoC"));
        *lock(&self.versions)? = list.iter().map(|v| (v.bin.clone(), v.clone())).collect();
        Ok(json!(list))
    }
    pub(crate) fn selected(&self, args: &Value) -> Result<PathBuf> {
        let bin = Path::new(arg(args, "bin")?).canonicalize()?;
        if !lock(&self.versions)?.contains_key(&bin) {
            return Err(Error::new(
                "selection",
                "Refresh versions and select a scanned executable",
            ));
        }
        Ok(bin)
    }
}
