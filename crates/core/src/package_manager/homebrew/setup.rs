//! macOS VersionManager/brew/setup.ts. Only fixed, reviewed scripts can be
//! launched. The confirm prompt and initial source choice run inside the PTY.
use super::{
    CommandSpec, Confirmation, HomebrewCoordinator, Opened, Program, TerminalManager,
    upgrade::Session,
};
use crate::package_manager::catalog;
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SetupRequest {
    pub session: Session,
    pub chinese: bool,
}

fn installer(chinese: bool) -> CommandSpec {
    let script = if chinese {
        include_str!("brew-install.sh")
    } else {
        include_str!("brew-install-en.sh")
    };
    CommandSpec {
        program: Program::Executable {
            path: "/bin/zsh".into(),
            args: vec!["-f".into(), "-c".into(), script.into()],
        },
        ..Default::default()
    }
}

impl HomebrewCoordinator {
    pub fn open_setup(
        &self,
        terminals: &TerminalManager,
        module: &str,
        req: SetupRequest,
    ) -> Result<Opened> {
        let options = req.session.options(module)?;
        let confirmation = if req.session.confirmed {
            Confirmation::Confirmed
        } else {
            Confirmation::Required
        };
        self.open_prerequisite(terminals, options, "homebrew-setup", confirmation, || {
            flyenv_platform::command::check_active()?;
            if catalog::locate(PackageSource::Brew, true)?.is_some() {
                return Err(Error::new(
                    "catalogChanged",
                    "Homebrew was detected. Refresh the list.",
                ));
            }
            Ok(installer(req.chinese))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    // No affirmative test may run a downloader, elevate or interpret a
    // payload. Replace the four absolute command names with zsh functions.
    const STUBS: &str = r#"
    authorize() { [[ "$CASE" != denied ]] || return 27; }
    download() {
        print -r -- 'download' >&2
        [[ "$1" == -q && "$2" == -fsSL && "$3" == --proto && "$4" == '=https' ]] || return 90
        [[ "$CASE" != empty ]] || return 0
        print -r -- "$5"
        [[ "$CASE" != partial ]] || return 23
    }
    official() { print -r -- "bash:$2"; return 42; }
    mirror() { print -r -- "zsh:$3"; return 42; }
    "#;

    fn run(chinese: bool, reply: &str, case: &str) -> Result<std::process::Output> {
        let Program::Executable { path, mut args } = installer(chinese).program else {
            unreachable!()
        };
        let script = args.last_mut().unwrap();
        assert!(script.contains("/usr/bin/curl "));
        assert_eq!(script.contains("/usr/bin/sudo "), chinese);
        *script = format!(
            "{STUBS}{}",
            script
                .replace("/usr/bin/sudo ", "authorize ")
                .replace("/usr/bin/curl ", "download ")
                .replace("/bin/bash ", "official ")
                .replace("/bin/zsh ", "mirror ")
        );
        let work = tempfile::tempdir()?;
        if case == "present" {
            use std::os::unix::fs::PermissionsExt;
            let bin = work.path().join("brew");
            std::fs::write(&bin, "#!/bin/sh\nexit 92\n")?;
            std::fs::set_permissions(bin, std::fs::Permissions::from_mode(0o700))?;
        }
        let mut child = Command::new(path)
            .args(args)
            .env_clear()
            .env("HOME", work.path())
            .env("PATH", work.path())
            .env("CASE", case)
            .env("LANG", "en_US.UTF-8")
            .current_dir(work.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if !reply.is_empty() {
            child.stdin.take().unwrap().write_all(reply.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        assert_eq!(
            std::fs::read_dir(work.path())?.count(),
            usize::from(case == "present")
        );
        Ok(output)
    }

    #[test]
    fn both_installers_allow_refusal_or_existing_brew_before_download() -> Result<()> {
        for (chinese, reply, case, expected) in [
            (false, "n\n", "denied", "installation exited"),
            (true, "1\nn\n", "denied", "安装退出"),
            (false, "", "present", "brew is installed"),
            (true, "", "present", "brew已安装"),
        ] {
            let output = run(chinese, reply, case)?;
            assert!(output.status.success());
            assert!(output.stderr.is_empty());
            assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
        }
        Ok(())
    }

    #[test]
    fn setup_stops_on_denial_partial_or_empty_download() -> Result<()> {
        let denied = run(true, "1\nY\n", "denied")?;
        assert_eq!(denied.status.code(), Some(27));
        assert!(denied.stderr.is_empty());
        for (chinese, reply) in [(false, "y\n"), (true, "1\ny\n"), (true, "2\nY\n")] {
            for (case, code) in [("partial", 23), ("empty", 1)] {
                let output = run(chinese, reply, case)?;
                assert_eq!(output.status.code(), Some(code));
                assert!(!String::from_utf8_lossy(&output.stdout).contains("https://"));
            }
        }
        Ok(())
    }

    #[test]
    fn setup_keeps_source_and_propagates_installer_exit() -> Result<()> {
        let official = "bash:https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh";
        let mirror = "zsh:https://gitee.com/cunkai/HomebrewCN/raw/master/Homebrew.sh";
        for (chinese, reply, expected) in [
            (false, "Y\n", official),
            (true, "1\ny\n", official),
            (true, "2\nY\n", mirror),
            (true, "\ny\n", mirror),
        ] {
            let output = run(chinese, reply, "complete")?;
            assert_eq!(output.status.code(), Some(42));
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .trim_end()
                    .ends_with(expected)
            );
        }
        Ok(())
    }
}
