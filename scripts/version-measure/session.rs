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
    let batch = std::env::var_os("FLYENV_MEASURE_BATCH").is_some();
    for pass in 0..2 {
        if batch {
            let targets = ["nginx", "redis"].map(|module| json!({"module":module,"dirs":dirs}));
            let body = json!({"targets":targets,"mode":"refresh"}).to_string();
            let lists: Vec<Value> =
                serde_json::from_str(&context.request("application.installed", &body)?)?;
            for list in lists {
                if list["state"] != "ready" {
                    return Err(format!("Batch lookup: {list}").into());
                }
                println!(
                    "{}",
                    json!({"module":list["module"],"pass":pass,"items":list["items"]})
                );
            }
            io::stdout().flush()?;
            continue;
        }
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
    if std::env::var_os("FLYENV_MEASURE_PAUSE_BEFORE_SHUTDOWN").is_some() {
        println!("{}", json!({"awaiting_shutdown":true}));
        io::stdout().flush()?;
        loop {
            std::thread::park();
        }
    }
    let before = Instant::now();
    context.request("application.shutdown", "{}")?;
    println!("{}", json!({"shutdown_us":before.elapsed().as_micros()}));
    Ok(())
}
