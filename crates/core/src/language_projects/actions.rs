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
