//! PHP projects bind the CLI companion of a scanned pool, never the FPM process.
use super::*;
use flyenv_core::language_projects::{LanguageProject, ProjectRuntime};
use flyenv_platform::{
    command::{check_active, command_output},
    version_cache::Fingerprint,
};
use flyenv_shared::Error;
use std::{process::Command, time::Duration};

fn changed() -> Error {
    Error::new(
        "selection",
        "The PHP CLI changed. Refresh installed versions",
    )
}

impl PhpModule {
    pub(super) fn cli_install(&self, bin: &Path) -> Result<Option<(PathBuf, discovery::Install)>> {
        Ok(lock(&self.verified)?
            .iter()
            .find(|(fpm, install)| discovery::cli(install, fpm).as_os_str() == bin.as_os_str())
            .map(|(fpm, install)| (fpm.clone(), install.clone())))
    }
}

impl ProjectRuntime for PhpModule {
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        let (fpm, install) = self
            .cli_install(bin)?
            .ok_or_else(|| Error::new("selection", "Select a scanned PHP CLI"))?;
        let expected = install.cli_fingerprint.as_ref().ok_or_else(changed)?;
        if self.paths(&fpm)?.cli != bin
            || bin.canonicalize().ok().as_deref() != Some(bin)
            || expected == &install.fingerprint
            || Fingerprint::read(bin).ok().as_ref() != Some(expected)
        {
            return Err(changed());
        }

