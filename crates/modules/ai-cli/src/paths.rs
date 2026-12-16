//! Paths from getConfigPath and the client-specific home methods at c39c72d.
//! A displayed filename is a key, never a path supplied by the renderer.
use super::Client;
use flyenv_shared::{Error, Result};
use std::{env, path::PathBuf};

#[derive(Debug)]
pub(super) struct Paths {
    pub home: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub mcp: PathBuf,
    pub files: Vec<(&'static str, PathBuf)>,
    pub fixture: bool,
    pub search: Vec<PathBuf>,
}

fn unavailable() -> Error {
    Error::new(
        "permission",
        "AI client profile unavailable for this application data root",
    )
}

impl Paths {
    pub(super) fn for_root(client: Client, owner: &std::path::Path) -> Result<Self> {
        let (home, fixture) = Self::profile_home(owner)?;
        Self::resolve(client, home, fixture, |key| {
            if fixture {
                return None;
            }
            env::var_os(key)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
    }
    pub(super) fn profile_home(owner: &std::path::Path) -> Result<(PathBuf, bool)> {
        let root = flyenv_platform::paths::data_dir().map_err(|e| Error::new("permission", e))?;
        if root.canonicalize()? != owner.canonicalize()? {
            return Err(Error::new("permission", "Unexpected profile"));
        }
        if let Some(_root) = env::var_os("FLYENV_POC_HOME") {
            // Alternate app roots cannot inherit access to the user's CLI credentials.
            #[cfg(debug_assertions)]
            if let Some(fixture) = env::var_os("FLYENV_AI_CLI_FIXTURE") {
                let root = PathBuf::from(_root).canonicalize()?;
                let home = PathBuf::from(fixture).canonicalize()?;
                if root.parent().is_none() || home.parent() != Some(&root) || !home.is_dir() {
                    return Err(unavailable());
                }
                return Ok((home, true));
            }
            return Err(unavailable());
        }
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && p.parent().is_some())
            .ok_or_else(unavailable)?;
        Ok((home, false))
    }

    #[cfg(test)]
    pub(super) fn fixture(client: Client, home: PathBuf) -> Result<Self> {
        Self::resolve(client, home, true, |_| None)
    }

    fn resolve(
        client: Client,
        home: PathBuf,
        fixture: bool,
        var: impl Fn(&str) -> Option<PathBuf>,
    ) -> Result<Self> {
        // Client-specific environment overrides are read at request time.
        // Empty values take the original fallback and missing files are never created here.
        let config = match client {
            Client::Kimi => var("KIMI_CODE_HOME").unwrap_or_else(|| home.join(".kimi-code")),
            Client::ClaudeCode => var("CLAUDE_CONFIG_DIR").unwrap_or_else(|| home.join(".claude")),
            Client::Codex => var("CODEX_HOME").unwrap_or_else(|| home.join(".codex")),
            Client::OpenCode => var("OPENCODE_CONFIG_DIR").unwrap_or_else(|| {
                var("XDG_CONFIG_HOME")
                    .unwrap_or_else(|| home.join(".config"))
                    .join("opencode")
            }),
            Client::Antigravity => var("GEMINI_HOME")
                .unwrap_or_else(|| home.join(".gemini"))
                .join("antigravity-cli"),
            Client::CopilotCli => var("COPILOT_HOME")
                .or_else(|| var("COPILOT_CONFIG_DIR"))
                .unwrap_or_else(|| home.join(".copilot")),
        };
        let config = std::path::absolute(config)?;
        let data = if client == Client::OpenCode {
            std::path::absolute(
                var("XDG_DATA_HOME")
                    .unwrap_or_else(|| home.join(".local/share"))
                    .join("opencode"),
            )?
        } else {
            config.clone()
        };
        let mcp = match client {
            Client::Kimi => config.join("mcp.json"),
            // ClaudeCode/config-path.ts places the default file directly in HOME.
            Client::ClaudeCode => if var("CLAUDE_CONFIG_DIR").is_some() {
                &config
            } else {
                &home
            }
            .join(".claude.json"),
            Client::Codex => config.join("config.toml"),
            Client::OpenCode => {
                let jsonc = config.join("opencode.jsonc");
                if jsonc.exists() {
                    jsonc
                } else {
                    config.join("opencode.json")
                }
            }
            Client::Antigravity => config
                .parent()
                .ok_or_else(unavailable)?
                .join("config/mcp_config.json"),
            Client::CopilotCli => config.join("mcp-config.json"),
        };
        let file = |name: &'static str| (name, config.join(name));
        let files = match client {
            Client::Kimi => vec![
                file("config.toml"),
                file("tui.toml"),
                ("mcp.json", mcp.clone()),
            ],
            Client::ClaudeCode => vec![file("settings.json"), file("settings.local.json")],
            Client::Codex => vec![file("config.toml"), file("auth.json")],
            Client::OpenCode => vec![("opencode.jsonc", mcp.clone())],
            Client::Antigravity => vec![file("settings.json"), ("mcp_config.json", mcp.clone())],
            Client::CopilotCli => vec![file("config.json"), ("mcp-config.json", mcp.clone())],
        };
        Ok(Self {
            home,
            config,
            data,
            mcp,
            files,
            fixture,
            search: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn client_defaults_and_file_order_are_distinct() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        for (client, base, names, mcp) in [
            (
                Client::ClaudeCode,
                ".claude",
                "settings.json settings.local.json",
                ".claude.json",
            ),
            (
                Client::Codex,
                ".codex",
                "config.toml auth.json",
                ".codex/config.toml",
            ),
            (
                Client::Kimi,
                ".kimi-code",
                "config.toml tui.toml mcp.json",
                ".kimi-code/mcp.json",
            ),
            (
                Client::OpenCode,
                ".config/opencode",
                "opencode.jsonc",
                ".config/opencode/opencode.json",
            ),
            (
                Client::Antigravity,
                ".gemini/antigravity-cli",
                "settings.json mcp_config.json",
                ".gemini/config/mcp_config.json",
            ),
            (
                Client::CopilotCli,
                ".copilot",
                "config.json mcp-config.json",
                ".copilot/mcp-config.json",
            ),
        ] {
            let paths = Paths::fixture(client, home.clone())?;
            assert_eq!(paths.config, home.join(base));
            assert_eq!(paths.mcp, home.join(mcp));
            assert_eq!(
                paths.files.iter().map(|item| item.0).collect::<Vec<_>>(),
                names.split_whitespace().collect::<Vec<_>>()
            );
            assert_eq!(
                paths.data,
                if client == Client::OpenCode {
                    home.join(".local/share/opencode")
                } else {
                    paths.config
                }
            );
        }
        assert_eq!(fs::read_dir(home)?.count(), 0);
        Ok(())
    }

    #[test]
    fn config_overrides_and_jsonc_precedence() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        let resolve = |client, keys: &[&str]| {
            Paths::resolve(client, home.clone(), false, |key| {
                keys.contains(&key).then(|| home.join(key))
            })
        };
        for (client, key, tail) in [
            (Client::ClaudeCode, "CLAUDE_CONFIG_DIR", ".claude.json"),
            (Client::Codex, "CODEX_HOME", "config.toml"),
            (Client::Kimi, "KIMI_CODE_HOME", "mcp.json"),
            (Client::Antigravity, "GEMINI_HOME", "config/mcp_config.json"),
            (Client::CopilotCli, "COPILOT_CONFIG_DIR", "mcp-config.json"),
        ] {
            assert_eq!(resolve(client, &[key])?.mcp, home.join(key).join(tail));
        }
        assert_eq!(
            resolve(Client::CopilotCli, &["COPILOT_CONFIG_DIR", "COPILOT_HOME"])?.config,
            home.join("COPILOT_HOME")
        );
        let vars = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "OPENCODE_CONFIG_DIR"];
        let xdg = resolve(Client::OpenCode, &vars[..2])?;
        assert_eq!(xdg.config, home.join("XDG_CONFIG_HOME/opencode"));
        assert_eq!(xdg.data, home.join("XDG_DATA_HOME/opencode"));
        let root = home.join("OPENCODE_CONFIG_DIR");
        fs::create_dir(&root)?;
        fs::write(root.join("opencode.json"), "{}")?;
        assert_eq!(
            resolve(Client::OpenCode, &vars)?.files[0],
            ("opencode.jsonc", root.join("opencode.json"))
        );
        fs::write(root.join("opencode.jsonc"), "{}")?;
        assert_eq!(
            resolve(Client::OpenCode, &vars)?.files[0],
            ("opencode.jsonc", root.join("opencode.jsonc"))
        );
        Ok(())
    }
}
