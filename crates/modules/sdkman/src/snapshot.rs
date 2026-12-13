use crate::Candidate;
use flyenv_platform::{
    command::command_output,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    env, fs, io,
    os::unix::fs::MetadataExt,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

fn absolute(value: std::ffi::OsString) -> Option<PathBuf> {
    let path = PathBuf::from(value);
    path.is_absolute().then_some(path)
}

pub(super) fn installed_root() -> Result<Option<PathBuf>> {
    let Some(configured) = env::var_os("SDKMAN_DIR").and_then(absolute).or_else(|| {
        env::var_os("HOME")
            .and_then(absolute)
            .map(|home| home.join(".sdkman"))
    }) else {
        return Ok(None);
    };
    let root = match configured.canonicalize() {
        Ok(real) => real,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let init = root.join("bin/sdkman-init.sh");
    if !init.try_exists()? {
        return Ok(None);
    }
    if !init.is_file() || init.canonicalize()? != init {
        return Err(Error::new(
            "ownership",
            "SDKMAN initialization file changed",
        ));
    }
    Ok(Some(root))
}

pub(super) fn bash(cache: &VersionCache) -> Result<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    let mut checked = std::collections::BTreeSet::new();
    let roots = [
        "/opt/homebrew/bin",
        "/usr/local/bin",
        "/opt/local/bin",
        "/usr/bin",
        "/bin",
    ];
    for dir in env::split_paths(&path)
        .filter(|path| path.is_absolute())
        .chain(
            env::var_os("HOMEBREW_PREFIX")
                .and_then(absolute)
                .map(|prefix| prefix.join("bin")),
        )
        .chain(roots.into_iter().map(PathBuf::from))
    {
        let Ok(bin) = dir.join("bash").canonicalize() else {
            continue;
        };
        if !checked.insert(bin.clone())
            || !bin
                .metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        {
            continue;
        }
        let version: Result<String> = cache.version(
            &bin,
            "sdkman/bash-major/1",
            || Ok(()),
            |value| value.parse::<u32>().is_ok(),
            |bin| {
                let output = command_output(
                    Command::new(bin)
                        .arg("--version")
                        .env_remove("BASH_ENV")
                        .env("LC_ALL", "C"),
                    Duration::from_secs(3),
                )?;
                if output.status.success()
                    && let Some(major) = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .next()
                        .and_then(|line| line.strip_prefix("GNU bash, version "))
                        .and_then(|version| version.split('.').next())
                {
                    return Ok(major.to_owned());
                }
                Err(Error::new("sdkmanBash", "Expected GNU Bash"))
            },
        );
        if version
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .is_some_and(|major| major >= 4)
        {
            return Ok(bin);
        }
    }
    Err(Error::new(
        "sdkmanBash",
        "This SDKMAN release requires Bash 4 or later",
    ))
}

fn copy_directory(from: &Path, to: &Path, remaining: &mut usize) -> Result<()> {
    if from.canonicalize()? != from {
        return Err(Error::new("ownership", "SDKMAN program directory changed"));
    }
    fs::create_dir(to)?;
    for item in fs::read_dir(from)? {
        let item = item?;
        let kind = item.file_type()?;
        let from = item.path();
        let to = to.join(item.file_name());
        *remaining = remaining
            .checked_sub(1)
            .ok_or_else(|| Error::new("size", "SDKMAN program contains too many entries"))?;
        if kind.is_dir() {
            copy_directory(&from, &to, remaining)?;
        } else if kind.is_file() {
            if item.metadata()?.len() > 12 * 1024 * 1024 {
                return Err(Error::new("size", "SDKMAN program file is too large"));
            }
            fs::copy(from, to)?;
        } else {
            return Err(Error::new(
                "ownership",
                "SDKMAN program contains a linked file",
            ));
        }
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
pub(super) struct Identity {
    entry: (u64, u64, i64, i64),
    directory: (u64, u64),
}

// SDKMAN permits local candidates to be symlinks. Both the entry and
// its directory must still identify what sdk list saw in the snapshot.
pub(super) fn identity(path: &Path) -> io::Result<Identity> {
    let entry = path.symlink_metadata()?;
    let dir = path.metadata()?;
    if !dir.is_dir() {
        return Err(io::Error::other("Expected an SDKMAN candidate directory"));
    }
    Ok(Identity {
        entry: (entry.dev(), entry.ino(), entry.ctime(), entry.ctime_nsec()),
        directory: (dir.dev(), dir.ino()),
    })
}

pub(super) struct Snapshot {
    pub text: String,
    pub program: Fingerprint,
    pub installed: BTreeMap<String, Identity>,
}

fn candidates(
    source: &Path,
    target: &Path,
    candidate: Candidate,
) -> Result<BTreeMap<String, Identity>> {
    let mut identities = BTreeMap::new();
    let from = source.join("candidates").join(candidate.name());
    let to = target.join("candidates").join(candidate.name());
    fs::create_dir_all(&to)?;
    let listing = match fs::read_dir(&from) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(identities),
        Err(error) => return Err(error.into()),
    };
    let current = fs::read_link(from.join("current")).ok().and_then(|link| {
        let direct = if link.is_absolute() {
            link.strip_prefix(&from).ok()?
        } else {
            &link
        };
        let mut parts = direct.components();
        match (parts.next(), parts.next()) {
            (Some(std::path::Component::Normal(name)), None) => Some(name.to_owned()),
            _ => None,
        }
    });
    for item in listing {
        let item = item?;
        let name = item.file_name();
        if name == "current" || !name.to_str().is_some_and(crate::catalog::identifier_token) {
            continue;
        }
        if item.path().is_dir() {
            identities.insert(name.to_string_lossy().into_owned(), identity(&item.path())?);
            // SDKMAN recognizes the current release from its bin directory on PATH.
            fs::create_dir_all(to.join(&name).join("bin"))?;
            if current.as_ref() == Some(&name) {
                symlink(name, to.join("current"))?;
            }
        }
    }
    Ok(identities)
}

pub(super) fn read_catalog(
    source: &Path,
    candidate: Candidate,
    cache: &VersionCache,
) -> Result<Snapshot> {
    let program = Fingerprint::read(&source.join("bin/sdkman-init.sh"))?;
    let bash = bash(cache)?;
    let workspace = tempfile::tempdir()?;
    let target = workspace.path().join("manager");
    let home = workspace.path().join("user");
    fs::create_dir(&target)?;
    fs::create_dir(&home)?;
    let mut limit = 300;
    for name in ["bin", "src", "libexec"] {
        copy_directory(&source.join(name), &target.join(name), &mut limit)?;
    }
    for name in ["etc", "var", "ext"] {
        fs::create_dir(target.join(name))?;
    }
    for name in ["platform", "version", "version_native", "candidates"] {
        let original = source.join("var").join(name);
        if !original.is_file()
            || original.canonicalize()? != original
            || original.metadata()?.len() > 64 * 1024
        {
            return Err(Error::new("sdkman", "SDKMAN metadata changed"));
        }
        fs::copy(original, target.join("var").join(name))?;
    }
    fs::write(
        target.join("etc/config"),
        concat!(
            "sdkman_auto_answer=false\nsdkman_auto_env=false\nsdkman_colour_enable=false\n",
            "sdkman_selfupdate_feature=false\nsdkman_healthcheck_enable=false\n",
            "sdkman_curl_connect_timeout=12\nsdkman_curl_max_time=35\n",
        ),
    )?;
    let installed = candidates(source, &target, candidate)?;
    let output = command_output(
        Command::new(bash)
            .args([
                "--noprofile",
                "--norc",
                "-c",
                ". \"$SDKMAN_DIR/bin/sdkman-init.sh\" && sdk list \"$1\"",
                "flyenv-sdkman",
                candidate.name(),
            ])
            .env("SDKMAN_DIR", target)
            .env("HOME", home)
            .env("LC_ALL", "C")
            .env_remove("BASH_ENV")
            .current_dir(workspace.path()),
        Duration::from_secs(55),
    )?;
    if !output.status.success()
        || String::from_utf8_lossy(&output.stderr).contains("bad substitution")
    {
        return Err(Error::new(
            "sdkmanCatalog",
            "The SDKMAN catalog command failed",
        ));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| Error::new("sdkmanCatalog", e))?;
    Ok(Snapshot {
        text,
        installed,
        program,
    })
}
