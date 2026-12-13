use super::{Action, Request, Source, Tool, managers, output};
use flyenv_core::package_manager::catalog;
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_platform::{command::command_output, discovery_env::DiscoveryEnvironment};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, Program};
use std::{
    collections::BTreeMap,
    env,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

const NVM: &str = r#"
nvm_script=$1
shift
load_nvm() {
    if [ -d "$NVM_DIR" ]; then
        . "$nvm_script"
    else
        . "$nvm_script" --no-use
    fi
}
load_nvm && declare -F nvm >/dev/null && nvm "$@"
"#;
const OFFICIAL: &str = r#"
body=$(curl -q -fsSL --proto '=https' --proto-redir '=https' "$1") || exit $?
[ -n "$body" ] || exit 1
exec /bin/bash --noprofile --norc <<< "$body"
"#;
const PORT: &str = r#"
run_port() {
    if [ "$port" = /opt/local/bin/port ]; then
        /usr/bin/sudo /opt/local/bin/port "$@"
    else
        "$port" "$@"
    fi
}
port=$1
run_port -f deactivate libuuid || exit $?
run_port clean -v "$2" || exit $?
run_port install -v "$2"
"#;

fn as_text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| Error::new("path", "Invalid manager path"))
}

fn package_bin(source: PackageSource) -> Option<PathBuf> {
    catalog::locate(source, false)
        .ok()??
        .parent()
        .map(Path::to_owned)
}

