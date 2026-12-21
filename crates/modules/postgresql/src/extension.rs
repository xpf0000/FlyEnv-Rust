//! Row-bound pgvector installer. Only the provider can choose the repository and command.
use super::*;
use flyenv_platform::command::command_output;
use flyenv_shared::{Error, preferences};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use std::{
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub bin: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Install {
    bin: PathBuf,
    confirmed: bool,
    resume_only: bool,
    cols: u16,
    rows: u16,
}

fn valid_tag(tag: &str) -> bool {
    let Some(version) = tag.strip_prefix('v') else {
        return false;
    };
    let mut parts = version.split('.');
    (0..3).all(|_| {
        parts
            .next()
            .is_some_and(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()))
    }) && parts.next().is_none()
}

fn valid_commit(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
}

fn release(root: &Path) -> (String, String) {
    const CACHE: &str = "pgvector-tag.json";
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if let Ok((stamp, tag, sha)) = preferences::read::<(u64, String, String)>(root, CACHE)
        && now.checked_sub(stamp).is_some_and(|age| age < 86400)
        && valid_tag(&tag)
        && valid_commit(&sha)
    {
        return (tag, sha);
    }
    // Inherit the host HTTPS proxy. Never accept a caller-supplied URL or ref.
    let (tag, sha) = command_output(
        Command::new("/usr/bin/curl").args([
            "-q",
            "-fsS",
            "--max-time",
            "6",
            "https://api.github.com/repos/pgvector/pgvector/tags?page=1&per_page=1",
        ]),
        Duration::from_secs(8),
    )
    .ok()
    .filter(|output| output.status.success())
    .and_then(|output| serde_json::from_slice::<serde_json::Value>(&output.stdout).ok())
    .and_then(|value| {
        let tag = value[0]["name"].as_str().filter(|s| valid_tag(s))?;
        let sha = value[0]["commit"]["sha"]
            .as_str()
            .filter(|s| valid_commit(s))?;
        Some((tag.to_owned(), sha.to_owned()))
    })
    .unwrap_or_else(|| {
        (
            "v0.7.4".into(),
            "103ac50f1a90b47a72003e8e8628a55ec372f202".into(),
        )
    });
    if let Err(error) = preferences::write(root, CACHE, (now, &tag, &sha)) {
        eprintln!("PostgreSQL pgvector tag cache write failed: {error}");
    }
    (tag, sha)
}

// Positional arguments keep install paths out of shell source. A private PG_CONFIG
// shim also avoids GNU make splitting a path with spaces into multiple arguments.
const BUILD: &str = r#"
set -eu
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
unset MAKEFLAGS MAKEFILES MFLAGS GIT_DIR GIT_WORK_TREE
umask 077
tmp="$4"
trap 'exit 130' INT TERM HUP
cd "$tmp"
export FLYENV_PG_CONFIG="$1"
printf '%s\n' '#!/bin/sh' 'exec "$FLYENV_PG_CONFIG" "$@"' > pg_config
chmod 700 pg_config
printf 'pgvector %s · %s\n' "$2" "$1"
git -c core.hooksPath=/dev/null clone --depth 1 --branch "$2" https://github.com/pgvector/pgvector.git source
cd source
[ "$(git rev-parse HEAD)" = "$3" ] || { echo "pgvector tag changed" >&2; exit 1; }
make PG_CONFIG="$tmp/pg_config"
make PG_CONFIG="$tmp/pg_config" install
test -f "$("$1" --sharedir)/extension/vector.control"
"#;

fn config_path(bin: &Path, version: &str) -> Result<PathBuf> {
    let config = bin.with_file_name("pg_config");
    if config.canonicalize()? != config {
        return Err(Error::new("selection", "Redirected pg_config"));
    }
    let output = command_output(
        Command::new(&config).args(["--version", "--bindir", "--sharedir"]),
        Duration::from_secs(4),
    )?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut lines = text.lines();
    if !output.status.success()
        || lines.next().and_then(|s| s.split_whitespace().nth(1)) != Some(version)
        || lines
            .next()
            .and_then(|s| Path::new(s).canonicalize().ok())
            .as_deref()
            != bin.parent()
    {
        return Err(Error::new(
            "selection",
            "pg_config does not match PostgreSQL",
        ));
    }
    lines
        .next()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| Error::new("selection", "Missing PostgreSQL share directory"))
}

fn detected(prefix: &Path, major: &str) -> bool {
    [
        "share/postgresql/extension/vector.control",
        "vector.so",
        "vector.dylib",
        &format!("share/postgresql@{major}/extension/vector.control"),
    ]
    .iter()
    .any(|name| prefix.join(name).is_file())
}

