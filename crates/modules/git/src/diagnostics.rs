use flyenv_platform::{
    command::command_output,
    macos_login::{self, Variables},
};
use std::{
    env, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

const PROBE_LIMIT: Duration = Duration::from_secs(3);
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
    let (vars, path) = macos_login::read(inherited)?;
    Ok(LoginEnvironment { vars, path })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsStr, fs};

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
