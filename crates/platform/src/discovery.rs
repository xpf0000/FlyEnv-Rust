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
        if !matches!(mode, Candidates::Documents) && meta.permissions().mode() & 0o111 == 0 {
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

mod version_order;
use version_order::VersionOrder;

struct Coverage {
    depth: usize,
    visit: Option<usize>,
}

struct Search<'a, 'p> {
    mode: Candidates,
    name: &'a str,
    alternatives: &'a [&'a str],
    bins: BTreeMap<PathBuf, &'static str>,
    order: Option<VersionOrder>,
    permit: &'a ScanPermit<'p>,
    batch: &'a DirectoryBatch,
    checked: BTreeMap<(PathBuf, bool), Coverage>,
}

impl Search<'_, '_> {
    fn walk(&mut self, root: &Path, source: &'static str, depth: usize) -> io::Result<()> {
        self.visit(root, source, depth, None)
    }

    fn visit(
        &mut self,
        root: &Path,
        source: &'static str,
        depth: usize,
        parent: Option<usize>,
    ) -> io::Result<()> {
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
        let previous = self.checked.get(&identity);
        let visit = self.order.as_mut().map(|order| {
            let id = order.enter(
                previous.and_then(|entry| entry.visit),
                parent,
                source,
                depth,
            );
            if previous.is_none()
                && let Some(other) = self.checked.get(&(identity.0.clone(), !restricted))
                && let Some(earlier) = other.visit
            {
                order.same_directory(earlier, id);
            }
            id
        });
        if previous.is_some_and(|entry| entry.depth >= depth) {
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
                if let (Some(order), Some(id)) = (&mut self.order, visit) {
                    order.found(id, &bin);
                }
                self.bins.entry(bin).or_insert(source);
                self.checked.insert(
                    identity,
                    Coverage {
                        depth: usize::MAX,
                        visit,
                    },
                );
                return Ok(());
            }
        }
        if depth == 0 {
            self.checked.insert(identity, Coverage { depth, visit });
        } else if let Some(children) = listing(self.batch, root, self.permit)? {
            self.checked.insert(identity, Coverage { depth, visit });
            for child in children.directories() {
                self.visit(child, source, depth - 1, visit)?;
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

/// The original scanner and the verified selection writer must agree on
/// single-file installations as well as nested bin and sbin layouts.
pub fn installation_directory(bin: &Path) -> &Path {
    let parent = bin.parent().unwrap_or(bin);
    parent
        .ancestors()
        .find(|ancestor| ancestor.ends_with("bin") || ancestor.ends_with("sbin"))
        .and_then(Path::parent)
        .unwrap_or(parent)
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

/// versionFilterSame reverses first encounters before the stable version
/// sort. Only providers using that sequence opt in to this tie order.
pub fn discover_for_version_sort(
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
        Candidates::VersionCommands,
    )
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
    VersionCommands,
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
        Candidates::VersionCommands | Candidates::Documents => None,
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
        order: matches!(mode, Candidates::VersionCommands).then(VersionOrder::default),
        permit,
    };
    let roots: Vec<_> = crate::paths::ServerPaths::current()
        .into_iter()
        .map(|paths| paths.run.clone())
        .collect();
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
        let cellars = if search.order.is_some() {
            environment.version_roots_after_observation(permit)?
        } else {
            environment.roots_after_observation(permit)?
        };
        for cellar in cellars.iter() {
            let Some(formulas) = listing(batch, cellar, permit)? else {
                continue;
            };
            for dir in formulas.directories() {
                let matches = if search.order.is_some() {
                    dir.to_string_lossy().contains(formula)
                } else {
                    dir.file_name()
                        .is_some_and(|n| n.to_string_lossy().contains(formula))
                };
                if matches {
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
        if search.order.is_some() {
            // Version.ts visits /usr/local only via a matching parent,
            // an explicit root, or the first command on PATH.
            for dir in ["/", "/opt", "/opt/local", "/usr"] {
                let source = if dir == "/opt/local" {
                    "MacPorts"
                } else {
                    "System"
                };
                search.walk(Path::new(dir), source, 1)?;
            }
        } else {
            search.walk(Path::new("/opt/local"), "MacPorts", 1)?;
        }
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
        if search.order.is_none() {
            for dir in ["/", "/opt", "/usr", "/usr/local"] {
                search.walk(Path::new(dir), "System", 1)?;
            }
        }
    }
    let mut active = None;
    for dir in path.entries() {
        permit.check()?;
        if let Some(bin) = candidate(&dir.join(&name), Candidates::Commands(None)) {
            active.get_or_insert_with(|| bin.clone());
            if search.order.is_some() {
                // which returns the first command. Its resolved parent is
                // searched by the same rules as a custom installation.
                if let Some(parent) = bin.parent() {
                    search.walk(parent, "PATH", 1)?;
                }
                if cfg!(unix) {
                    break;
                }
            } else {
                search.bins.entry(bin).or_insert("PATH");
            }
        }
    }
    for dir in custom {
        search.walk(dir, "Custom", 1)?;
    }
    let mut aliases = existing_aliases(&roots, &name, versioned, batch, permit)?;
    let candidate = |(bin, source): (PathBuf, &'static str)| {
        let parent = bin.parent().unwrap_or(&bin);
        let install_dir = installation_directory(&bin).to_owned();
        Candidate {
            in_path: active.as_ref() == Some(&bin),
            in_environment: directories.contains(parent),
            aliases: aliases.remove(&bin).unwrap_or_default(),
            bin,
            install_dir,
            source,
        }
    };
    Ok(if let Some(order) = search.order {
        order
            .finish(search.bins)
            .into_iter()
            .map(candidate)
            .collect()
    } else {
        search.bins.into_iter().map(candidate).collect()
    })
}

/// Extract a dotted release number from a command banner. The caller decides
/// which stream, exit statuses and labels its tool accepts.
pub fn version_in_banner<'a>(output: &'a str, label: &str) -> Option<&'a str> {
    output.match_indices(label).find_map(|(index, _)| {
        let tail = &output[index + label.len()..];
        let number = tail
            .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
            .next()?
            .trim_end_matches('.');
        version_components(number).map(|_| number)
    })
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

/// The desktop comparator treats missing trailing numeric segments as zero.
/// Leave the actual version string and the validation grammar unchanged.
pub fn padded_version_key(version: &str) -> Option<[u32; 5]> {
    let parts = version_components(version)?;
    let mut key = [0; 5];
    key[..parts.len()].copy_from_slice(&parts);
    Some(key)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn custom_alias_ranks_as_first_seen_but_keeps_its_verified_source() {
        let folder = tempfile::tempdir().unwrap();
        let app = folder.path().join("app");
        let other = folder.path().join("other");
        for dir in [app.join("a"), other.clone()] {
            fs::create_dir_all(&dir).unwrap();
            let bin = dir.join("meilisearch");
            fs::write(&bin, "").unwrap();
            fs::set_permissions(bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let alias = folder.path().join("alias");
        symlink(&app, &alias).unwrap();
        let control = crate::scan::ScanControl::default();
        let permit = control.start().unwrap();
        let batch = DirectoryBatch::default();
        let mut search = Search {
            mode: Candidates::VersionCommands,
            name: "meilisearch",
            alternatives: &[],
            permit: &permit,
            batch: &batch,
            checked: BTreeMap::new(),
            bins: BTreeMap::new(),
            order: Some(VersionOrder::default()),
        };
        search.walk(&app, "FlyEnv", 2).unwrap();
        search.walk(&alias, "Custom", 1).unwrap();
        search.walk(&other, "Custom", 1).unwrap();
        search.walk(&app.join("a"), "Custom", 1).unwrap();
        let a = app.join("a/meilisearch").canonicalize().unwrap();
        let b = other.join("meilisearch").canonicalize().unwrap();
        assert_eq!(search.bins.len(), 2);
        assert_eq!(search.bins[&a], "FlyEnv");
        assert_eq!(search.bins[&b], "Custom");
        assert_eq!(
            search.order.unwrap().finish(search.bins),
            [(b, "Custom"), (a, "FlyEnv")]
        );
    }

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
                order: None,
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

pub mod windows;