        // Keep normal FPM discovery to a single version probe. Check the CLI
        // banner only on binding or launch and reuse the exact file identity.
        let (version, actual) = self.cache.probe_with_fingerprint(
            bin,
            "php-cli/-n/-v/1",
            check_active,
            |version: &String| version == &install.version,
            |path| -> Result<String> {
                if path != bin || &Fingerprint::read(path)? != expected {
                    return Err(changed());
                }
                let out = command_output(
                    Command::new(path)
                        .args(["-n", "-v"])
                        .current_dir(&install.prefix)
                        .env("PHP_INI_SCAN_DIR", ""),
                    Duration::from_secs(5),
                )?;
                let banner = format!("PHP {} (cli)", install.version);
                if !out.status.success() || !out.stdout.starts_with(banner.as_bytes()) {
                    return Err(Error::new("version", format!("Expected {banner}")));
                }
                Ok(install.version.clone())
            },
        )?;
        if &actual != expected
            || self.paths(&fpm)?.cli != bin
            || Fingerprint::read(bin).ok().as_ref() != Some(expected)
            || lock(&self.verified)?.get(&fpm).is_none_or(|current| {
                current.fingerprint != install.fingerprint
                    || current.cli_fingerprint != install.cli_fingerprint
                    || current.version != version
            })
        {
            return Err(changed());
        }
        Ok((version, install.prefix))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if self.cli_install(bin)?.is_none() {
            self.discover_binding(bin)?;
        }
        if self.known(bin)?.0 != project.bin_version {
            return Err(Error::new(
                "selection",
                "The bound PHP version changed. Select the runtime again",
            ));
        }
        Ok(bin)
    }

    fn aliases(&self, project: &LanguageProject) -> &[&str] {
        // A MacPorts php84 must win over an unrelated 'php' in the same directory.
        if Path::new(&project.bin_bin)
            .file_name()
            .is_some_and(|name| name == "php")
        {
            &[]
        } else {
            &["php"]
        }
    }

    fn interactive_sudo(&self) -> bool {
        true
    }
    fn project_pid_file(&self) -> bool {
        true
    }
    fn interactive_sudo_in_groups(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn projects_require_a_matching_scanned_cli_and_reuse_the_version_probe() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let module = PhpModule::new(
            &root,
            VersionCache::new(root.clone()).into(),
            Default::default(),
        )?;
        let prefix = root.join("MacPorts fixture");
        fs::create_dir_all(prefix.join("sbin"))?;
        fs::create_dir_all(prefix.join("bin"))?;
        let fpm = prefix.join("sbin/php-fpm84");
        let cli = prefix.join("bin/php84");
        let calls = prefix.join("calls");
        fs::write(&fpm, "fpm")?;
        let register = || -> Result<()> {
            lock(&module.verified)?.insert(
                fpm.clone(),
                discovery::Install {
                    version: "8.4.23".into(),
                    source: "MacPorts",
                    prefix: prefix.clone(),
                    fingerprint: Fingerprint::read(&fpm)?,
                    cli_fingerprint: Fingerprint::read(&cli).ok(),
                },
            );
            Ok(())
        };
        let replace = |banner: &str| -> Result<()> {
            fs::write(
                &cli,
                format!(
                    "#!/bin/sh\n[ \"$*\" = '-n -v' ] || exit 1\nprintf x >> calls\necho '{banner}'\n"
                ),
            )?;
            fs::set_permissions(&cli, fs::Permissions::from_mode(0o755))?;
            Ok(())
        };
        register()?;
        replace("PHP 8.4.23 (cli)")?;
        assert!(module.known(&cli).is_err());
        register()?;
        assert!(module.known(&fpm).is_err());
        assert_eq!(module.known(&cli)?, ("8.4.23".into(), prefix.clone()));
        assert_eq!(module.known(&cli)?.0, "8.4.23");
        replace("PHP 8.3.2 (cli)")?;
        assert!(module.known(&cli).is_err());
        assert_eq!(fs::read_to_string(&calls)?, "x");
        register()?;
        assert!(module.known(&cli).is_err());
        replace("PHP 8.4.23 (fpm-fcgi)")?;
        register()?;
        assert!(module.known(&cli).is_err());
        replace("PHP 8.4.23 (cli)")?;
        register()?;
        fs::write(&fpm, "replaced")?;
        assert!(module.known(&cli).is_err());
        assert_eq!(fs::read_to_string(&calls)?, "xxx");
        Ok(())
    }

    #[test]
    fn sudo_is_available_only_through_the_interactive_terminal_owner() -> Result<()> {
        use serde_json::{Value, json};
        use std::cell::Cell;

        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let module = PhpModule::new(
            &root,
            VersionCache::new(root.clone()).into(),
            Default::default(),
        )?;

        let row = json!({
            "id": "site", "path": root, "comment": "", "isService": true,
            "binBin": "", "binPath": "", "binVersion": "", "commandType": "command",
            "runCommand": "printf php-test", "runFile": "", "projectPort": 0,
            "configPath": [], "logPath": [], "pidPath": "", "isSudo": true,
            "envVarType": "none", "envVar": "", "envFile": "", "runInTerminal": false
        });
        fs::write(
            module.owner.path.join("projects.json"),
            json!([row]).to_string(),
        )?;
        let dispatched = Cell::new(false);
        let operations = module.projects.operations_with_opener(&module, |command| {
            assert_eq!(command.get_program(), "/usr/bin/osascript");
            let script = fs::read_to_string(Path::new(command.get_args().next().unwrap()))?;
            assert!(script.contains("/usr/bin/sudo -- /bin/zsh -lc "));
            assert!(script.contains("printf php-test"));
            assert!(!dispatched.replace(true));
            Ok(())
        });
        let invoke = |name: &str, body: &str| {
            operations
                .iter()
                .find(|op| op.name == name)
                .unwrap()
                .invoke(body)
        };
        let list: Value = serde_json::from_str(&invoke("projects", "{}")?).unwrap();
        let old_members: Value = serde_json::from_str(&invoke("groupProjects", "{}")?).unwrap();
        assert!(old_members[0].get("terminalRevision").is_none());
        let members: Value = serde_json::from_str(&invoke(
            "groupProjects",
            r#"{"includeTerminalRevision":true}"#,
        )?)
        .unwrap();
        assert_eq!(members[0]["terminalRevision"], list["revision"]);
        let args = json!({"id": members[0]["id"], "revision": members[0]["terminalRevision"]});
        assert_eq!(invoke("projectTerminal", &args.to_string())?, "true");
        assert!(dispatched.get());
        let statuses: Value = serde_json::from_str(&invoke("projectStatuses", "{}")?).unwrap();
        assert_eq!(statuses[0]["state"], "stopped");
        assert!(statuses[0]["pid"].is_null());
        assert_eq!(
            invoke("projectStart", r#"{"id":"site"}"#).unwrap_err().code,
            "unsupported_config"
        );
        let statuses: Value = serde_json::from_str(&invoke("projectStatuses", "{}")?).unwrap();
        assert_eq!(statuses[0]["state"], "error");
        assert!(statuses[0]["pid"].is_null());
        Ok(())
    }
}
