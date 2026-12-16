use super::{Client, Error, Paths, Result, discovery};
use flyenv_platform::command::{catalog_output, isolated_output};
use std::{process::Command, time::Duration};

fn failed() -> Error {
    Error::new("cli", "The client could not finish this operation.")
}

pub(super) fn run_cli(client: Client, paths: &Paths, args: &[&str]) -> Result<Vec<u8>> {
    let mut command = Command::new(discovery::command(client, paths)?);
    command.current_dir(&paths.home).args(args);
    let timeout = Duration::from_secs(25);
    let mut output = if paths.fixture {
        command
            .env_clear()
            .env("HOME", &paths.home)
            .env("PATH", "/usr/bin:/bin");
        isolated_output(&mut command, timeout, || Ok(()))
    } else {
        command.envs(crate::terminal::environment(paths)?);
        catalog_output(&mut command, timeout)
    }
    .map_err(|_| failed())?;
    if !output.status.success() {
        return Err(failed());
    }
    if output.stdout.is_empty() {
        return Ok(output.stderr);
    }
    if client == Client::CopilotCli && args.starts_with(&["mcp", "add"]) {
        output.stdout.push(b'\n');
        output.stdout.extend(output.stderr);
    }
    Ok(output.stdout)
}
