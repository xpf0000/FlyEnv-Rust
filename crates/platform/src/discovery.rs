//! Bounded-depth filesystem discovery shared by installed-version providers.
//! Candidate identity is the live executable. Sources and PATH are annotations.
use crate::scan::ScanPermit;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::{Path, PathBuf},
};

pub struct Candidate {
    pub bin: PathBuf,
    pub install_dir: PathBuf,
    pub source: &'static str,
    pub in_path: bool,
    pub aliases: Vec<String>,
}

fn executable(path: &Path) -> Option<PathBuf> {
    let real = path.canonicalize().ok()?;
    let meta = real.metadata().ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return None;
        }
    }
    meta.is_file().then_some(real)
}

fn directories(root: &Path, permit: &ScanPermit<'_>) -> io::Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    if let Ok(entries) = root.read_dir() {
        for entry in entries {
            permit.check()?;
            if let Ok(entry) = entry
                && entry.path().is_dir()
            {
                result.push(entry.path());
            }
        }
    }
    result.sort();
    Ok(result)
}

struct Search<'a, 'p> {
    name: &'a str,
    bins: BTreeMap<PathBuf, &'static str>,
    permit: &'a ScanPermit<'p>,
}

impl Search<'_, '_> {
    fn walk(&mut self, root: &Path, source: &'static str, depth: usize) -> io::Result<()> {
        self.permit.check()?;
        #[cfg(unix)]
        if matches!(source, "MacPorts" | "System") && !trusted_system_path(root) {
            return Ok(());
        }
        for dir in [root.to_owned(), root.join("bin"), root.join("sbin")] {
            if let Some(bin) = executable(&dir.join(self.name)) {
                #[cfg(unix)]
                if matches!(source, "MacPorts" | "System") && !trusted_system_path(&bin) {
                    continue;
                }
                self.bins.entry(bin).or_insert(source);
                return Ok(());
            }
        }
        if depth > 0 {
            for child in directories(root, self.permit)? {
                self.walk(&child, source, depth - 1)?;
            }
        }
        Ok(())
    }
}

// Automatic system-root discovery must not execute a program planted in a
// world-writable temporary directory (including one reached via a symlink).
#[cfg(unix)]
fn trusted_system_path(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.canonicalize().is_ok_and(|real| {
        real.ancestors().all(|parent| {
            parent
                .metadata()
                .is_ok_and(|m| m.permissions().mode() & 0o002 == 0)
        })
    })
}

fn legacy_roots() -> Vec<PathBuf> {
    let mut roots: Vec<_> = env::var_os("FLYENV_DATA_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    #[cfg(target_os = "macos")]
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        roots.extend(["Library/PhpWebStudy", "Library/FlyEnv"].map(|sub| home.join(sub)));
    }
    #[cfg(target_os = "linux")]
    if let Some(config) = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    {
        roots.push(config.join("FlyEnv"));
    }
    #[cfg(windows)]
    if let Some(portable) = env::var_os("PORTABLE_EXECUTABLE_DIR").map(PathBuf::from) {
        roots.extend(["FlyEnv-Data", "PhpWebStudy-Data"].map(|s| portable.join(s)));
    }
    roots
}

#[cfg(unix)]
fn shellenv_cellars(output: &[u8]) -> Option<[PathBuf; 2]> {
    let text = std::str::from_utf8(output).ok()?;
    let literal = |key: &str| {
        let prefix = format!("export {key}=");
        let mut lines = text.lines().filter_map(|l| l.strip_prefix(&prefix));
        let value = lines.next()?.strip_prefix('"')?.strip_suffix("\";")?;
        let path = Path::new(value);
        (lines.next().is_none()
            && path.is_absolute()
            && !value
                .chars()
                .any(|c| c.is_control() || matches!(c, '$' | '\\' | '`' | '"')))
        .then(|| path.to_owned())
    };
    Some([
        literal("HOMEBREW_CELLAR")?,
        literal("HOMEBREW_PREFIX")?.join("Cellar"),
    ])
}

