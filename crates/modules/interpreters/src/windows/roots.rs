use super::{Flutter, Rust, Source};
use flyenv_platform::{
    discovery::{
        Candidate,
        windows::{self, Layout, data_roots},
    },
    scan::ScanPermit,
    version_cache::Fingerprint,
};
use flyenv_shared::{Result, directory_batch::DirectoryBatch};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

// A Unix fixture must not accidentally probe a developer's real SDK.
#[cfg(not(windows))]
fn configured(_: &str) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn configured(name: &str) -> Option<PathBuf> {
    let value = flyenv_platform::windows_environment::snapshot()
        .iter()
        .find_map(|(key, value)| key.eq_ignore_ascii_case(name).then(|| value.to_owned()))
        .or_else(|| std::env::var(name).ok())?;
    let path = PathBuf::from(value.trim());
    path.is_absolute().then_some(path)
}

fn children(dir: &Path, permit: &ScanPermit<'_>, batch: &DirectoryBatch) -> Result<Vec<PathBuf>> {
    permit.check()?;
    let Ok(list) = batch.listing(dir, || permit.check()) else {
        permit.check()?;
        return Ok(vec![]);
    };
    Ok(list.directories().map(Path::to_path_buf).collect())
}

pub(super) fn rust(
    root: &Path,
    dirs: &[PathBuf],
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> Result<Vec<Candidate>> {
    let mut extra = dirs.to_vec();
    for data in data_roots(root) {
        extra.extend(children(&data.join("app/rust"), permit, batch)?);
    }
    let home = configured("USERPROFILE");
    if let Some(rustup) =
        configured("RUSTUP_HOME").or_else(|| home.as_ref().map(|p| p.join(".rustup")))
    {
        extra.extend(children(&rustup.join("toolchains"), permit, batch)?);
    }
    let cargo = configured("CARGO_HOME").or_else(|| home.map(|p| p.join(".cargo")));
    let dispatcher = cargo.and_then(|p| Fingerprint::read(&p.join("bin/rustup.exe")).ok());
    let mut rows = windows::installations(Rust::FILE, &extra, root, permit, batch)?;
    rows.retain(|row| !is_proxy(&row.bin, dispatcher.as_ref()));
    Ok(rows)
}

fn is_proxy(bin: &Path, dispatcher: Option<&Fingerprint>) -> bool {
    if bin
        .file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case("rustup.exe"))
    {
        return true;
    }
    let Ok(id) = Fingerprint::read(bin) else {
        return true;
    };
    dispatcher == Some(&id)
        || Fingerprint::read(&bin.with_file_name("rustup.exe"))
            .ok()
            .as_ref()
            == Some(&id)
}

pub(super) fn flutter(
    root: &Path,
    dirs: &[PathBuf],
    permit: &ScanPermit<'_>,
    batch: &DirectoryBatch,
) -> Result<Vec<Candidate>> {
    let mut extra: Vec<PathBuf> = configured("FLUTTER_ROOT").into_iter().collect();
    if let Some(home) = configured("USERPROFILE") {
        extra.extend(
            [
                "development/flutter",
                "flutter",
                "scoop/apps/flutter/current",
                "AppData/Local/Flutter",
            ]
            .map(|s| home.join(s)),
        );
    }
    extra.extend_from_slice(dirs);
    for data in data_roots(root) {
        let mut managed = children(&data.join("app"), permit, batch)?;
        managed.retain(|p| {
            p.file_name()
                .is_some_and(|s| s.to_string_lossy().starts_with("static-flutter-"))
        });
        managed.sort_by(|a, b| b.cmp(a));
        extra.extend(managed);
    }
    let mut seen = BTreeSet::new();
    extra.retain(|p| seen.insert(p.clone()));
    let layout = Layout {
        alternatives: &["flutter.bat", "bin/flutter.bat", "flutter/bin/flutter.bat"],
        ..Default::default()
    };
    Ok(windows::search(
        Flutter::FILE,
        &extra,
        root,
        layout,
        permit,
        batch,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn rustup_hardlinks_cannot_be_selected_as_fixed_compilers() {
        let root = tempfile::tempdir().unwrap();
        let exe = root.path().join("rustc.exe");
        fs::write(&exe, b"dispatcher").unwrap();
        fs::hard_link(&exe, root.path().join("rustup.exe")).unwrap();
        assert!(is_proxy(&exe, None));
        fs::remove_file(&exe).unwrap();
        fs::write(&exe, b"standalone").unwrap();
        assert!(!is_proxy(&exe, None));
    }
}