fn fnm(paths: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    paths.map(|dir| dir.join("fnm")).find(|file| {
        file.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

pub(super) struct Manager {
    pub(super) tool: Tool,
    home: PathBuf,
    path: Option<PathBuf>,
    vars: BTreeMap<String, String>,
}

impl Manager {
    pub(super) fn find(tool: Tool) -> Result<Self> {
        let home = managers::absolute_env("HOME")
            .filter(|dir| dir.is_dir())
            .ok_or_else(|| Error::new("path", "Missing home directory"))?;
        let mut vars = BTreeMap::from([
            ("BASH_ENV".into(), String::new()),
            ("ENV".into(), String::new()),
            ("CDPATH".into(), String::new()),
        ]);
        // Finder may omit the package managers from PATH. The official fnm
        // installer also needs to be able to find brew in the same environment.
        let brew = package_bin(PackageSource::Brew);
        let port = package_bin(PackageSource::Port);
        let dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter(|p| p.is_absolute())
            .collect();
        let extra = brew
            .iter()
            .chain(port.iter())
            .filter(|dir| !dirs.contains(dir));
        let path = env::join_paths(dirs.iter().chain(extra.clone()))
            .map_err(|e| Error::new("environment", e))?;
        vars.insert(
            "PATH".into(),
            path.into_string()
                .map_err(|_| Error::new("environment", "Invalid PATH"))?,
        );
        let path = match tool {
            Tool::Fnm => fnm(dirs
                .iter()
                .cloned()
                .chain(managers::fnm_root(None))
                .chain(extra.cloned())),
            Tool::Nvm => {
                let root = managers::nvm_root()
                    .ok_or_else(|| Error::new("path", "Missing NVM directory"))?;
                vars.insert("NVM_DIR".into(), as_text(&root)?.into());
                let script = root.join("nvm.sh");
                if script.try_exists()? {
                    script.is_file().then_some(script)
                } else {
                    // The brew wrapper creates directories and links on source.
                    // Use the implementation directly and preserve NVM_DIR as
                    // the data root for probes, actions and runtime admission.
                    brew.as_deref()
                        .and_then(|bin| {
                            bin.parent()
                                .map(|prefix| prefix.join("opt/nvm/libexec/nvm.sh"))
                        })
                        .filter(|file| file.is_file())
                }
            }
        };
        Ok(Self {
            tool,
            home,
            path,
            vars,
        })
    }

    fn run(&self, body: &str, args: &[&str]) -> CommandSpec {
        let mut argv = vec![
            "--noprofile".into(),
            "--norc".into(),
            "-c".into(),
            format!("unset PREFIX\n{body}"),
            "flyenv-node".into(),
        ];
        argv.extend(args.iter().map(|s| (*s).into()));
        CommandSpec {
            program: Program::Executable {
                path: "/bin/bash".into(),
                args: argv,
            },
            cwd: Some(self.home.clone()),
            env: self.vars.clone(),
        }
    }

    fn invoke(&self, args: &[&str]) -> Result<CommandSpec> {
        let bin = self
            .path
            .as_deref()
            .ok_or_else(|| Error::new("managerMissing", "Node version manager is missing"))?;
        let mut command = vec![as_text(bin)?];
        command.extend_from_slice(args);
        let body = match self.tool {
            Tool::Nvm => NVM,
            Tool::Fnm => r#"exec "$@""#,
        };
        Ok(self.run(body, &command))
    }

    fn query(&self, args: &[&str]) -> Result<Output> {
        let spec = self.invoke(args)?;
        let Program::Executable { path, args } = spec.program else {
            return Err(Error::new(
                "manager",
                "Expected an executable manager probe",
            ));
        };
        Ok(command_output(
            Command::new(path)
                .args(args)
                .envs(spec.env)
                .current_dir(&self.home)
                .env("NO_COLOR", "1")
                .env("TERM", "dumb"),
            Duration::from_secs(8),
        )?)
    }

    pub(super) fn version(&self) -> Result<Option<String>> {
        if self.path.is_none() {
            return Ok(None);
        }
        let result = self.query(&["--version"])?;
        let text = output::plain(&result.stdout);
        Ok(
            (result.status.success() && text.bytes().any(|c| c.is_ascii_digit()))
                .then(|| text.trim().into()),
        )
    }

    pub(super) fn list(&self) -> Result<(Vec<String>, String)> {
        // nvm alias creates alias/lts. A fresh Homebrew installation has no
        // user data yet, so do not ask it to enumerate aliases.
        let result =
            if self.tool == Tool::Nvm && managers::nvm_root().is_some_and(|root| !root.is_dir()) {
                self.query(&["ls", "--no-alias"])?
            } else {
                self.query(&["ls"])?
            };
        let text = output::plain(&result.stdout);
        // nvm returns 3 when no installed version matches.
        let no_match = self.tool == Tool::Nvm
            && result.status.code() == Some(3)
            && text
                .lines()
                .any(|line| matches!(line.trim(), "N/A" | "N/A *"));
        if !(result.status.success() || no_match) {
            return Err(Error::new(
                "managerFailed",
                format!("{} ls ({})", self.tool.name(), result.status),
            ));
        }
        Ok(output::listing(self.tool, &text))
    }

    pub(super) fn detect_root(&self) -> Option<PathBuf> {
        let result = self.query(&["env", "--shell", "zsh"]).ok()?;
        if !result.status.success() {
            return None;
        }
        output::fnm_dir(std::str::from_utf8(&result.stdout).ok()?)
    }

    pub(super) fn runtime(&self, detected: Option<PathBuf>, version: &str) -> Result<PathBuf> {
        let path = match self.tool {
            Tool::Nvm => managers::nvm_root()
                .map(|root| root.join(format!("versions/node/v{version}/bin/node"))),
            Tool::Fnm => managers::fnm_root(detected)
                .map(|root| root.join(format!("node-versions/v{version}/installation/bin/node"))),
        }
        .filter(|path| path.is_file())
        .ok_or_else(|| Error::new("superseded", "Cannot verify the installed runtime"))?;
        Ok(path.canonicalize()?)
    }

    pub(super) fn command(
        &self,
        req: &Request,
        environment: &DiscoveryEnvironment,
    ) -> Result<CommandSpec> {
        let version = req.version.as_str();
        match req.action {
            Action::Install => self.invoke(&["install", version]),
            Action::Uninstall => self.invoke(&["uninstall", version]),
            Action::Default if self.tool == Tool::Nvm => {
                self.invoke(&["alias", "default", version])
            }
            Action::Default => self.invoke(&["default", version]),
            Action::InstallTool => self.install(req.source, environment),
        }
    }

    fn install(&self, source: Source, environment: &DiscoveryEnvironment) -> Result<CommandSpec> {
        let package = match source {
            Source::Shell => {
                let url = match self.tool {
                    Tool::Fnm => "https://fnm.vercel.app/install",
                    Tool::Nvm => "https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.4/install.sh",
                };
                return Ok(self.run(OFFICIAL, &[url]));
            }
            Source::Brew => PackageSource::Brew,
            Source::Port => PackageSource::Port,
        };
        let bin = catalog::locate(package, false)?
            .ok_or_else(|| Error::new("managerMissing", "Package manager is missing"))?;
        let name = self.tool.name();
        if package == PackageSource::Port {
            return Ok(self.run(PORT, &[as_text(&bin)?, name]));
        }
        if !environment.brew_has_cellar(&bin)? {
            return Err(Error::new(
                "managerMissing",
                "Homebrew Cellar is unavailable",
            ));
        }
        Ok(self.run(
            r#"exec "$1" install --verbose "$2""#,
            &[as_text(&bin)?, name],
        ))
    }
}
