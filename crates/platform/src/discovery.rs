//! Bounded-depth filesystem discovery shared by installed-version providers.
//! Candidate identity is the live executable. Sources and PATH are annotations.
use crate::{discovery_env::DiscoveryEnvironment, scan::ScanPermit};
pub use flyenv_shared::directory_batch::DirectoryBatch;
use flyenv_shared::directory_batch::DirectoryListing;
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
};

pub struct Candidate {
    pub bin: PathBuf,
    pub install_dir: PathBuf,
    pub source: &'static str,
    pub in_path: bool,
    pub in_environment: bool,
    pub aliases: Vec<String>,
}

fn candidate(path: &Path, mode: Candidates) -> Option<PathBuf> {
    let real = path.canonicalize().ok()?;
    let meta = real.metadata().ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if matches!(mode, Candidates::Commands(_)) && meta.permissions().mode() & 0o111 == 0 {
            return None;
        }
    }
    meta.is_file().then_some(real)
}

fn listing(
    batch: &DirectoryBatch,
    root: &Path,
    permit: &ScanPermit<'_>,
) -> io::Result<Option<std::sync::Arc<DirectoryListing>>> {
    match batch.listing(root, || permit.check()) {
        Ok(list) => Ok(Some(list)),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::Interrupted | io::ErrorKind::TimedOut
            ) =>
        {
            Err(error)
        }
        // Optional roots can disappear or be unreadable. Failure is local to the
        // entrance and the batch leaves it eligible for another reader.
        Err(_) => {
            permit.check()?;
            Ok(None)
        }
    }
}

struct Search<'a, 'p> {
    mode: Candidates,
    name: &'a str,
    alternatives: &'a [&'a str],
    bins: BTreeMap<PathBuf, &'static str>,
    permit: &'a ScanPermit<'p>,
    batch: &'a DirectoryBatch,
    checked: BTreeMap<(PathBuf, bool), usize>,
}

impl Search<'_, '_> {
    fn walk(&mut self, root: &Path, source: &'static str, depth: usize) -> io::Result<()> {
        self.permit.check()?;
        let Ok(real) = root.canonicalize() else {
            return Ok(());
        };
        // A managed document must be the direct file published in its own
        // tree. Do not let a symlink consume another source's real path.
        let published = matches!(self.mode, Candidates::Documents) && source == "PoC";
        if published && real != root {
            return Ok(());
        }
        let restricted = cfg!(unix) && matches!(source, "MacPorts" | "System");
        #[cfg(unix)]
        if restricted && !trusted_system_path(&real) {
            return Ok(());
        }
        let identity = (real, restricted);
        if self
            .checked
            .get(&identity)
            .is_some_and(|covered| *covered >= depth)
        {
            self.batch.record_walk_skip();
            return Ok(());
        }
        let standard = [
            root.join(self.name),
            root.join("bin").join(self.name),
            root.join("sbin").join(self.name),
        ];
        for path in self
            .alternatives
            .iter()
            .map(|p| root.join(p))
            .chain(standard)
        {
            if let Some(bin) = candidate(&path, self.mode) {
                if published && path != bin {
                    continue;
                }
                #[cfg(unix)]
                if restricted && !trusted_system_path(&bin) {
                    continue;
                }
                self.bins.entry(bin).or_insert(source);
                self.checked.insert(identity, usize::MAX);
                return Ok(());
            }
        }
        if depth == 0 {
            self.checked.insert(identity, depth);
        } else if let Some(children) = listing(self.batch, root, self.permit)? {
            self.checked.insert(identity, depth);
            for child in children.directories() {
                self.walk(child, source, depth - 1)?;
            }
        }
        Ok(())
    }
}

// Automatic system-root discovery must not execute a program planted in a
// world-writable temporary directory (including one reached via a symlink).
#[cfg(unix)]
fn trusted_system_path(real: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    real.ancestors().all(|parent| {
        parent
            .metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o002 == 0)
    })
}

