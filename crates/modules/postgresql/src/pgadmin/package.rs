use super::*;
use flyenv_core::files::checked_private_file;
use flyenv_platform::command::isolated_output;
use std::{ffi::OsStr, io::Write, process::Command, time::Duration};

const PROBE: &str = "from importlib.metadata import distribution; import sys,pathlib; d=distribution('pgadmin4'); assert d.version=='9.17'; print(pathlib.Path(d.locate_file('pgadmin4')).resolve())";
const VERSION: &str = "import sys; print('%d.%d.%d' % sys.version_info[:3])";
pub(super) fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing parent"))?;
    if path.try_exists()? || path.is_symlink() {
        checked_private_file(path, parent)?;
    }
    let mut f = tempfile::NamedTempFile::new_in(parent)?;
    f.write_all(bytes)?;
    f.persist(path).map_err(|e| e.error)?;
    Ok(())
}
pub(super) fn command(python: &Path, root: &Path) -> Command {
    let mut c = Command::new(python);
    c.env_clear()
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("TMPDIR", root.join("tmp"))
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .env("PYTHONNOUSERSITE", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PIP_CONFIG_FILE", "/dev/null");
    c
}
pub(super) fn run(
    c: &mut Command,
    timeout: u64,
    stage: &'static str,
    check: &dyn Fn() -> Result<()>,
) -> Result<String> {
    check()?;
    let result = isolated_output(c, Duration::from_secs(timeout), || {
        check().map_err(std::io::Error::other)
    });
    check()?;
    let output = result?;
    if !output.status.success() {
        let diagnostic = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
        let reason = if diagnostic.contains("no space left on device") {
            "insufficient disk space"
        } else if diagnostic.contains("certificate_verify_failed") {
            "the package source TLS certificate could not be verified"
        } else if diagnostic.contains("failed to establish a new connection")
            || diagnostic.contains("network is unreachable")
        {
            "the package source could not be reached"
        } else if diagnostic.contains("no matching distribution") {
            "no compatible distribution was available for this interpreter"
        } else if diagnostic.contains("no module named ensurepip") {
            "this Python installation lacks ensurepip"
        } else {
            "the private Python process did not complete the operation"
        };
        return Err(Error::new(
            "pgAdmin",
            format!("{stage} failed ({}): {reason}", output.status),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
pub(super) struct Package {
    pub python: PathBuf,
    pub directory: PathBuf,
}
fn local(root: &Path, release: &Path, check: &dyn Fn() -> Result<()>) -> Result<Package> {
    if release.canonicalize()? != release || !release.starts_with(root.join("packages")) {
        return Err(Error::new("ownership", "Invalid pgAdmin deployment"));
    }
    let python = release.join("bin/python");
    checked_private_file(&python, release)?;
    let version = run(
        command(&python, root).args(["-I", "-c", VERSION]),
        10,
        "Private Python version check",
        check,
    )?;
    if compatible(&version).is_none() {
        return Err(Error::new(
            "pythonVersion",
            "pgAdmin 9.17 requires Python 3.9–3.13",
        ));
    }
    let result = run(
        command(&python, root).args(["-I", "-c", PROBE]),
        20,
        "Private pgAdmin 9.17 metadata check",
        check,
    )?;
    let directory = PathBuf::from(result);
    if !directory.starts_with(release)
        || directory.canonicalize()? != directory
        || directory.file_name() != Some(OsStr::new("pgadmin4"))
    {
        return Err(Error::new(
            "ownership",
            "pgAdmin package is outside its private deployment",
        ));
    }
    for f in ["pgAdmin4.py", "setup.py", "config.py"] {
        checked_private_file(&directory.join(f), release)?;
    }
    Ok(Package { python, directory })
}
pub(super) fn resolve(
    owner: &ManagedDirectory,
    python: &Path,
    check: &dyn Fn() -> Result<()>,
    installing: impl FnOnce() -> Result<()>,
) -> Result<Package> {
    resolve_from(owner, python, check, installing, None)
}

fn resolve_from(
    owner: &ManagedDirectory,
    python: &Path,
    check: &dyn Fn() -> Result<()>,
    installing: impl FnOnce() -> Result<()>,
    offline_wheels: Option<&Path>,
) -> Result<Package> {
    let root = &owner.path;
    let packages = owner.create_subdirectory(Path::new("packages"))?;
    let selected = root.join("deployment");
    let version = run(
        command(python, root).args(["-I", "-c", VERSION]),
        10,
        "Selected Python version check",
        check,
    )?;
    if compatible(&version).is_none() {
        return Err(Error::new(
            "pythonVersion",
            "Select a verified Python 3.9–3.13 for pgAdmin",
        ));
    }
    if selected.try_exists()? || selected.is_symlink() {
        checked_private_file(&selected, root)?;
        let name = fs::read_to_string(&selected)?;
        if !name.starts_with("venv-")
            || name.len() > 64
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            return Err(Error::new(
                "ownership",
                "Invalid private pgAdmin deployment record",
            ));
        }
        let path = packages.join(name);
        if let Ok(package) = local(root, &path, check) {
            return Ok(package);
        }
        check()?;
    }
    installing()?;
    let dir = tempfile::Builder::new()
        .prefix("venv-")
        .tempdir_in(packages)?;
    run(
        command(python, root)
            .args(["-I", "-m", "venv", "--copies", "--without-pip"])
            .arg(dir.path()),
        90,
        "Create private Python environment",
        check,
    )?;
    let bin = dir.path().join("bin/python");
    checked_private_file(&bin, dir.path())?;
    if run(
        command(&bin, root).args(["-I", "-m", "pip", "--version"]),
        20,
        "Private pip check",
        check,
    )
    .is_err()
    {
        run(
            command(&bin, root).args(["-I", "-m", "ensurepip", "--upgrade", "--default-pip"]),
            120,
            "Private Python ensurepip (install the venv component for this interpreter)",
            check,
        )?;
    }
    run(
        command(&bin, root).args(["-I", "-m", "pip", "--version"]),
        20,
        "Private pip verification",
        check,
    )?;
    let mut pip = command(&bin, root);
    pip.args([
        "-I",
        "-m",
        "pip",
        "--isolated",
        "--disable-pip-version-check",
        "install",
        "--no-input",
        "--no-cache-dir",
    ]);
    if let Some(wheels) = offline_wheels {
        pip.args(["--no-index", "--find-links"]).arg(wheels);
    }
    pip.arg("pgadmin4==9.17");
    run(
        &mut pip,
        600,
        "Install pgAdmin 9.17 in the private environment",
        check,
    )?;
    let package = local(root, dir.path(), check)?;
    check()?;
    store(
        &selected,
        dir.path()
            .file_name()
            .ok_or_else(|| Error::new("path", "Invalid managed path"))?
            .as_encoded_bytes(),
    )?;
    let _ = dir.keep();
    Ok(package)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a compatible Python and an offline pgAdmin 9.17 wheelhouse"]
    fn real_private_pip_install_is_reused_and_reconciles_desktop_data() {
        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "pgadmin4").unwrap();
        for name in ["home", "tmp", "log"] {
            owner.create_subdirectory(Path::new(name)).unwrap();
        }
        let python = PathBuf::from(std::env::var_os("FLYENV_TEST_PGADMIN_PYTHON").unwrap());
        let wheels = PathBuf::from(std::env::var_os("FLYENV_TEST_PGADMIN_WHEELS").unwrap());
        let package = resolve_from(&owner, &python, &|| Ok(()), || Ok(()), Some(&wheels)).unwrap();
        super::super::registration::prepare(&package, &owner, 54322, &|| Ok(())).unwrap();
        let registered = fs::read(owner.path.join("data/flyenv-registration.json")).unwrap();
        let reopened = resolve(&owner, &python, &|| Ok(()), || {
            panic!("Unexpected duplicate pip installation")
        })
        .unwrap();
        assert_eq!(reopened.directory, package.directory);
        super::super::registration::prepare(&reopened, &owner, 54323, &|| Ok(())).unwrap();
        assert_eq!(
            registered,
            fs::read(owner.path.join("data/flyenv-registration.json")).unwrap()
        );
    }
    #[test]
    #[ignore = "requires a compatible interpreter via FLYENV_TEST_PGADMIN_PYTHON"]
    fn existing_private_data_survives_interrupted_environment_creation() {
        let python = std::env::var_os("FLYENV_TEST_PGADMIN_PYTHON").unwrap();
        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "pgadmin4").unwrap();
        for name in ["home", "tmp", "data"] {
            owner.create_subdirectory(Path::new(name)).unwrap();
        }
        let existing = owner.path.join("data/retained");
        fs::write(&existing, b"registered").unwrap();
        let selected = PathBuf::from(python);
        let result = resolve(
            &owner,
            &selected,
            &|| {
                let packs = owner.path.join("packages");
                if packs.is_dir() && fs::read_dir(packs)?.next().is_some() {
                    return Err(Error::new("superseded", "Private installer interrupted"));
                }
                Ok(())
            },
            || Ok(()),
        );
        assert!(matches!(result,Err(e) if e.code=="superseded"));
        assert_eq!(
            fs::read_dir(owner.path.join("packages")).unwrap().count(),
            0
        );
        assert!(!owner.path.join("deployment").exists());
        assert_eq!(fs::read(existing).unwrap(), b"registered");
    }
}
