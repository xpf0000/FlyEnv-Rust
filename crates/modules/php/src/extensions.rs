//! Read the exact row's PHP and Zend extensions without changing the running pool.
use super::*;
use flyenv_platform::{command::command_output, version_cache::Fingerprint};
use flyenv_shared::Error;
use std::{collections::BTreeSet, process::Command, time::Duration};

const MARKER: &[u8] = b"FLYENV_LOADED_EXTENSIONS=";
const SCRIPT: &str = "echo 'FLYENV_LOADED_EXTENSIONS='.json_encode(array_values(array_unique(array_merge(get_loaded_extensions(),get_loaded_extensions(true)))));";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub(super) bin: PathBuf,
}

fn parse(stdout: &[u8]) -> Result<Vec<String>> {
    // Unrelated startup notices may not even be UTF-8.
    let line = stdout
        .split(|c| *c == b'\n')
        .find_map(|line| line.strip_prefix(MARKER))
        .ok_or_else(|| {
            Error::new(
                "phpExtensions",
                "The selected PHP did not return its loaded extensions",
            )
        })?;
    let invalid = || {
        Error::new(
            "phpExtensions",
            "The selected PHP returned an invalid loaded-extension list",
        )
    };
    let names: Vec<String> = serde_json::from_slice(line).map_err(|_| invalid())?;
    let mut unique = BTreeSet::new();
    for name in names {
        let name = name.trim();
        if name.is_empty() {
            return Err(invalid());
        }
        unique.insert(name.to_lowercase());
    }
    Ok(unique.into_iter().collect())
}

impl PhpModule {
    pub(super) fn loaded_extensions(&self, row: Row) -> Result<Vec<String>> {
        let (paths, cli, ini) = {
            let _guard = lock(&self.files)?;
            let paths = self.paths(&row.bin)?;
            let cli = Fingerprint::read(&paths.cli)?;
            self.prepare(&paths)?;
            let ini = Fingerprint::read(&paths.ini)?;
            (paths, cli, ini)
        };
        let directory = paths
            .cli
            .parent()
            .ok_or_else(|| Error::new("selection", "Invalid PHP CLI path"))?;
        // Use the pool's private scan directory as well as its main ini.
        // Release the document lock while the supervised read is in flight.
        let output = command_output(
            Command::new(&paths.cli)
                .arg("-c")
                .arg(&paths.ini)
                .args(["-r", SCRIPT])
                .env("PHP_INI_SCAN_DIR", paths.dir.join("ini-scan"))
                .current_dir(directory),
            Duration::from_secs(30),
        )?;
        if !output.status.success() {
            return Err(Error::new(
                "phpExtensions",
                format!("PHP extension query failed ({})", output.status),
            ));
        }
        let names = parse(&output.stdout)?;
        let _guard = lock(&self.files)?;
        let current = self.paths(&row.bin)?;
        if current.cli != paths.cli
            || Fingerprint::read(&current.cli)? != cli
            || Fingerprint::read(&current.ini)? != ini
        {
            return Err(Error::new(
                "superseded",
                "The selected PHP or its configuration changed. Refresh the extension list.",
            ));
        }
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_marker_survives_noisy_startup_and_deduplicates_zend_extensions() {
        for newline in ["\n", "\r\n"] {
            let mut output = vec![0xff];
            output.extend(format!("Warning: FLYENV_LOADED_EXTENSIONS=ignored{newline}FLYENV_LOADED_EXTENSIONS=[\"Core\",\"curl\",\"Zend OPcache\",\" CURL \"]{newline}trailing").bytes());
            assert_eq!(parse(&output).unwrap(), ["core", "curl", "zend opcache"]);
        }
        assert!(parse(b"FLYENV_LOADED_EXTENSIONS=[]").unwrap().is_empty());
    }

    #[test]
    fn missing_marker_or_any_invalid_name_rejects_the_whole_snapshot() {
        assert!(parse(b"[PHP Modules]\ncurl\n").is_err());
        for data in [
            "bad",
            "{}",
            "false",
            "null",
            "[\"curl\",false]",
            "[\"curl\",\"  \"]",
        ] {
            assert!(parse(format!("FLYENV_LOADED_EXTENSIONS={data}").as_bytes()).is_err());
        }
    }
}
