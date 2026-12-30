//! macOS GUI processes often start without a login shell's tool directories.
//! Read one bounded shell snapshot. Consumers choose which variables to forward.
use crate::command::{check_active, command_output};
use nix::unistd::{User, geteuid};
use std::{
    collections::BTreeMap,
    env,
    ffi::{OsStr, OsString},
    io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

pub type Variables = BTreeMap<OsString, OsString>;
const SHELL_LIMIT: Duration = Duration::from_secs(3);
const MARK: &[u8] = b"\x1eFlyEnv login environment\x1e";
const READ_ENV: &str = r#"printf '\036FlyEnv login environment\036'; /usr/bin/env -0; printf '\036FlyEnv login environment\036'"#;
const SUPPORT_PATHS: &[&str] = &[
    "/opt/podman/bin",
    "/opt",
    "/opt/homebrew/bin",
    "/opt/homebrew/sbin",
    "/usr/local/Homebrew/bin",
    "/opt/local/bin",
    "/opt/local/sbin",
    "/usr/local/bin",
    "/usr/bin",
    "/usr/sbin",
];

// Package catalogs and installation discovery share one login PATH. Re-reading
// this for each query would source the user's shell profile on every cache hit.
pub const HOMEBREW_MIRROR_KEYS: [&str; 3] = [
    "HOMEBREW_BOTTLE_DOMAIN",
    "HOMEBREW_API_DOMAIN",
    "HOMEBREW_PIP_INDEX_URL",
];

struct HomebrewEnvironment {
    path: Arc<[PathBuf]>,
    mirrors: BTreeMap<String, String>,
}

fn mirror_variables(login: &Variables) -> BTreeMap<String, String> {
    HOMEBREW_MIRROR_KEYS
        .into_iter()
        .filter_map(|key| {
            let value = login.get(OsStr::new(key))?.to_str()?;
            Some((key.to_owned(), value.to_owned()))
        })
        .collect()
}

static HOMEBREW_ENV: Mutex<Option<HomebrewEnvironment>> = Mutex::new(None);
static HOMEBREW_LOAD: Mutex<()> = Mutex::new(());

pub fn homebrew_path() -> Arc<[PathBuf]> {
    load_homebrew_path(false)
}

pub(crate) fn prepare_homebrew_path(refresh: bool) {
    load_homebrew_path(refresh);
}

/// Reuse the login snapshot taken by discovery. Reading package settings
/// alone must never launch an extra shell or export unrelated login variables.
pub fn homebrew_mirrors() -> BTreeMap<String, String> {
    HOMEBREW_ENV
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|env| env.mirrors.clone())
        .unwrap_or_default()
}

fn load_homebrew_path(refresh: bool) -> Arc<[PathBuf]> {
    let cached = || {
        HOMEBREW_ENV
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|env| env.path.clone())
    };
    if !refresh && let Some(path) = cached() {
        return path;
    }
    // Keep serving the previous revision while a single loader runs the
    // explicit refresh. Cold readers join an in-progress initial load.
    let _loading = HOMEBREW_LOAD.lock().unwrap_or_else(|e| e.into_inner());
    if !refresh && let Some(path) = cached() {
        return path;
    }
    let inherited: Variables = env::vars_os().collect();
    match read(inherited.clone()) {
        Ok((login, path)) => {
            let path = Arc::from(path);
            *HOMEBREW_ENV.lock().unwrap_or_else(|e| e.into_inner()) = Some(HomebrewEnvironment {
                path: Arc::clone(&path),
                mirrors: mirror_variables(&login),
            });
            path
        }
        // Cancellation must leave the previous snapshot available and must
        // not initialize the cache with an interrupted shell's fallback.
        Err(_) => cached().unwrap_or_else(|| path_list(&inherited).into()),
    }
}

