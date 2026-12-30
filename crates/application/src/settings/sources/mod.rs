//! macOS mirror selectors. Homebrew and MacPorts have independent owners.
use crate::{
    AppContext,
    licensing::Empty,
    routes::{encode, parse},
};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::sync::Mutex;

mod brew;
mod macports;

fn error(detail: impl ToString) -> Error {
    Error::new("packageSource", detail)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    source: String,
}

#[derive(Default)]
pub(crate) struct Sources {
    brew: Mutex<()>,
    ports: Mutex<macports::Controller>,
}

impl Sources {
    pub(crate) fn release_previews(&self) {
        *self.ports.lock().unwrap_or_else(|e| e.into_inner()) = Default::default();
    }
}

impl AppContext {
    pub(crate) fn source_operation(&self, operation: &str, body: &str) -> Result<String> {
        let ports = || {
            self.sources
                .ports
                .try_lock()
                .map_err(|_| error("MacPorts busy"))
        };
        match operation {
            "brewSource" => {
                parse::<Empty>(body)?;
                let _guard = flyenv_shared::lock(&self.sources.brew)?;
                encode(brew::current()?)
            }
            "switchBrewSource" => {
                let _guard = self
                    .sources
                    .brew
                    .try_lock()
                    .map_err(|_| error("Homebrew busy"))?;
                encode(brew::switch(parse(body)?, &self.admission.network)?)
            }
            "macPortsSource" => {
                parse::<Empty>(body)?;
                encode(macports::current()?)
            }
            "macPortsPreview" => encode(ports()?.preview(parse(body)?)?),
            "macPortsApply" => encode(ports()?.apply(&self.terminal.terminals, parse(body)?)?),
            "macPortsReport" => encode(ports()?.report(&self.terminal.terminals, parse(body)?)?),
            _ => Err(error("Unknown source operation")),
        }
    }
}
