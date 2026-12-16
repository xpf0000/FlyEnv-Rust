use super::*;
use crate::Install;
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};

const INSTALL: &str = "curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash";
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    action: String,
    item: String,
    terminal: Install,
}
#[derive(Deserialize)]
struct Commands {
    categories: Vec<Category>,
}
#[derive(Deserialize)]
struct Category {
    commands: Vec<Item>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Item {
    pub(super) label: String,
    pub(super) need_input: bool,
    #[cfg(test)]
    #[serde(default)]
    pub(super) need_refresh: bool,
}

pub(super) fn items() -> Result<Vec<Item>> {
    let catalog: Commands = serde_json::from_str(include_str!(
        "../../../../../contracts/hermes-commands.json"
    ))
    .map_err(|_| invalid())?;
    Ok(catalog
        .categories
        .into_iter()
        .flat_map(|category| category.commands)
        .collect())
}
fn executable(paths: &Paths, args: Vec<String>) -> Result<Program> {
    let fallback = discovery::named_command("hermes", paths)?;
    if paths.fixture {
        return terminal::isolated_program(paths, fallback, args);
    }
    let path = paths
        .search
        .iter()
        .map(|dir| dir.join("hermes"))
        .chain([fallback])
        .find(|p| p.is_absolute() && discovery::executable(p))
        .ok_or_else(invalid)?;
    Ok(Program::Executable { path, args })
}

impl Hermes {
    pub(super) fn open(&self, req: Request) -> Result<Opened> {
        let term = req.terminal;
        let options = SessionOptions {
            namespace: Some("hermes".into()),
            key: "hermes-task".into(),
            cols: term.cols,
            rows: term.rows,
            mode: if term.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        if req.item.len() > 1024 || req.item.chars().any(char::is_control) {
            return Err(invalid());
        }
        let owner = format!("{}:{}", req.action, req.item);
        let error = |e| Error::new("terminal", e);
        if let Some(opened) = self.terminals.existing(&options, &owner).map_err(error)? {
            return Ok(opened);
        }
        if term.resume_only || !term.confirmed {
            return Err(invalid());
        }
        let paths = self.profile(false)?;
        let mut prefill = None;
        let program = match req.action.as_str() {
            "install" if req.item.is_empty() => {
                if paths.fixture {
                    terminal::isolated_program(
                        &paths,
                        paths.home.join("install"),
                        vec!["hermes".into(), INSTALL.into()],
                    )?
                } else {
                    Program::Executable {
                        path: "/bin/bash".into(),
                        args: vec!["-o".into(), "pipefail".into(), "-c".into(), INSTALL.into()],
                    }
                }
            }
            "command" => {
                let cmd = items()?
                    .into_iter()
                    .find(|c| c.label == req.item)
                    .ok_or_else(invalid)?;
                if cmd.need_input {
                    prefill = Some(format!("{} ", cmd.label));
                    if paths.fixture {
                        terminal::isolated_program(&paths, paths.home.join("input"), vec![])?
                    } else {
                        Program::Shell
                    }
                } else {
                    let args = cmd
                        .label
                        .strip_prefix("hermes ")
                        .ok_or_else(invalid)?
                        .split_whitespace()
                        .map(String::from)
                        .collect();
                    executable(&paths, args)?
                }
            }
            "deleteSession"
                if !req.item.starts_with('-')
                    && !req.item.is_empty()
                    && lock(&self.sessions)?.iter().any(|row| row.id == req.item) =>
            {
                executable(&paths, vec!["sessions".into(), "delete".into(), req.item])?
            }
            "installSkill" => {
                self.skills.check_online(&req.item)?;
                executable(&paths, vec!["skills".into(), "install".into(), req.item])?
            }
            _ => return Err(invalid()),
        };
        let opened = self
            .terminals
            .open_managed(
                options,
                &owner,
                CommandSpec {
                    program,
                    cwd: Some(paths.home.clone()),
                    env: terminal::environment(&paths)?,
                },
                || Ok(()),
            )
            .map_err(error)?;
        if !opened.resumed
            && let Some(input) = prefill
            && let Err(e) = self.terminals.write(opened.id, &input)
        {
            let _ = self.terminals.close(opened.id);
            return Err(error(e));
        }
        Ok(opened)
    }
}
