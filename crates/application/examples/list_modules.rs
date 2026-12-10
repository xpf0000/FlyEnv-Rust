//! Inspect actual built-in composition without activating a provider.
use flyenv_application::{AppContext, data_dir};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AppContext::open(data_dir()?)?;
    println!("{}", app.request("application.modules", "{}")?);
    Ok(())
}
