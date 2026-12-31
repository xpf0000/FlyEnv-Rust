//! The Windows manager searches a literal file (including .phar and .bat).
//! Resolve only the matching PATH hits, never run a search result to find it.
use super::*;
use std::process::{Command, Output};

/// A verbatim path from canonicalize() is not a portable INI or shell path.
/// In particular a UNC path needs both leading separators in its visible form.
pub fn external_path(text: &str) -> String {
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        text.strip_prefix(r"\\?\").unwrap_or(text).to_owned()
    }
}

/// Match the namespace returned by canonicalize without following links,
/// opening offline drives, or accepting a device/relative path as a file.
/// This is a representation change only. Callers still check the live
/// installation, file identity and directory before every operation.
#[cfg(any(windows, test))]
pub fn stored_path(text: &str) -> Option<String> {
    let mut path = text.replace('/', r"\");
    let drive =
        path.as_bytes().get(1..3) == Some(b":\\") && path.as_bytes()[0].is_ascii_alphabetic();
    if drive {
        path[..1].make_ascii_uppercase();
        if path.len() == 3 {
            return Some(format!(r"\\?\{path}"));
        }
    }
    let path = path.trim_end_matches('\\');
    crate::windows_paths::normalized(path)?;
    if let Some(share) = path.strip_prefix(r"\\") {
        Some(format!(r"\\?\UNC\{share}"))
    } else {
        Some(format!(r"\\?\{path}"))
    }
}

#[test]
fn stored_project_paths_only_change_the_windows_namespace() {
    for (plain, expected) in [
        ("d:/SDK/bun.exe", r"\\?\D:\SDK\bun.exe"),
        ("E:/", r"\\?\E:\"),
        (
            "//server/share/Project Dir/",
            r"\\?\UNC\server\share\Project Dir",
        ),
    ] {
        assert_eq!(stored_path(plain).as_deref(), Some(expected));
    }
    for input in [
        r"D:rel",
        r"D:\a\..\b",
        r"D:\COM1",
        r"\\.\D:\a",
        r"\\?\C:\a",
        r"\tmp",
        "",
    ] {
        assert!(stored_path(input).is_none(), "{input}");
    }
}

#[test]
fn external_windows_paths_keep_drive_and_share_roots() {
    assert_eq!(
        external_path(r"\\?\C:\PHP\cacert.pem"),
        r"C:\PHP\cacert.pem"
    );
    assert_eq!(
        external_path(r"\\?\UNC\server\share\PHP\cacert.pem"),
        r"\\server\share\PHP\cacert.pem"
    );
    assert_eq!(external_path(r"\\server\share\CA"), r"\\server\share\CA");
}

/// Match the Windows version worker's cwd, hidden console and refreshed
/// machine/user variables. Callers supply the original literal probe flags.
pub fn probe(bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    if let Some(directory) = bin.parent() {
        cmd.current_dir(directory);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.envs(crate::windows_environment::snapshot().iter())
            .creation_flags(0x0800_0000);
    }
    cmd
}

/// A version can be printed to either stream. Preserve the process result.
pub fn version_output(mut output: Output) -> Output {
    output.stdout.append(&mut output.stderr);
    output
}

pub fn installations(
    name: &str,
    custom: &[PathBuf],
    root: &Path,
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    installations_with_packages(name, custom, root, None, permit, batch)
}

pub fn installations_with_packages(
    name: &str,
    custom: &[PathBuf],
    root: &Path,
    packages: Option<(&Path, &str)>,
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    search(
        name,
        custom,
        root,
        Layout {
            packages,
            alternatives: &[],
        },
        permit,
        batch,
    )
}

#[derive(Default)]
pub struct Layout<'a> {
    pub packages: Option<(&'a Path, &'a str)>,
    pub alternatives: &'a [&'a str],
}

