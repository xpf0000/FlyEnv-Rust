//! Copied into an isolated revision by measure-version-discovery.py.
use flyenv_application::{AppContext, data_dir};
use serde_json::{Value, json};
use std::{
    error::Error,
    fs::OpenOptions,
    io::{self, Write},
    time::Instant,
};

fn phase(name: &str) -> io::Result<()> {
    let log = std::env::var_os("FLYENV_MEASURE_COMMANDS")
        .ok_or_else(|| io::Error::other("missing command trace path"))?;
    writeln!(OpenOptions::new().append(true).open(log)?, "@phase\t{name}")
}

fn main() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    phase("startup")?;
    let context = AppContext::open(data_dir()?)?;
    // The runner inserts a public readiness wait here when supported by this revision.
    // VERSION_MEASURE_ENVIRONMENT_READY
    let startup_us = started.elapsed().as_micros();
    // Paths are passed as UTF-8 strings on the wire.
    let dirs: Vec<_> = std::env::args().skip(1).collect();
    let args = json!({"dirs": dirs}).to_string();
    let batch = std::env::var_os("FLYENV_MEASURE_BATCH").is_some();
    let nginx_installed_load = std::env::var_os("FLYENV_MEASURE_NGINX_INSTALLED_LOAD").is_some();
    for pass in 0..2 {
        if batch {
            phase(&format!("batch-{pass}"))?;
            let targets = ["nginx", "redis"].map(|module| json!({"module":module,"dirs":dirs}));
            let body = json!({"targets":targets,"mode":"refresh"}).to_string();
            let before = Instant::now();
            let lists: Vec<Value> =
                serde_json::from_str(&context.request("application.installed", &body)?)?;
            let batch_us = before.elapsed().as_micros();
            for list in lists {
                if list["state"] != "ready" {
                    return Err(format!("Batch lookup: {list}").into());
                }
                println!(
                    "{}",
                    json!({"module":list["module"],"pass":pass,"items":list["items"],"batch_us":batch_us})
                );
            }
            io::stdout().flush()?;
            continue;
        }
        for module in ["nginx", "redis"] {
            phase(&format!("{module}-{pass}"))?;
            let before = Instant::now();
            let mut prefs_us = None;
            let result: Value = if nginx_installed_load && module == "nginx" {
                let profile: Value =
                    serde_json::from_str(&context.request("nginxPreferences.get", "{}")?)?;
                prefs_us = Some(before.elapsed().as_micros());
                let query =
                    json!({"targets":[{"module":"nginx", "dirs":profile["dirs"]}], "mode":"load"});
                let [list]: [Value; 1] = serde_json::from_str(
                    &context.request("application.installed", &query.to_string())?,
                )?;
                if list["state"] != "ready" {
                    return Err(format!("Installed lookup: {list}").into());
                }
                list["items"].clone()
            } else {
                serde_json::from_str(&context.request(&format!("{module}.scan"), &args)?)?
            };
            let mut row = json!({"module": module, "pass":pass, "items":result,
                "scan_us": before.elapsed().as_micros(), "ready_us": started.elapsed().as_micros()});
            if let Some(prefs_us) = prefs_us {
                row["prefs_us"] = json!(prefs_us);
            }
            println!("{row}");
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
    phase("shutdown")?;
    let before = Instant::now();
    context.request("application.shutdown", "{}")?;
    println!(
        "{}",
        json!({"shutdown_us":before.elapsed().as_micros(), "startup_us":startup_us})
    );
    Ok(())
}
