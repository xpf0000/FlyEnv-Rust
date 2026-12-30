//! Table actions resolve the current registration. Neither action changes the project's process.
use super::{LanguageProjects, ProjectList, ProjectRuntime, Snapshot};
use crate::files;
use flyenv_shared::{Error, Result, lock};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveProject {
    revision: String,
    id: String,
    index: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OpenProject {
    revision: String,
    id: String,
    target: Target,
}

#[derive(Copy, Clone, Deserialize, PartialEq, Eq)]
pub enum ProjectEditor {
    IntelliJ,
    GoLand,
    PyCharm,
    RubyMine,
    RustRover,
}

#[derive(Deserialize)]
enum Target {
    Finder,
    Terminal,
    #[cfg(windows)]
    PowerShell,
    #[cfg(windows)]
    PowerShell7,
    VSCode,
    PhpStorm,
    WebStorm,
    Sublime,
    #[serde(untagged)]
    Language(ProjectEditor),
}

impl LanguageProjects {
    // Caller holds the project lock. The revision belongs to the full, unfiltered list.
    pub(super) fn current_snapshot(&self, revision: &str) -> Result<(PathBuf, Snapshot)> {
        // An action on an existing registration may not initialize a missing list.
        let path = files::checked_private_file(&self.root().join("projects.json"), self.root())?;
        let snapshot = self.project_snapshot(&path)?;
        if revision != snapshot.revision {
            return Err(Error::new(
                "conflict",
                "Project list changed. Reload the project list",
            ));
        }
        Ok((path, snapshot))
    }
    pub(super) fn move_project(&self, request: MoveProject) -> Result<ProjectList> {
        let _guard = lock(&self.project_lock)?;
        let (path, mut snapshot) = self.current_snapshot(&request.revision)?;
        let from = snapshot.position(&request.id)?;
        let to = request.index as usize;
        if to >= snapshot.rows.len() {
            return Err(Error::new(
                "argument",
                "Project position is outside the list",
            ));
        }
        if from == to {
            return snapshot.result();
        }
        // Move the stored JSON itself to retain private file grants and future fields.
        let row = snapshot.rows.remove(from);
        snapshot.rows.insert(to, row);
        let text =
            serde_json::to_string_pretty(&snapshot.rows).map_err(|e| Error::new("projects", e))?;
        let mut next = snapshot.result()?;
        next.revision =
            files::save_private_config(&path, self.root(), &text, &request.revision)?.revision;
        Ok(next)
    }
    pub(super) fn open_command(
        &self,
        runtime: &dyn ProjectRuntime,
        request: OpenProject,
    ) -> Result<Command> {
        let _guard = lock(&self.project_lock)?;
        let (_, snapshot) = self.current_snapshot(&request.revision)?;
        let index = snapshot.position(&request.id)?;
        let list = snapshot.result()?;
        let path = &list.items[index].path;
        if !path.is_absolute() || !path.is_dir() || path.canonicalize()? != *path {
            return Err(Error::new(
                "ownership",
                "The registered project directory changed",
            ));
        }
        request.target.command(runtime.project_editor(), path)
    }
}
impl Target {
    #[cfg(windows)]
    fn command(self, _extra: Option<ProjectEditor>, path: &Path) -> Result<Command> {
        use std::os::windows::process::CommandExt;
        let system = flyenv_platform::windows_helper::system_directory()?;
        let directory = super::shell::windows_path(path)?;
        let snapshot = flyenv_platform::windows_environment::snapshot();
        let program = match self {
            Self::Finder => {
                let parent = system
                    .parent()
                    .ok_or_else(|| Error::new("open", "Missing Explorer directory"))?;
                let mut open = Command::new(parent.join("explorer.exe"));
                open.current_dir(parent).arg(directory);
                return Ok(open);
            }
            Self::PowerShell => system.join(r"WindowsPowerShell\v1.0\powershell.exe"),
            Self::PowerShell7 => {
                let value = snapshot
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("path"))
                    .map(|(_, v)| std::ffi::OsString::from(v))
                    .or_else(|| std::env::var_os("PATH"))
                    .unwrap_or_default();
                find_pwsh(std::env::split_paths(&value))?
            }
            _ => {
                return Err(Error::new(
                    "platform",
                    "This project editor is unavailable on Windows",
                ));
            }
        };
        // Create the console directly with the registered directory as cwd.
        // No command, script, -ExecutionPolicy or RunAs is supplied by the UI.
        const CREATE_NEW_CONSOLE: u32 = 0x10;
        let mut cmd = project_console(&program, Path::new(&directory));
        for (key, value) in snapshot.iter() {
            if !key.is_empty()
                && !key.contains(['=', '\0'])
                && !value.contains('\0')
                && !key.eq_ignore_ascii_case("FLYENV_OPEN_PROJECT")
            {
                cmd.env(key, value);
            }
        }
        cmd.creation_flags(CREATE_NEW_CONSOLE);
        Ok(cmd)
    }

    #[cfg(not(windows))]
    fn command(self, extra: Option<ProjectEditor>, path: &Path) -> Result<Command> {
        let mut cmd = Command::new("/usr/bin/open");
        let scheme = match self {
            Self::Finder | Self::Terminal => {
                let bundle = if matches!(self, Self::Finder) {
                    "com.apple.finder"
                } else {
                    "com.apple.Terminal"
                };
                cmd.args(["-b", bundle]).arg(path);
                return Ok(cmd);
            }
            Self::VSCode => "vscode://file/",
            Self::PhpStorm => "phpstorm://open?file=",
            Self::WebStorm => "webstorm://open?file=",
            Self::Sublime => "subl://open?url=file://",
            Self::Language(editor) => {
                if extra != Some(editor) {
                    return Err(Error::new(
                        "argument",
                        "Editor unavailable for this project type",
                    ));
                }
                match editor {
                    ProjectEditor::IntelliJ => "idea://open?file=",
                    ProjectEditor::GoLand => "goland://open?file=",
                    ProjectEditor::PyCharm => "pycharm://open?file=",
                    ProjectEditor::RubyMine => "rubymine://open?file=",
                    ProjectEditor::RustRover => "rustrover://open?file=",
                }
            }
        };
        // Match the original IPC handler's encodeURIComponent, including escaped slashes.
        let mut url = scheme.to_owned();
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        for &b in path.as_os_str().as_encoded_bytes() {
            if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                url.push(char::from(b));
            } else {
                url.push('%');
                url.push(HEX[(b >> 4) as usize] as char);
                url.push(HEX[(b & 15) as usize] as char);
            }
        }
        cmd.arg(url);
        Ok(cmd)
    }
}

