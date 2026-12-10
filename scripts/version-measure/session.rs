//! Copied into an isolated revision by measure-version-discovery.py.
use flyenv_application::{AppContext, data_dir};
use serde_json::{Value, json};
use std::{
    error::Error,
    io::{self, Write},
    time::Instant,
};

fn main() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    let context = AppContext::open(data_dir()?)?;
    // Paths are passed as UTF-8 strings on the wire.
    let dirs: Vec<_> = std::env::args().skip(1).collect();
    let args = json!({"dirs": dirs}).to_string();
    for pass in 0..2 {
        for module in ["nginx", "redis"] {
            let before = Instant::now();
            let result: Value =
                serde_json::from_str(&context.request(&format!("{module}.scan"), &args)?)?;
            println!(
                "{}",
                json!({"module": module, "pass":pass, "items":result,
                "scan_us": before.elapsed().as_micros(), "ready_us": started.elapsed().as_micros()})
            );
            io::stdout().flush()?;
        }
    }
    let before = Instant::now();
    context.request("application.shutdown", "{}")?;
    println!("{}", json!({"shutdown_us":before.elapsed().as_micros()}));
    Ok(())
}