impl PostgresModule {
    pub fn with_terminals(mut self, manager: Arc<TerminalManager>) -> Self {
        self.terminals = Some(manager);
        self
    }
    // Extension files belong to the installation. The selected PGDATA
    // volume can be offline without invalidating the installed toolchain.
    fn vector_version(&self, bin: &Path) -> Result<String> {
        let installs = lock(&self.verified)?;
        let install = installs
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a scanned PostgreSQL installation"))?;
        install.verify()?;
        Ok(install.version.clone())
    }
    pub(super) fn vector_installed(&self, bin: &Path) -> Result<bool> {
        let version = self.vector_version(bin)?;
        let prefix = bin
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| Error::new("selection", "Invalid PostgreSQL path"))?;
        if detected(prefix, version.split('.').next().unwrap_or_default()) {
            return Ok(true);
        }
        if !bin.with_file_name("pg_config").try_exists()? {
            return Ok(false);
        }
        Ok(config_path(bin, &version)?
            .join("extension/vector.control")
            .is_file())
    }
    pub(super) fn vector_install(&self, r: Install) -> Result<Opened> {
        if !cfg!(target_os = "macos") {
            return Err(Error::new("platform", "pgvector requires macOS"));
        }
        let manager = self
            .terminals
            .as_ref()
            .ok_or_else(|| Error::new("terminal", "No terminal available"))?;
        let owner = r
            .bin
            .to_str()
            .ok_or_else(|| Error::new("path", "Invalid PostgreSQL path"))?;
        let options = SessionOptions {
            namespace: Some("postgresql".into()),
            key: "pgvector".into(),
            cols: r.cols,
            rows: r.rows,
            mode: if r.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let error = |e| Error::new("terminal", e);
        if let Some(receipt) = manager.existing(&options, owner).map_err(error)? {
            return Ok(receipt);
        }
        if r.resume_only || !r.confirmed {
            return Err(Error::new("confirmation", "Confirm pgvector installation"));
        }
        let version = self.vector_version(&r.bin)?;
        let (tag, sha) = release(&self.owner.path);
        if self.vector_installed(&r.bin)? {
            return Err(Error::new("installed", "pgvector is already installed"));
        }
        config_path(&r.bin, &version)?;
        let work = tempfile::Builder::new()
            .prefix("flyenv-pgvector-")
            .tempdir_in("/tmp")?;
        let command = CommandSpec {
            program: Program::Executable {
                path: "/bin/bash".into(),
                args: vec![
                    "-c".into(),
                    BUILD.into(),
                    "pgvector".into(),
                    r.bin
                        .with_file_name("pg_config")
                        .to_string_lossy()
                        .into_owned(),
                    tag,
                    sha,
                    work.path().to_string_lossy().into_owned(),
                ],
            },
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        return manager
            .reserve_managed(options, owner, command)
            .map_err(error)?
            .after_success(Box::new(move || work.close().map_err(|e| e.to_string())))
            .launch(|| Ok(()))
            .map_err(error);
        #[cfg(not(target_os = "macos"))]
        manager.open(options, owner, command).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_tags_and_install_locations() {
        assert!(valid_tag("v0.7.4"));
        for bad in ["", "v0.8", "v0.8.2;echo", "--help", "v1.2.3/evil"] {
            assert!(!valid_tag(bad))
        }
        let root = tempfile::tempdir().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        preferences::write(
            root.path(),
            "pgvector-tag.json",
            (now, "v0.7.5", "a".repeat(40)),
        )
        .unwrap();
        assert_eq!(release(root.path()).0, "v0.7.5");
        for name in [
            "share/postgresql/extension/vector.control",
            "share/postgresql@17/extension/vector.control",
            "vector.dylib",
            "vector.so",
        ] {
            let file = root.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            assert!(!detected(root.path(), "17"));
            std::fs::write(&file, "").unwrap();
            assert!(detected(root.path(), "17"));
            std::fs::remove_file(file).unwrap();
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires Homebrew PostgreSQL 17 headers and network access to pgvector"]
fn extension_build_in_private_prefix() -> Result<()> {
    use std::{fs, os::unix::fs::PermissionsExt, time::Instant};
    let temp = tempfile::Builder::new()
        .prefix("pgvector-test-")
        .tempdir_in("/tmp")?;
    let root = temp.path().canonicalize()?;
    let source = Path::new("/opt/homebrew/opt/postgresql@17/bin");
    let tools = root.join("bin");
    fs::create_dir(&tools)?;
    for name in ["pg_ctl", "initdb", "postgres", "psql"] {
        fs::copy(source.join(name), tools.join(name))?;
    }
    let config = tools.join("pg_config");
    // Keep real PGXS, compiler, headers and tools. Redirect every install destination.
    for (from, to) in [
        ("/opt/homebrew/include/postgresql@17", "include"),
        ("/opt/homebrew/lib/postgresql@17/pgxs", "lib/pgxs"),
    ] {
        fs::create_dir_all(root.join(to))?;
        assert!(
            Command::new("/bin/cp")
                .args(["-RL", &format!("{from}/.")])
                .arg(root.join(to))
                .status()?
                .success()
        );
    }
    fs::write(
        &config,
        r#"#!/bin/sh
set -eu
root=$(dirname "$(dirname "$0")")
for arg in "$@"; do
 case "$arg" in
 --sharedir) echo "$root/share" ;;
 --bindir) echo "$root/bin" ;;
 --pkglibdir) echo "$root/lib" ;;
 --pkgincludedir) echo "$root/include" ;;
 *) /opt/homebrew/opt/postgresql@17/bin/pg_config "$arg" ;;
 esac
done
"#,
    )?;
    fs::set_permissions(&config, fs::Permissions::from_mode(0o700))?;
    let term = Arc::new(TerminalManager::default());
    let db = PostgresModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?
    .with_terminals(term.clone());
    let bin = tools.join("pg_ctl");
    assert!(db.scan(&[tools])?.iter().any(|row| row.bin == bin));
    assert!(!db.vector_installed(&bin)?);
    let request = |resume_only: bool| Install {
        bin: bin.clone(),
        confirmed: !resume_only,
        resume_only,
        cols: 120,
        rows: 30,
    };
    let id = db.vector_install(request(false))?.id;
    assert_eq!(db.vector_install(request(true))?.id, id);
    let start = Instant::now();
    let mut cursor = 0;
    loop {
        let batch = term.read(id, cursor).unwrap();
        print!("{}", batch.data);
        cursor = batch.next;
        if batch.finished && !batch.more {
            term.close(id).unwrap();
            assert_eq!(batch.code, Some(0));
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(120));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(db.vector_installed(&bin)?);
    assert!(root.join("lib/vector.so").is_file() || root.join("lib/vector.dylib").is_file());
    assert!(db.vector_install(request(false)).is_err());
    Ok(())
}
