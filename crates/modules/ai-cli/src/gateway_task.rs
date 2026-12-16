//! Shared terminal lifecycle for gateway CLIs. Each provider owns its fixed catalog and extra actions.
use super::{Install, Paths, discovery, terminal};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::Deserialize;

fn invalid() -> Error {
    Error::new("selection", "Refresh the command selection")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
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

pub(super) fn items(data: &str) -> Result<Vec<Item>> {
    let catalog: Commands = serde_json::from_str(data).map_err(|_| invalid())?;
    Ok(catalog
        .categories
        .into_iter()
        .flat_map(|category| category.commands)
        .collect())
}
pub(super) fn executable(name: &str, paths: &Paths, args: Vec<String>) -> Result<Program> {
    let path = discovery::gateway_binary(name, paths)?;
    if paths.fixture {
        return terminal::isolated_program(paths, path, args);
    }
    if !path.is_absolute() {
        return Err(invalid());
    }
    Ok(Program::Executable { path, args })
}

pub(super) struct Catalog {
    pub name: &'static str,
    pub data: &'static str,
    pub install: &'static str,
}

impl Catalog {
    pub(super) fn open(
        &self,
        terminals: &TerminalManager,
        req: Request,
        profile: impl FnOnce() -> Result<Paths>,
        extra: impl FnOnce(&Paths, &str, String) -> Result<Program>,
    ) -> Result<Opened> {
        let term = req.terminal;
        let options = SessionOptions {
            namespace: Some(self.name.into()),
            key: format!("{}-task", self.name),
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
        if let Some(opened) = terminals.existing(&options, &owner).map_err(error)? {
            return Ok(opened);
        }
        if term.resume_only || !term.confirmed {
            return Err(invalid());
        }
        let paths = profile()?;
        let mut prefill = None;
        let program = match req.action.as_str() {
            "install" if req.item.is_empty() => {
                if paths.fixture {
                    terminal::isolated_program(
                        &paths,
                        paths.home.join("install"),
                        vec![self.name.into(), self.install.into()],
                    )?
                } else {
                    Program::Executable {
                        path: "/bin/bash".into(),
                        args: vec![
                            "-o".into(),
                            "pipefail".into(),
                            "-c".into(),
                            self.install.into(),
                        ],
                    }
                }
            }
            "command" => {
                let cmd = items(self.data)?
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
                        .strip_prefix(self.name)
                        .and_then(|args| args.strip_prefix(' '))
                        .ok_or_else(invalid)?
                        .split_whitespace()
                        .map(String::from)
                        .collect();
                    executable(self.name, &paths, args)?
                }
            }
            action => extra(&paths, action, req.item)?,
        };
        let opened = terminals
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
            && let Err(e) = terminals.write(opened.id, &input)
        {
            let _ = terminals.close(opened.id);
            return Err(error(e));
        }
        Ok(opened)
    }
}
