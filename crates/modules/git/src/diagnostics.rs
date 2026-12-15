use flyenv_platform::command::{check_active, command_output};
use nix::unistd::{User, geteuid};
use std::{
    collections::BTreeMap,
    env,
    ffi::{OsStr, OsString},
    io,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

type Variables = BTreeMap<OsString, OsString>;
const SHELL_LIMIT: Duration = Duration::from_secs(3);
const PROBE_LIMIT: Duration = Duration::from_secs(3);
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

pub(super) struct LoginEnvironment {
    vars: Variables,
    path: Vec<PathBuf>,
}

impl LoginEnvironment {
    pub(super) fn read() -> io::Result<Self> {
        read_login(env::vars_os().collect())
    }

    pub(super) fn executable(&self, name: &str) -> Option<PathBuf> {
        self.path
            .iter()
            .map(|parent| parent.join(name))
            .find(|bin| {
                bin.metadata()
                    .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
            })
    }

    pub(super) fn run(&self, path: &Path, args: &[&str]) -> io::Result<Output> {
        command_output(Command::new(path).args(args).envs(&self.vars), PROBE_LIMIT)
    }

    pub(super) fn git_version(&self) -> io::Result<Output> {
        let git = self
            .executable("git")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "git: command not found"))?;
        if git.canonicalize().ok().as_deref() == Some(Path::new("/usr/bin/git"))
            && !self
                .run(Path::new("/usr/bin/xcode-select"), &["-p"])?
                .status
                .success()
        {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Git requires Xcode or the Command Line Tools",
            ));
        }
        self.run(&git, &["--version"])
    }
}

fn read_login(inherited: Variables) -> io::Result<LoginEnvironment> {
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
    Ok(LoginEnvironment { vars, path })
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

fn path_list(vars: &Variables) -> Vec<PathBuf> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn changing_only_the_login_profile_changes_the_resolved_git() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path();
        let inherited: Variables = [
            ("HOME", home.as_os_str()),
            ("ZDOTDIR", home.as_os_str()),
            ("CFFIXED_USER_HOME", home.as_os_str()),
            ("SHELL", OsStr::new("/bin/zsh")),
            ("PATH", OsStr::new("/usr/bin:/bin")),
        ]
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();

        for version in ["first", "second"] {
            let bin = home.join(version);
            fs::create_dir(&bin).unwrap();
            let git = bin.join("git");
            fs::write(&git, format!("#!/bin/sh\nprintf '%s' '{version}'\n")).unwrap();
            fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
            fs::write(
                home.join(".zprofile"),
                format!("printf 'profile notice\\n'\nexport PATH=\"$HOME/{version}:$PATH\"\n"),
            )
            .unwrap();

            let login = read_login(inherited.clone()).unwrap();
            assert_eq!(login.executable("git").as_deref(), Some(git.as_path()));
            assert_eq!(login.git_version().unwrap().stdout, version.as_bytes());
            assert_eq!(inherited.get(OsStr::new("PATH")).unwrap(), "/usr/bin:/bin");
        }
    }
}
