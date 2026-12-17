// One native request per process. This standalone build only grants catalog operations.
#[path = "mod.rs"]
mod backend;

use backend::{Action, dispatch, fault};
use serde_json::json;
use std::{env, io, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::args_os().nth(1).ok_or("missing profile")?);
    let action: Action = serde_json::from_reader(io::stdin().lock())?;
    let result = match action {
        Action::Read | Action::Write(_) | Action::ValidateDirectory(_) => {
            dispatch(&root, action, ())
        }
        Action::OpenPath(_) | Action::OpenTerminal(_) => Err(fault("permissionDenied")),
    };
    let reply = match result {
        Ok(value) => json!({"value":value}),
        Err(err) => json!({"error":err.code}),
    };
    println!("{}", json!({"build":env!("SHORTCUTS_BUILD"),"reply":reply}));
    Ok(())
}