pub fn read(inherited: Variables) -> io::Result<(Variables, Vec<PathBuf>)> {
    let default = User::from_uid(geteuid())
        .ok()
        .flatten()
        .map(|user| user.shell)
        .filter(|shell| shell.is_absolute())
        .or_else(|| inherited.get(OsStr::new("SHELL")).map(PathBuf::from));
    let shells = [
        default.as_deref(),
        Some(Path::new("/bin/zsh")),
        Some(Path::new("/bin/bash")),
    ];
    let mut previous = None;
    let mut vars = inherited.clone();
    for shell in shells.into_iter().flatten() {
        if !shell.is_absolute() || previous == Some(shell) {
            continue;
        }
        previous = Some(shell);
        check_active()?;
        let result = command_output(
            Command::new(shell)
                .args(["-ilc", READ_ENV])
                .envs(&inherited)
                .env("DISABLE_AUTO_UPDATE", "true")
                .env("ZSH_TMUX_AUTOSTARTED", "true")
                .env("ZSH_TMUX_AUTOSTART", "false"),
            SHELL_LIMIT,
        );
        if let Ok(output) = result
            && output.status.success()
            && let Some(login) = parse(&output.stdout)
        {
            vars.extend(login);
            break;
        }
    }
    check_active()?;
    let path = path_list(&vars);
    vars.insert(
        OsString::from("PATH"),
        env::join_paths(&path).map_err(io::Error::other)?,
    );
    Ok((vars, path))
}

fn parse(output: &[u8]) -> Option<Variables> {
    let begin = output.windows(MARK.len()).position(|part| part == MARK)? + MARK.len();
    let end = output[begin..]
        .windows(MARK.len())
        .position(|part| part == MARK)?
        + begin;
    let vars = output[begin..end]
        .split(|&character| character == 0)
        .filter_map(|entry| {
            let equals = entry.iter().position(|&byte| byte == b'=')?;
            let (name, value) = entry.split_at(equals);
            (!name.is_empty()).then(|| {
                (
                    OsStr::from_bytes(name).into(),
                    OsStr::from_bytes(&value[1..]).into(),
                )
            })
        })
        .collect::<Variables>();
    (!vars.is_empty()).then_some(vars)
}

pub fn path_list(vars: &Variables) -> Vec<PathBuf> {
    let home = vars.get(OsStr::new("HOME")).map(Path::new);
    let user = vars
        .get(OsStr::new("PATH"))
        .into_iter()
        .flat_map(env::split_paths)
        .filter_map(|entry| {
            let value = entry.as_os_str().to_str()?.trim();
            if let Some(suffix) = value
                .strip_prefix("$HOME/")
                .or_else(|| value.strip_prefix("${HOME}/"))
            {
                return home.map(|directory| directory.join(suffix));
            }
            let path = PathBuf::from(value);
            path.is_absolute().then_some(path)
        });
    let mut seen = std::collections::BTreeSet::new();
    user.chain(SUPPORT_PATHS.iter().map(PathBuf::from))
        .filter(|directory| seen.insert(directory.clone()))
        .collect()
}

#[test]
fn login_snapshot_for_brew_retains_only_the_three_mirror_settings() {
    let login = [
        ("HOMEBREW_BOTTLE_DOMAIN", "https://mirror.invalid"),
        ("HOMEBREW_API_DOMAIN", "https://mirror.invalid/api"),
        ("HOMEBREW_PIP_INDEX_URL", "https://mirror.invalid/python"),
        ("HOMEBREW_NO_INSTALL_CLEANUP", "1"),
        ("PATH", "/usr/local/bin"),
        ("HTTPS_PROXY", "http://other.invalid"),
    ]
    .map(|(key, value)| (OsString::from(key), OsString::from(value)))
    .into();
    let mirrors = mirror_variables(&login);
    assert_eq!(mirrors.len(), 3);
    for key in HOMEBREW_MIRROR_KEYS {
        assert_eq!(mirrors[key], login[OsStr::new(key)].to_string_lossy());
    }
}
