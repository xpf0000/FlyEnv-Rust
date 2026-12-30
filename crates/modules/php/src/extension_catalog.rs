//! Select a source from the scanned installation. The UI only chooses a row.
mod approval;
#[cfg(test)]
mod port_tests;
mod removal;
use super::{
    extension_folder::config_for,
    extension_packages::{ExtensionPackage, parse},
    *,
};
use flyenv_core::package_manager::catalog::related::{self, Search};
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_shared::Error;
use serde::Serialize;

pub(super) const TAP: &str = "shivammathur/extensions";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    bin: PathBuf,
    list: bool,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum Source {
    Brew,
    Port,
    Default,
    Static,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Catalog {
    source: Source,
    manager_path: String,
    elevated: bool,
    missing_tap: &'static str,
    output_dir: PathBuf,
    rows: Vec<ExtensionPackage>,
}

impl PhpModule {
    pub(super) fn extension_catalog(&self, query: Query) -> Result<Catalog> {
        let paths = self.paths(&query.bin)?;
        let origin = lock(&self.verified)?
            .get(&query.bin)
            .map(|i| i.source)
            .ok_or_else(|| Error::new("selection", "Select a scanned PHP installation"))?;
        let source = match origin {
            "Homebrew" if query.list || related::in_active_cellar(&query.bin)? => Source::Brew,
            "MacPorts" => Source::Port,
            _ if config_for(&paths.cli)?.is_file() => Source::Default,
            _ => Source::Static,
        };
        let mut catalog = Catalog {
            source,
            manager_path: String::new(),
            elevated: false,
            missing_tap: "",
            output_dir: self.owner.path.join("xdebug"),
            rows: Vec::new(),
        };
        if !query.list {
            return Ok(catalog);
        }
        let series = &paths.series;
        let (manager, found) = match source {
            Source::Brew => (
                PackageSource::Brew,
                related::search(Search::Formula {
                    tap: TAP,
                    pattern: &format!(r"/shivammathur\/extensions\/[\s\S]+{series}$/"),
                    installation: &query.bin,
                })?,
            ),
            Source::Port => (
                PackageSource::Port,
                related::search(Search::Port {
                    prefix: &format!("php{}-", series.replace('.', "")),
                })?,
            ),
            _ => return Ok(catalog),
        };
        catalog.manager_path = found.program.path;
        catalog.elevated = found.program.elevated;
        catalog.missing_tap = found.missing_tap.unwrap_or_default();
        catalog.rows = parse(manager, series, &found.output);
        if manager == PackageSource::Brew
            && let Some(redis) = catalog.rows.iter_mut().find(|row| row.name == "phpredis")
            && let Some(cellar) = query.bin.ancestors().find(|p| p.ends_with("Cellar"))
            && let Some(prefix) = cellar.parent()
        {
            redis.dependencies = redis_dependencies(prefix, series);
        }
        if self.paths(&query.bin)?.cli != paths.cli {
            return Err(Error::new(
                "superseded",
                "PHP changed during the package catalog query",
            ));
        }
        Ok(catalog)
    }
}

// The private scan directory intentionally excludes Homebrew conf.d. Only use
// the serializers required by this PHP series' installed phpredis build.
fn redis_dependencies(prefix: &Path, series: &str) -> Vec<String> {
    let opt = prefix.join("opt");
    let receipt = opt.join(format!("phpredis@{series}/INSTALL_RECEIPT.json"));
    let Some(json) = std::fs::read(receipt)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
    else {
        return Vec::new();
    };
    let Some(deps) = json["runtime_dependencies"].as_array() else {
        return Vec::new();
    };
    ["igbinary", "msgpack"]
        .into_iter()
        .filter_map(|name| {
            let formula = format!("{TAP}/{name}@{series}");
            let library = opt.join(format!("{name}@{series}/{name}.so"));
            if !deps.iter().any(|dep| dep["full_name"] == formula) || !library.is_file() {
                return None;
            }
            let path = library.to_str()?;
            (!path.contains(['"', '\\', '$']) && !path.contains(char::is_control))
                .then(|| path.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests;