#[cfg(unix)]
fn homebrew_roots(bin: &Path, permit: &ScanPermit<'_>) -> io::Result<BTreeSet<PathBuf>> {
    use std::{process::Command, time::Duration};
    let mut roots = BTreeSet::new();
    let homebrew = bin
        .parent()
        .and_then(Path::parent)
        .map(|p| p.join("Library/Homebrew"));
    if bin.ends_with("bin/brew")
        && homebrew.is_some_and(|dir| {
            dir.join("brew.sh").is_file() && dir.join("cmd/shellenv.sh").is_file()
        })
    {
        permit.check()?;
        if let Ok(out) = permit.command_output(
            Command::new(bin).args(["shellenv", "bash"]),
            Duration::from_secs(8),
        ) && out.status.success()
            && let Some(dirs) = shellenv_cellars(&out.stdout)
        {
            roots.extend(dirs);
            return Ok(roots);
        }
    }
    for arg in ["--cellar", "--prefix"] {
        permit.check()?;
        if let Ok(out) = permit.command_output(Command::new(bin).arg(arg), Duration::from_secs(8))
            && out.status.success()
        {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let dir = Path::new(line.trim());
                if dir.is_absolute() {
                    roots.insert(if arg == "--prefix" {
                        dir.join("Cellar")
                    } else {
                        dir.to_owned()
                    });
                }
            }
        }
    }
    Ok(roots)
}

#[cfg(unix)]
fn cellars(path: &[PathBuf], permit: &ScanPermit<'_>) -> io::Result<BTreeSet<PathBuf>> {
    let mut prefixes = vec![
        PathBuf::from("/usr/local"),
        "/usr/local/Homebrew".into(),
        "/opt/homebrew".into(),
        "/opt/nanobrew".into(),
        "/opt/nanobrew/prefix".into(),
    ];
    if cfg!(target_os = "linux") {
        prefixes.push("/home/linuxbrew/.linuxbrew".into());
    }
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        prefixes.push(home.join(".nanobrew"));
        if cfg!(target_os = "linux") {
            prefixes.push(home.join(".linuxbrew"));
        }
    }
    prefixes.extend(env::var_os("HOMEBREW_PREFIX").map(PathBuf::from));
    let mut roots: BTreeSet<_> = prefixes
        .iter()
        .map(|prefix| prefix.join("Cellar"))
        .collect();
    roots.extend(env::var_os("HOMEBREW_CELLAR").map(PathBuf::from));
    let mut checked = BTreeSet::new();
    for dir in prefixes
        .iter()
        .map(|p| p.join("bin"))
        .chain(path.iter().cloned())
    {
        for name in ["brew", "nanobrew", "nb"] {
            permit.check()?;
            let path = dir.join(name);
            if name == "nb" && !dir.ends_with("nanobrew/bin") && !dir.ends_with(".nanobrew/bin") {
                continue;
            }
            let Some(bin) = executable(&path) else {
                continue;
            };
            for prefix in [dir.parent(), bin.parent().and_then(Path::parent)]
                .into_iter()
                .flatten()
            {
                roots.insert(prefix.join("Cellar"));
                if prefix.ends_with("Homebrew")
                    && let Some(base) = prefix.parent()
                {
                    roots.insert(base.join("Cellar"));
                }
            }
            if !checked.insert(bin.clone()) {
                continue;
            }
            roots.extend(homebrew_roots(&bin, permit)?);
        }
    }
    Ok(roots
        .into_iter()
        .filter_map(|dir| dir.canonicalize().ok())
        .collect())
}

fn existing_aliases(
    roots: &[PathBuf],
    executable_name: &str,
    permit: &ScanPermit<'_>,
) -> io::Result<BTreeMap<PathBuf, Vec<String>>> {
    let mut aliases: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for root in roots {
        let Ok(scripts) = fs::read_dir(root.join("alias")) else {
            continue;
        };
        for file in scripts.flatten() {
            permit.check()?;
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
                || !bin.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    if cfg!(windows) {
                        n.eq_ignore_ascii_case(executable_name)
                    } else {
                        n == executable_name
                    }
                })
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
    Ok(aliases)
}