#[cfg(not(target_os = "macos"))]
fn legacy_roots() -> Vec<PathBuf> {
    let mut roots: Vec<_> = env::var_os("FLYENV_DATA_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .collect();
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

fn existing_aliases(
    roots: &[PathBuf],
    executable_name: &str,
    versioned: Option<fn(&str) -> bool>,
    batch: &DirectoryBatch,
    permit: &ScanPermit<'_>,
) -> io::Result<BTreeMap<PathBuf, Vec<String>>> {
    let mut aliases: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for root in roots {
        let Some(scripts) = listing(batch, &root.join("alias"), permit)? else {
            continue;
        };
        for path in scripts.files() {
            permit.check()?;
            let Ok(meta) = path.symlink_metadata() else {
                continue;
            };
            if !meta.is_file() || meta.len() > 8192 {
                continue;
            }
            let Ok(script) = fs::read_to_string(path) else {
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
                        n == executable_name || versioned.is_some_and(|accept| accept(n))
                    }
                })
            {
                continue;
            }
            if let Ok(bin) = bin.canonicalize() {
                let Some(name) = path.file_name() else {
                    continue;
                };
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

pub struct DiscoveryLayout<'a> {
    pub name: &'a str,
    pub formula: &'a str,
    pub alternatives: &'a [&'a str],
    pub system_roots: &'a [(&'a Path, &'static str)],
}

pub fn discover(
    binary_name: &str,
    formula: &str,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
    environment: &DiscoveryEnvironment,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    discover_with_layout(
        DiscoveryLayout {
            name: binary_name,
            formula,
            alternatives: &[],
            system_roots: &[],
        },
        managed,
        custom,
        permit,
        environment,
        batch,
    )
}
pub fn discover_with_layout(
    layout: DiscoveryLayout<'_>,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
    environment: &DiscoveryEnvironment,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    discover_with_port_binaries(layout, managed, custom, permit, environment, batch, None)
}

/// Some MacPorts interpreters share a bin directory without an unversioned link.
pub fn discover_with_port_binaries(
    layout: DiscoveryLayout<'_>,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
    environment: &DiscoveryEnvironment,
    batch: &DirectoryBatch,
    versioned: Option<fn(&str) -> bool>,
) -> io::Result<Vec<Candidate>> {
    discover_candidates(
        layout,
        managed,
        custom,
        permit,
        environment,
        batch,
        Candidates::Commands(versioned),
    )
}

/// File-based version providers inspect data without executing the file.
/// An interpreter may read a document even if the shell cannot launch it.
pub fn discover_documents(
    layout: DiscoveryLayout<'_>,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
    environment: &DiscoveryEnvironment,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    discover_candidates(
        layout,
        managed,
        custom,
        permit,
        environment,
        batch,
        Candidates::Documents,
    )
}

#[derive(Clone, Copy)]
enum Candidates {
    Commands(Option<fn(&str) -> bool>),
    Documents,
}

fn discover_candidates(
    layout: DiscoveryLayout<'_>,
    managed: Option<&Path>,
    custom: &[PathBuf],
    permit: &ScanPermit<'_>,
    environment: &DiscoveryEnvironment,
    batch: &DirectoryBatch,
    mode: Candidates,
) -> io::Result<Vec<Candidate>> {
    let versioned = match mode {
        Candidates::Commands(filter) => filter,
        Candidates::Documents => None,
    };
    let DiscoveryLayout {
        name: binary_name,
        formula,
        alternatives,
        system_roots,
    } = layout;
    #[cfg(not(unix))]
    let _ = (environment, system_roots);
    let name = format!("{binary_name}{}", env::consts::EXE_SUFFIX);
    let mut search = Search {
        mode,
        name: &name,
        alternatives,
        checked: BTreeMap::new(),
        batch,
        bins: BTreeMap::new(),
        permit,
    };
    #[cfg(target_os = "macos")]
    let roots: Vec<_> = crate::paths::ServerPaths::current()
        .into_iter()
        .map(|paths| paths.run.clone())
        .collect();
    #[cfg(not(target_os = "macos"))]
    let roots = legacy_roots();
    if let Some(packages) = managed
        && let Some(entries) = listing(batch, packages, permit)?
    {
        for dir in entries.directories() {
            // Managed archives can be named after the executable, independently
            // of the Homebrew formula used to match Cellar directories.
            if dir.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n.starts_with(formula)
                    || n.strip_prefix(binary_name)
                        .is_some_and(|s| s.starts_with('-'))
            }) {
                search.walk(dir, "PoC", 1)?;
            }
        }
    }
    for root in &roots {
        search.walk(&root.join("app"), "FlyEnv", 2)?;
    }
    let path = batch.search_path();
    let directories = path.directories(|| permit.check())?;
    #[cfg(unix)]
    {
        for cellar in environment.roots_after_observation(permit)?.iter() {
            let Some(formulas) = listing(batch, cellar, permit)? else {
                continue;
            };
            for dir in formulas.directories() {
                if dir
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().contains(formula))
                {
                    let Some(versions) = listing(batch, dir, permit)? else {
                        continue;
                    };
                    for installed in versions.directories() {
                        search.walk(installed, "Homebrew", 2)?;
                    }
                }
            }
        }
        for (root, source) in system_roots {
            search.walk(root, source, 1)?;
        }
        search.walk(Path::new("/opt/local"), "MacPorts", 1)?;
        if let Some(accept) = versioned
            && let Some(entries) = listing(batch, Path::new("/opt/local/bin"), permit)?
        {
            for path in entries.files_and_links() {
                permit.check()?;
                if path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(accept)
                    && let Some(real) = candidate(path, Candidates::Commands(None))
                    && trusted_system_path(&real)
                {
                    search.bins.entry(real).or_insert("MacPorts");
                }
            }
        }
        for dir in ["/", "/opt", "/usr", "/usr/local"] {
            search.walk(Path::new(dir), "System", 1)?;
        }
    }
    let mut active = None;
    for dir in path.entries() {
        permit.check()?;
        if let Some(bin) = candidate(&dir.join(&name), Candidates::Commands(None)) {
            active.get_or_insert_with(|| bin.clone());
            search.bins.entry(bin).or_insert("PATH");
        }
    }
    for dir in custom {
        search.walk(dir, "Custom", 1)?;
    }
    let mut aliases = existing_aliases(&roots, &name, versioned, batch, permit)?;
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
                in_environment: directories.contains(parent),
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

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn visited_directory_preserves_source_depth_and_separate_module_rules() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        let nested = root.join("package/bin");
        fs::create_dir_all(&nested).unwrap();
        for name in ["nginx", "redis-server"] {
            fs::write(nested.join(name), "").unwrap();
            fs::set_permissions(nested.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let alias = tmp.path().join("alias");
        symlink(&root, &alias).unwrap();
        symlink(&root, root.join("cycle")).unwrap();
        let control = crate::scan::ScanControl::default();
        let permit = control.start().unwrap();
        let batch = DirectoryBatch::default();
        for name in ["nginx", "redis-server"] {
            let mut search = Search {
                mode: Candidates::Commands(None),
                name,
                alternatives: &[],
                permit: &permit,
                batch: &batch,
                checked: BTreeMap::new(),
                bins: BTreeMap::new(),
            };
            search.walk(&alias, "FlyEnv", 0).unwrap();
            assert!(search.bins.is_empty());
            search.walk(&root, "Homebrew", 1).unwrap();
            search.walk(&alias, "Custom", 1).unwrap();
            assert_eq!(search.bins.len(), 1);
            assert_eq!(
                search.bins.get(&nested.join(name).canonicalize().unwrap()),
                Some(&"Homebrew")
            );
        }
        let stats = batch.stats();
        eprintln!(
            "two modules, aliases/cycle and differing depths: reads={} hits={} walk_skips={}",
            stats.reads, stats.hits, stats.walk_skips
        );
        assert_eq!((stats.reads, stats.hits), (1, 1));
        assert!(stats.walk_skips >= 4);
    }
}
