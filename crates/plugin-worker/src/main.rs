//! Private protocol for reviewed native adapters. No package-provided code is loaded.
mod lease;
mod memory;

use lease::Lease;
use memory::coordinator::{Coordinator, Ticket};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use std::{
    io::{self, BufRead, Read, Write},
    path::PathBuf,
};
type Reply = Result<Value, &'static str>;
const LIMIT: u64 = 1024 * 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: u64,
    method: String,
    args: Value,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Descriptor {
    plugin_id: String,
    module_id: String,
    data_root: PathBuf,
    install_generation: String,
    worker_generation: String,
}
struct Owner {
    lease: Lease,
    engine: memory::Engine,
}
impl Owner {
    fn open(input: Value) -> Result<Self, &'static str> {
        let d: Descriptor =
            serde_json::from_value(input).map_err(|_| "plugin_initialization_failed")?;
        if d.plugin_id != "ai-memory"
            || d.module_id != "ai-memory"
            || d.install_generation.is_empty()
            || d.worker_generation.is_empty()
        {
            return Err("plugin_unavailable");
        }
        let lease = Lease::acquire(&d.data_root)?;
        let engine = memory::Engine::open(d.data_root)?;
        Ok(Self { lease, engine })
    }
    fn dispatch(&self, ticket: &mut Ticket, method: &str, args: Value) -> Reply {
        if !self.lease.valid() {
            return Err("data_root_unavailable");
        }
        if method.len() > 64
            || !method.starts_with(|c: char| c.is_ascii_alphabetic())
            || !method
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || matches!(
                method,
                "constructor" | "prototype" | "init" | "initialize" | "close"
            )
        {
            return Err("plugin_invalid_method");
        }
        let args = args.as_array().ok_or("plugin_invalid_arguments")?;
        Ok(self.engine.call(ticket, method, args))
    }
}
fn send(mut out: impl Write, id: u64, result: Reply) -> io::Result<()> {
    let response = match result {
        Ok(value) => json!({"id":id,"result":value}),
        Err(error) => json!({"id":id,"error":error}),
    };
    serde_json::to_writer(&mut out, &response)?;
    out.write_all(b"\n")?;
    out.flush()
}
fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let queue = Arc::new(Coordinator::default());
    let mut owner = None;
    loop {
        let mut bytes = Vec::new();
        if input
            .by_ref()
            .take(LIMIT + 1)
            .read_until(b'\n', &mut bytes)?
            == 0
        {
            break;
        }
        if bytes.len() as u64 > LIMIT || bytes.last() != Some(&b'\n') {
            break;
        }
        let Ok(Request { id, method, args }) = serde_json::from_slice(&bytes) else {
            break;
        };
        if method == "close" {
            queue.drain();
            send(io::stdout().lock(), id, Ok(json!(true)))?;
            break;
        }
        let result = match (&owner, method.as_str()) {
            (None, "initialize") => match Owner::open(args) {
                Ok(value) => {
                    owner = Some(Arc::new(value));
                    Ok(json!(true))
                }
                Err(code) => {
                    send(io::stdout().lock(), id, Err(code))?;
                    break;
                }
            },
            (None, _) => Err("plugin_not_ready"),
            (Some(current), _) => {
                let current = current.clone();
                let mut ticket = queue.reserve();
                std::thread::Builder::new()
                    .name("plugin-request".into())
                    .spawn(move || {
                        ticket.enter();
                        let result = current.dispatch(&mut ticket, &method, args);
                        if send(io::stdout().lock(), id, result).is_err() {
                            std::process::exit(1)
                        }
                    })?;
                continue;
            }
        };
        send(io::stdout().lock(), id, result)?;
    }
    // Closing the pipe also drains the owner. The lock file is never unlinked.
    queue.drain();
    drop(owner);
    Ok(())
}