#[cfg(any(windows, test))]
fn find_pwsh(directories: impl Iterator<Item = PathBuf>) -> Result<PathBuf> {
    directories
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("pwsh.exe"))
        .find(|bin| bin.is_file())
        .ok_or_else(|| Error::new("open", "pwsh.exe was not found in PATH"))
}

#[cfg(any(windows, test))]
fn project_console(program: &Path, directory: &Path) -> Command {
    let mut command = Command::new(program);
    // Profiles can change location. Restore the project afterwards with a
    // constant command that treats the directory strictly as literal data.
    command.env("FLYENV_OPEN_PROJECT",directory).args(["-NoExit","-Command",
      "try { Set-Location -LiteralPath $env:FLYENV_OPEN_PROJECT } finally { Remove-Item Env:FLYENV_OPEN_PROJECT }"]).current_dir(directory);
    command
}

#[cfg(windows)]
pub(super) fn launch(mut command: Command) -> Result<()> {
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(not(windows))]
pub(super) fn launch(mut command: Command) -> Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::new("platform", "Project opening requires macOS"));
    }
    let terminal = command.get_program() == "/usr/bin/osascript";
    let timeout = std::time::Duration::from_secs(if terminal { 360 } else { 10 });
    let output = flyenv_platform::command::command_output(&mut command, timeout)?;
    if !output.status.success() {
        if terminal {
            // osascript diagnostics may echo the command or environment values.
            return Err(Error::new(
                "terminal",
                format!("Terminal dispatch failed ({})", output.status),
            ));
        }
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(Error::new(
            "open",
            format!(
                "Could not open project ({}). {}",
                output.status,
                detail.trim()
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod windows_tests {
    use super::*;
    #[test]
    fn project_path_is_never_interpreted_as_a_shell_command() {
        let area = tempfile::tempdir().unwrap();
        let directory = area.path().join("a ' & $name; [1]");
        let possible = || [PathBuf::from("."), area.path().to_owned()].into_iter();
        assert!(find_pwsh(possible()).is_err());
        let exe = area.path().join("pwsh.exe");
        std::fs::write(&exe, "").unwrap();
        let cmd = project_console(&find_pwsh(possible()).unwrap(), &directory);
        assert_eq!(cmd.get_program(), exe);
        let args = cmd.get_args().collect::<Vec<_>>();
        assert_eq!(args[..2], ["-NoExit", "-Command"]);
        assert!(
            args[2]
                .to_string_lossy()
                .contains("Set-Location -LiteralPath")
        );
        assert!(!args[2].to_string_lossy().contains("$name"));
        assert!(
            cmd.get_envs()
                .any(|(name, value)| name == "FLYENV_OPEN_PROJECT"
                    && value == Some(directory.as_os_str()))
        );
        assert_eq!(cmd.get_current_dir(), Some(directory.as_path()));
    }
}