pub fn discover(
    binary_name: &str,
    formula: &str,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
) -> io::Result<Vec<Candidate>> {
    let name = format!("{binary_name}{}", env::consts::EXE_SUFFIX);
    let mut search = Search {
        name: &name,
        bins: BTreeMap::new(),
        permit,
    };
    let roots = legacy_roots();
    if let Some(packages) = managed {
        for dir in directories(packages, permit)? {
            if dir
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(formula))
            {
                search.walk(&dir, "PoC", 1)?;
            }
        }
    }
    for root in &roots {
        search.walk(&root.join("app"), "FlyEnv", 2)?;
    }
    let path: Vec<_> = env::var_os("PATH")
        .map(|raw| env::split_paths(&raw).collect())
        .unwrap_or_default();
    #[cfg(unix)]
    {
        for cellar in cellars(&path, permit)? {
            for dir in directories(&cellar, permit)? {
                if dir
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().contains(formula))
                {
                    for installed in directories(&dir, permit)? {
                        search.walk(&installed, "Homebrew", 2)?;
                    }
                }
            }
        }
        search.walk(Path::new("/opt/local"), "MacPorts", 1)?;
        for dir in ["/", "/opt", "/usr", "/usr/local"] {
            search.walk(Path::new(dir), "System", 1)?;
        }
    }
    let mut active = None;
    for dir in path {
        permit.check()?;
        if let Some(bin) = executable(&dir.join(&name)) {
            active.get_or_insert_with(|| bin.clone());
            search.bins.entry(bin).or_insert("PATH");
        }
    }
    for dir in custom {
        search.walk(dir, "Custom", 1)?;
    }
    let mut aliases = existing_aliases(&roots, &name, permit)?;
    Ok(search
        .bins
        .into_iter()
        .map(|(bin, source)| {
            let parent = bin.parent().unwrap_or(&bin);
            let install_dir = parent
                .ancestors()
                .find(|ancestor| ancestor.ends_with("bin") || ancestor.ends_with("sbin"))
                .and_then(Path::parent)
                .unwrap_or(parent)
                .to_owned();
            Candidate {
                in_path: active.as_ref() == Some(&bin),
                aliases: aliases.remove(&bin).unwrap_or_default(),
                bin,
                install_dir,
                source,
            }
        })
        .collect())
}

pub fn version_components(version: &str) -> Option<Vec<u32>> {
    let parts: Option<Vec<_>> = version
        .split('.')
        .map(|s| {
            (s.len() <= 5 && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse().ok())
                .flatten()
        })
        .collect();
    parts.filter(|p| (2..=5).contains(&p.len()))
}

#[cfg(all(unix, test))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn alternate_brew_uses_both_roots_and_incomplete_shellenv_falls_back() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path();
        let bin = prefix.join("bin/brew");
        let library = prefix.join("Library/Homebrew");
        fs::create_dir_all(prefix.join("bin")).unwrap();
        fs::write(
            &bin,
            r#"#!/bin/sh
echo "$1" >> "$0.calls"
case "$1" in
shellenv) echo 'export HOMEBREW_PREFIX="/partial";'; echo 'export HOMEBREW_CELLAR="$UNKNOWN";';;
--prefix) echo /alternate-prefix;;
--cellar) echo /separate-cellar;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let control = crate::scan::ScanControl::default();
        let permit = control.start().unwrap();
        let expected = BTreeSet::from([
            PathBuf::from("/alternate-prefix/Cellar"),
            "/separate-cellar".into(),
        ]);
        assert_eq!(homebrew_roots(&bin, &permit).unwrap(), expected);
        fs::create_dir_all(library.join("cmd")).unwrap();
        fs::write(library.join("brew.sh"), "").unwrap();
        fs::write(library.join("cmd/shellenv.sh"), "").unwrap();
        assert_eq!(homebrew_roots(&bin, &permit).unwrap(), expected);
        assert_eq!(
            fs::read_to_string(bin.with_extension("calls")).unwrap(),
            "--cellar\n--prefix\nshellenv\n--cellar\n--prefix\n"
        );
        let good =
            b"export HOMEBREW_PREFIX=\"/alternate prefix\";\nexport HOMEBREW_CELLAR=\"/actual\";\n";
        assert_eq!(
            shellenv_cellars(good),
            Some(["/actual".into(), "/alternate prefix/Cellar".into()])
        );
        assert!(shellenv_cellars(b"export HOMEBREW_PREFIX=\"/tmp\";").is_none());
    }
}
