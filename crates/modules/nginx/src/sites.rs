//! The server owns its generated include and service generation. The application
//! supplies site data from the registered site owner.
use super::*;
use flyenv_core::files;
use flyenv_module_api::preferences::VersionPreferencesProvider;
use flyenv_module_api::service::{Phase, ServiceAction};
use std::{io::ErrorKind, process::Command, time::Duration};

const SITE_INCLUDE: &str = "include flyenv-sites.conf;";
const DEFAULT: &str = include_str!("nginx.conf");

pub(super) fn with_site_include(text: &str) -> String {
    text.replacen("http {\n", &format!("http {{\n    {SITE_INCLUDE}\n"), 1)
}

pub struct SiteConfiguration {
    pub content: String,
    pub warnings: Vec<String>,
    pub ports: BTreeSet<u16>,
}
#[derive(Default)]
pub(crate) struct PreparedSites {
    pub warnings: Vec<String>,
    pub ports: BTreeSet<u16>,
}

pub type SiteSource = Arc<dyn Fn() -> Result<Option<SiteConfiguration>> + Send + Sync>;

fn holds_loopback_port(pid: u32, port: u16) -> bool {
    let Some(tool) = ["/usr/sbin/lsof", "/usr/bin/lsof", "/sbin/lsof"]
        .into_iter()
        .find(|name| Path::new(name).is_file())
    else {
        return false;
    };
    let mut command = Command::new(tool);
    command.args([
        "-nP",
        "-a",
        "-p",
        &pid.to_string(),
        "-iTCP",
        "-sTCP:LISTEN",
        "-Fn",
    ]);
    let listener = format!("n127.0.0.1:{port}");
    flyenv_platform::command::command_output(&mut command, Duration::from_secs(2)).is_ok_and(
        |output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .any(|line| line == listener)
        },
    )
}

impl NginxModule {
    pub fn with_sites(mut self, source: SiteSource) -> Self {
        self.sites = Some(source);
        self
    }

    pub(crate) fn prepare_sites(&self, required: bool) -> Result<PreparedSites> {
        let Some(source) = &self.sites else {
            return Ok(PreparedSites::default());
        };
        let Some(sites) = source()? else {
            return Ok(PreparedSites::default());
        };
        let _write = lock(&self.file_write)?;
        let config = self.read_config()?;
        let include = self.config().with_file_name("flyenv-sites.conf");
        let includes_exist = include.is_symlink() || include.try_exists()?;
        let uses_sites = config.text.lines().any(|line| {
            let Some(directive) = line
                .split('#')
                .next()
                .and_then(|line| line.trim().strip_suffix(';'))
            else {
                return false;
            };
            let mut words = directive.split_whitespace();
            words.next() == Some("include")
                && words.next().is_some_and(|path| {
                    matches!(
                        path,
                        "flyenv-sites.conf" | "\"flyenv-sites.conf\"" | "'flyenv-sites.conf'"
                    )
                })
                && words.next().is_none()
        });
        let can_upgrade = !includes_exist
            && (config.text == FACTORY || config.text == DEFAULT)
            && !sites.content.is_empty()
            && fs::read(files::checked_private_file(&self.config(), &self.root)?)?
                == config.text.as_bytes();
        if !uses_sites && !can_upgrade {
            return if required && !sites.content.is_empty() {
                Err(Error::new(
                    "siteInclude",
                    "Add include flyenv-sites.conf; inside the http block to load managed sites",
                ))
            } else {
                Ok(PreparedSites {
                    warnings: sites.warnings,
                    ..Default::default()
                })
            };
        }
        let state = self.status()?;
        let active = lock(&self.live_site_ports)?;
        for port in &sites.ports {
            if (state.state != Phase::Running || !active.contains(port))
                && let Err(error) =
                    std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, *port))
            {
                let owned = cfg!(unix)
                    && error.kind() == ErrorKind::AddrInUse
                    && state.state == Phase::Running
                    && state.pid.is_some_and(|pid| holds_loopback_port(pid, *port));
                if !owned {
                    return Err(Error::new(
                        "portInUse",
                        format!("Site port {port}: {error}"),
                    ));
                }
            }
        }
        if includes_exist {
            let owned = files::checked_private_file(&include, &self.root)?;
            let previous = files::read_config(&owned, &self.root)?;
            if previous.text != sites.content {
                files::save_private_config(
                    &include,
                    &self.root,
                    &sites.content,
                    &previous.revision,
                )?;
            }
        } else {
            let mut file = tempfile::NamedTempFile::new_in(include.parent().unwrap_or(&self.root))?;
            file.write_all(sites.content.as_bytes())?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&include)
                .map_err(|error| error.error)?;
        }
        if can_upgrade {
            let modified = with_site_include(&config.text);
            if let Err(error) =
                files::save_private_config(&self.config(), &self.root, &modified, &config.revision)
            {
                if let Ok(owned) = files::checked_private_file(&include, &self.root)
                    && fs::read(&owned).is_ok_and(|content| content == sites.content.as_bytes())
                {
                    let _ = fs::remove_file(owned);
                }
                return Err(error);
            }
        }
        Ok(PreparedSites {
            warnings: sites.warnings,
            ports: sites.ports,
        })
    }

    pub fn apply_sites(&self) -> Result<(Vec<String>, bool)> {
        let state = self.status()?;
        let prepared = self.prepare_sites(true)?;
        let staged = state.state != Phase::Running && !prepared.ports.is_empty();
        if state.state == Phase::Running {
            let bin = state
                .bin
                .as_deref()
                .ok_or_else(|| Error::new("service", "Nginx running identity is unavailable"))?;
            self.control(
                ServiceAction::RestartSaved {
                    generation: state.generation,
                },
                Some(bin),
            )?;
        } else if staged {
            let prefs = self.get_preferences()?;
            let selected = Path::new(&prefs.selected);
            if lock(&self.versions)?.contains_key(selected) {
                self.check_config(selected)?;
            }
        }
        Ok((prepared.warnings, staged))
    }
}
