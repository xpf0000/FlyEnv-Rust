use super::{
    Error, LanguageProjects, ModuleManifest, ModuleOperation, ProjectSource, Projects, Result,
    Source, project_manifest,
};
use crate::{swoole_probe, swoole_project};
use flyenv_platform::{
    discovery::{
        Candidate,
        windows::{self, Layout, probe},
    },
    scan::ScanPermit,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct SwooleCli;
impl Source for SwooleCli {
    const MODULE: ModuleManifest = project_manifest("swoole-cli");
    const FILE: &'static str = "swoole-cli.exe";
    const RULE: &'static str = "swoole-cli/windows-version/1";
    fn candidates(
        root: &Path,
        dirs: &[PathBuf],
        permit: &ScanPermit<'_>,
        batch: &DirectoryBatch,
    ) -> Result<Vec<Candidate>> {
        let layout = Layout {
            alternatives: &["bin/swoole-cli.exe", "swoole-cli.exe"],
            ..Default::default()
        };
        Ok(windows::search(
            Self::FILE,
            dirs,
            root,
            layout,
            permit,
            batch,
        )?)
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        let ini = bin.with_file_name("php.ini");
        swoole_probe::detect(
            permit,
            || probe(bin),
            ini.try_exists()?.then_some(ini.as_path()),
        )
    }
    fn detect(
        cache: &VersionCache,
        permit: &ScanPermit<'_>,
        candidate: &Candidate,
        root: &Path,
    ) -> Result<(String, Fingerprint)> {
        permit.check()?;
        initialize(root, &candidate.bin)?;
        swoole_probe::probe(cache, permit, &candidate.bin, Self::RULE, || {
            probe(&candidate.bin)
        })
    }
}

impl ProjectSource for SwooleCli {
    fn prepare(projects: LanguageProjects) -> LanguageProjects {
        projects
            .with_quick_environment()
            .with_row_preparation(swoole_project::prepare)
    }
    fn operations(_: &Projects<Self>) -> Vec<ModuleOperation<'_>> {
        vec![ModuleOperation::new(
            "inspectProject",
            swoole_project::inspect,
        )]
    }
}

// The scan may fill missing runtime files in the current managed app tree.
// Never replace an edited config or follow an existing link. A custom or
// imported path is a discovery source, not permission to write into it.
fn publish(path: &Path, write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> Result<()> {
    match path.symlink_metadata() {
        Ok(info) if info.file_type().is_file() && path.canonicalize()? == path => return Ok(()),
        Ok(_) => return Err(Error::new("ownership", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error.into()),
    }
    let mut temp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| Error::new("path", path.display()))?,
    )?;
    write(temp.as_file_mut())?;
    temp.persist_noclobber(path).map_err(|error| error.error)?;
    Ok(())
}

fn initialize(data: &Path, bin: &Path) -> Result<()> {
    let managed = data.join("app/swoole-cli");
    if !bin.starts_with(&managed) {
        return Ok(());
    }
    let dir = bin
        .parent()
        .ok_or_else(|| Error::new("path", bin.display()))?;
    if bin.canonicalize()? != bin
        || managed.canonicalize()? != managed
        || dir.canonicalize()? != dir
    {
        return Err(Error::new("ownership", bin.display()));
    }
    let cert = dir.join("cacert.pem");
    let value = cert
        .to_str()
        .filter(|s| !s.contains(['"', '\r', '\n']))
        .ok_or_else(|| Error::new("path", cert.display()))?;
    let ini = include_str!("../swoole.ini").replace("${certFile}", &windows::external_path(value));
    publish(&dir.join("php.exe"), |out| {
        io::copy(&mut fs::File::open(bin)?, out).map(drop)
    })?;
    publish(&dir.join("php.ini"), |out| out.write_all(ini.as_bytes()))?;
    publish(&dir.join("php-fpm.conf"), |out| {
        out.write_all(include_bytes!("../swoole-fpm.conf"))
    })
}

#[test]
fn managed_scan_only_repairs_missing_siblings() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    for child in ["custom", "app/swoole-cli-other/1", "app/swoole-cli/1/bin"] {
        let dir = root.join(child);
        fs::create_dir_all(&dir).unwrap();
        let bin = dir.join(SwooleCli::FILE);
        fs::write(&bin, b"runtime").unwrap();
        initialize(&root, &bin).unwrap();
        if child != "app/swoole-cli/1/bin" {
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
            continue;
        }
        assert_eq!(fs::read(dir.join("php.exe")).unwrap(), b"runtime");
        assert!(
            fs::read_to_string(dir.join("php.ini"))
                .unwrap()
                .contains("cacert.pem")
        );
        assert!(dir.join("php-fpm.conf").is_file());
        assert!(!dir.join("composer").exists() && !dir.join("cacert.pem").exists());
        fs::write(dir.join("php.ini"), b"user-edit").unwrap();
        fs::remove_file(dir.join("php.exe")).unwrap();
        initialize(&root, &bin).unwrap();
        assert_eq!(fs::read(dir.join("php.ini")).unwrap(), b"user-edit");
        assert!(dir.join("php.exe").is_file());
    }
}

#[cfg(all(test, unix))]
#[test]
fn a_noncanonical_application_root_can_repair_its_own_launcher_only() {
    use flyenv_platform::version_cache::VersionCache;
    use std::sync::Arc;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("app");
    fs::create_dir_all(&base).unwrap();
    let raw = base.join("..");
    let dir = raw.join("app/swoole-cli/8/bin");
    fs::create_dir_all(&dir).unwrap();
    let bin = dir.join(SwooleCli::FILE);
    fs::write(&bin, b"not a program").unwrap();
    let module = Projects::<SwooleCli>::new(
        &raw,
        Arc::new(VersionCache::new(temp.path().join("cache"))),
        Arc::new(|| Ok(true)),
    )
    .unwrap();
    // The deliberately invalid probe cannot select a row. The original
    // preparation still precedes version detection and does not need a hit.
    let _ = module.discover();
    assert_eq!(fs::read(dir.join("php.exe")).unwrap(), b"not a program");
}