/// The per-module installers also use these directories to locate nested
/// managed SDKs. Discovery of a legacy tree confers no permission to write.
pub fn data_roots(root: &Path) -> impl Iterator<Item = PathBuf> {
    #[cfg(windows)]
    let roots = (crate::paths::is_desktop_profile(root)
        || env::var_os("FLYENV_DATA_ROOT").is_some_and(|p| !p.is_empty()))
    .then(|| crate::paths::ServerPaths::current().ok())
    .flatten()
    .map(|p| p.run.clone());
    #[cfg(not(windows))]
    let roots = Vec::new();
    std::iter::once(root.to_owned())
        .chain(roots)
        .filter(|p| p.is_absolute())
}

pub fn search(
    name: &str,
    custom: &[PathBuf],
    root: &Path,
    layout: Layout<'_>,
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    #[cfg(windows)]
    let path = {
        let environment = crate::windows_environment::snapshot();
        environment
            .get("path")
            .into_iter()
            .flat_map(env::split_paths)
            .filter(|entry| entry.is_absolute())
            .collect()
    };
    #[cfg(not(windows))]
    let path = vec![];
    collect(name, custom, layout, path, data_roots(root), permit, batch)
}

fn collect(
    name: &str,
    custom: &[PathBuf],
    layout: Layout<'_>,
    path: Vec<PathBuf>,
    roots: impl Iterator<Item = PathBuf>,
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> io::Result<Vec<Candidate>> {
    let mut search = Search {
        name,
        mode: Candidates::Documents,
        alternatives: layout.alternatives,
        checked: BTreeMap::new(),
        bins: BTreeMap::new(),
        order: None,
        batch,
        permit,
    };
    // Preserve the module's existing private package source alongside
    // the original custom, PATH and FlyEnv app directories.
    if let Some((folder, prefix)) = layout.packages
        && let Some(entries) = listing(batch, folder, permit)?
    {
        for dir in entries.directories() {
            if dir
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
            {
                search.walk(dir, "PoC", 1)?;
            }
        }
    }
    for dir in custom {
        if dir.is_absolute() {
            search.walk(dir, "Custom", 1)?;
        }
    }
    let mut active = None;
    let mut in_path = std::collections::BTreeSet::new();
    for dir in path {
        permit.check()?;
        if let Some(bin) = candidate(&dir.join(name), Candidates::Documents)
            && let Some(parent) = bin.parent()
        {
            active.get_or_insert_with(|| bin.clone());
            in_path.insert(bin.clone());
            search.walk(parent, "PATH", 1)?;
            search.bins.entry(bin).or_insert("PATH");
        }
    }
    for root in roots {
        if root.is_absolute() {
            search.walk(&root.join("app"), "FlyEnv", 2)?;
        }
    }
    Ok(search
        .bins
        .into_iter()
        .map(|(bin, source)| {
            let install_dir = installation_root(&bin).unwrap_or(&bin).to_owned();
            Candidate {
                install_dir,
                source,
                in_path: active.as_ref() == Some(&bin),
                in_environment: in_path.contains(&bin),
                aliases: vec![],
                bin,
            }
        })
        .collect())
}

/// FlyEnv Fn.fetchPathByBin uses the closest literal bin or sbin segment.
/// A folder named BIN is an ordinary folder in that algorithm.
pub fn installation_root(bin: &Path) -> Option<&Path> {
    let parent = bin.parent()?;
    Some(
        parent
            .ancestors()
            .find(|dir| {
                dir.file_name()
                    .is_some_and(|name| name == "bin" || name == "sbin")
            })
            .and_then(Path::parent)
            .unwrap_or(parent),
    )
}

#[derive(Clone, Copy)]
#[repr(u16)]
pub enum PeMachine {
    Amd64 = 0x8664,
    Arm64 = 0xaa64,
}

/// Check the PE signature, machine and executable characteristics before
/// running an official Windows release. A DLL is not a foreground program.
pub fn matches_executable(path: &Path, expected: PeMachine) -> io::Result<bool> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path)?;
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos)?;
    if dos[..2] != *b"MZ" {
        return Ok(false);
    }
    let offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]);
    if offset < 64 || u64::from(offset) + 26 > file.metadata()?.len() {
        return Ok(false);
    }
    file.seek(SeekFrom::Start(u64::from(offset)))?;
    let mut header = [0; 26];
    file.read_exact(&mut header)?;
    let machine = u16::from_le_bytes([header[4], header[5]]);
    let flags = u16::from_le_bytes([header[22], header[23]]);
    Ok(header[..4] == *b"PE\0\0"
        && machine == expected as u16
        && flags & 0x2002 == 2
        && header[24..26] == [0x0b, 2])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_bin_segment_and_native_packages_are_kept() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().canonicalize().unwrap();
        for (relative, expected) in [
            ("pkg/bin/nested/node.exe", "pkg"),
            ("pkg/bin/arch/sbin/nested/node.exe", "pkg/bin/arch"),
            ("pkg/BIN/node.exe", "pkg/BIN"),
            ("pkg/tools/node.exe", "pkg/tools"),
        ] {
            assert_eq!(
                installation_root(&base.join(relative)),
                Some(base.join(expected).as_path())
            );
        }
        let packages = base.join("packages");
        for child in ["go-1.20", "foreign"] {
            let dir = packages.join(child).join("bin");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("go.exe"), b"no execution").unwrap();
        }
        let scan = crate::scan::ScanControl::default();
        let found = collect(
            "go.exe",
            &[],
            Layout {
                packages: Some((&packages, "go")),
                ..Default::default()
            },
            vec![],
            std::iter::empty(),
            &scan.start().unwrap(),
            &DirectoryBatch::default(),
        )
        .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].source, "PoC");
        assert_eq!(found[0].install_dir, packages.join("go-1.20"));
    }

    #[test]
    fn version_worker_uses_the_binary_directory_and_both_output_streams() {
        let bin = std::env::temp_dir().join("FlyEnv 2/bin/gradle.bat");
        let cmd = probe(&bin);
        assert_eq!(cmd.get_current_dir(), bin.parent());
        assert_eq!(cmd.get_program(), bin);
        let output = version_output(Output {
            status: Default::default(),
            stdout: b"Gradle ".to_vec(),
            stderr: b"9.0.0\r\n".to_vec(),
        });
        assert_eq!(output.stdout, b"Gradle 9.0.0\r\n");
    }
    #[test]
    fn literal_manager_names_custom_path_app_depth_and_real_directory_deduplication() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for name in ["composer.phar", "gradle.bat", "erl.exe", "php-cgi.exe"] {
            let dir = root.join(name);
            for child in [
                "custom/v1/bin",
                "custom/too/deep",
                "path",
                "app/type/v2/sbin",
                "app/too/much/depth",
            ] {
                let parent = dir.join(child);
                fs::create_dir_all(&parent).unwrap();
                fs::write(parent.join(name), b"not executed").unwrap();
            }
            let batch = DirectoryBatch::default();
            let scan = crate::scan::ScanControl::default();
            let permit = scan.start().unwrap();
            let found = collect(
                name,
                &[dir.join("custom")],
                Layout::default(),
                vec![dir.join("path"), dir.join("custom/v1/bin")],
                std::iter::once(dir.clone()),
                &permit,
                &batch,
            )
            .unwrap();
            assert_eq!(found.len(), 3);
            let custom = found.iter().find(|i| i.source == "Custom").unwrap();
            assert_eq!(custom.install_dir, dir.join("custom/v1"));
            assert!(custom.in_environment && !custom.in_path);
            assert_eq!(
                found.iter().find(|i| i.in_path).unwrap().bin,
                dir.join("path").join(name)
            );
            assert_eq!(
                found
                    .iter()
                    .find(|i| i.source == "FlyEnv")
                    .unwrap()
                    .install_dir,
                dir.join("app/type/v2")
            );
        }
    }
}
