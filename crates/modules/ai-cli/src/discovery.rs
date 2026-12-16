//! AiCli.ts distinguishes a PATH-first version check from a candidates-first
//! terminal launch. The module owns one ScanControl, the application owns the cache.
use super::{Client, paths::Paths};
use flyenv_platform::{
    scan::{self, ScanControl, ScanPermit},
    version_cache::VersionCache,
};
use flyenv_shared::{Error, Result};
use std::{
    cell::Cell,
    env,
    ffi::OsString,
    io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

fn binary(client: Client) -> (&'static str, &'static str) {
    match client {
        Client::Kimi => ("kimi", "ai-cli/kimi/1"),
        Client::ClaudeCode => ("claude", "ai-cli/claude/1"),
        Client::Codex => ("codex", "ai-cli/codex/1"),
        Client::OpenCode => ("opencode", "ai-cli/opencode/1"),
        Client::Antigravity => ("agy", "ai-cli/agy/1"),
        Client::CopilotCli => ("copilot", "ai-cli/copilot/1"),
    }
}

fn candidates(home: &Path, name: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in [
        "/usr/local/bin",
        "/usr/bin",
        "/opt/homebrew/bin",
        "/opt/local/bin",
        ".local/bin",
        "bin",
        ".npm-global/bin",
        ".yarn/bin",
        ".volta/bin",
        ".local/share/pnpm",
        "Library/pnpm",
        ".bun/bin",
    ] {
        let path = home.join(dir).join(name);
        if !files.contains(&path) {
            files.push(path)
        }
    }
    files
}

pub(super) fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

// No debug fixture may fall back to a host command or a symlink out of its bin folder.
fn fixture_bin(paths: &Paths, name: &str) -> Result<PathBuf> {
    let dir = paths.home.join("bin");
    let file = dir.join(name);
    if paths.home.canonicalize()? != paths.home || dir.is_symlink() || file.is_symlink() {
        return Err(Error::new(
            "permission",
            "Unexpected link in AI CLI fixture",
        ));
    }
    Ok(file)
}

/// Use this as argv[0]. Any terminal quoting belongs at the final shell boundary.
pub(super) fn command(client: Client, paths: &Paths) -> Result<PathBuf> {
    named_command(binary(client).0, paths)
}
pub(super) fn named_command(name: &str, paths: &Paths) -> Result<PathBuf> {
    if paths.fixture {
        return fixture_bin(paths, name);
    }
    Ok(candidates(&paths.home, name)
        .into_iter()
        .find(|file| file.exists())
        .unwrap_or_else(|| name.into()))
}

// Probe, status and managed commands must agree on the executable in use.
pub(super) fn gateway_binary(name: &str, paths: &Paths) -> Result<PathBuf> {
    if paths.fixture {
        return fixture_bin(paths, name);
    }
    Ok(paths
        .search
        .iter()
        .map(|p| p.join(name))
        .chain(candidates(&paths.home, name))
        .find(|file| file.is_absolute() && executable(file))
        .unwrap_or_else(|| name.into()))
}

fn display(client: Client, text: &str) -> String {
    let text = text.trim();
    match client {
        Client::OpenCode => text.rsplit('\n').next().unwrap_or_default().trim().into(),
        Client::CopilotCli => {
            // First [0-9]+.[0-9]+.[0-9]+ anywhere, without normalizing leading zeros.
            let bytes = text.as_bytes();
            let mut start = 0;
            while start < bytes.len() {
                if !bytes[start].is_ascii_digit() {
                    start += 1;
                    continue;
                }
                let mut end = start;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1
                }
                let next = end;
                for dot in 1..=2 {
                    if bytes.get(end) != Some(&b'.')
                        || !bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
                    {
                        break;
                    }
                    end += 1;
                    while end < bytes.len() && bytes[end].is_ascii_digit() {
                        end += 1
                    }
                    if dot == 2 {
                        return text[start..end].to_owned();
                    }
                }
                start = next;
            }
            text.into()
        }
        _ => text.into(),
    }
}

#[derive(Clone, Copy)]
pub(super) enum Tool {
    Coding(Client),
    Hermes,
    OpenClaw,
}
impl Tool {
    fn binary(self) -> (&'static str, &'static str) {
        match self {
            Self::Coding(client) => binary(client),
            Self::Hermes => ("hermes", "ai-cli/hermes/1"),
            Self::OpenClaw => ("openclaw", "ai-cli/openclaw/1"),
        }
    }
}
struct Probe<'a> {
    tool: Tool,
    paths: &'a Paths,
    search: OsString,
    permit: ScanPermit<'a>,
    cache: &'a VersionCache,
    force: bool,
}
impl Probe<'_> {
    fn run(&self, bin: &Path) -> io::Result<String> {
        // Keep the invoked symlink name for multi-call launchers. VersionCache
        // independently checks the resolved target and fingerprint before publication.
        let mut cmd = Command::new(bin);
        cmd.arg("--version")
            .env("PATH", &self.search)
            .env("HOME", &self.paths.home);
        let limit = Duration::from_secs(5);
        let out = if self.paths.fixture {
            cmd.current_dir(&self.paths.home);
            flyenv_platform::command::isolated_output(&mut cmd, limit, || self.permit.check())?
        } else {
            self.permit.command_output(&mut cmd, limit)?
        };
        if !out.status.success() {
            return Err(io::Error::other("AI CLI version command failed"));
        }
        let mut value = out.stdout;
        value.extend(out.stderr);
        let text = String::from_utf8_lossy(&value);
        Ok(match self.tool {
            Tool::Coding(client) => display(client, &text),
            Tool::Hermes | Tool::OpenClaw => text.trim().into(),
        })
    }
    fn first(&self, attempts: impl IntoIterator<Item = PathBuf>) -> Result<String> {
        let rule = self.tool.binary().1;
        for file in attempts {
            self.permit.check()?;
            if !executable(&file) {
                continue;
            }
            // Forced refresh rejects a previous cache entry but still validates
            // and publishes the new result for unchanged package-manager shims.
            let probed = Cell::new(false);
            let result = self.cache.version(
                &file,
                rule,
                || self.permit.check(),
                |v| (!self.force || probed.get()) && v.len() <= 65536,
                |_| {
                    probed.set(true);
                    self.run(&file)
                },
            );
            self.permit.check()?;
            if matches!(self.tool, Tool::OpenClaw) {
                return result
                    .ok()
                    .filter(|value| !value.trim().is_empty())
                    .ok_or_else(|| Error::new("cli", "OpenClaw version unavailable"));
            }
            if let Ok(value) = result {
                return Ok(value);
            }
        }
        self.permit.check()?;
        Ok(String::new())
    }
}

pub(super) fn version(
    client: Client,
    paths: &Paths,
    cache: &VersionCache,
    scans: &ScanControl,
    force: bool,
) -> Result<String> {
    probe(Tool::Coding(client), paths, cache, scans, force)
}
pub(super) fn probe(
    tool: Tool,
    paths: &Paths,
    cache: &VersionCache,
    scans: &ScanControl,
    force: bool,
) -> Result<String> {
    scan::with_deadline(scan::deadline(), || {
        let permit = scans.start()?;
        let name = tool.binary().0;
        let (search, attempts) = if matches!(tool, Tool::OpenClaw) && !paths.fixture {
            let file = gateway_binary(name, paths)?;
            let search = env::join_paths(&paths.search).map_err(io::Error::other)?;
            (
                search,
                if file.is_absolute() {
                    vec![file]
                } else {
                    vec![]
                },
            )
        } else if paths.fixture {
            let file = fixture_bin(paths, name)?;
            (paths.home.join("bin").into_os_string(), vec![file])
        } else {
            let dirs = &paths.search;
            let search = env::join_paths(dirs).map_err(io::Error::other)?;
            // Resolve the bare command once from this request's PATH. A
            // failing launch then falls back to known locations in source order.
            let active = dirs
                .iter()
                .map(|dir| dir.join(name))
                .find(|bin| executable(bin));
            let files = active
                .into_iter()
                .chain(candidates(&paths.home, name))
                .collect();
            (search, files)
        };
        Probe {
            tool,
            paths,
            search,
            permit,
            cache,
            force,
        }
        .first(attempts)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_platform::command::Cancellation;
    use std::{fs, os::unix::fs::symlink, time::Instant};

    fn stub(file: &Path, body: &str) -> Result<()> {
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(
            file,
            format!("#!/bin/sh\n[ \"$1\" = --version ] || exit 31\n{body}\n"),
        )?;
        fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
        Ok(())
    }

    #[test]
    fn source_search_order_and_version_formats() {
        let root = Path::new("/mock home");
        let paths = candidates(root, "codex");
        assert_eq!(paths.len(), 12);
        assert_eq!(paths[0], Path::new("/usr/local/bin/codex"));
        assert_eq!(paths[2], Path::new("/opt/homebrew/bin/codex"));
        assert_eq!(paths[4], root.join(".local/bin/codex"));
        assert_eq!(paths[6], root.join(".npm-global/bin/codex"));
        assert_eq!(paths[11], root.join(".bun/bin/codex"));
        assert_eq!(display(Client::OpenCode, " warning\n  2.3.4  \n"), "2.3.4");
        assert_eq!(
            display(Client::CopilotCli, "v17 © GitHub Copilot CLI 1.02.3.45"),
            "1.02.3"
        );
        assert_eq!(display(Client::CopilotCli, " preview \n"), "preview");
        assert_eq!(display(Client::Codex, " a\n b \n"), "a\n b");
    }

    #[test]
    fn failed_empty_and_successful_probes_in_order() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let paths = Paths::fixture(Client::Codex, root.clone())?;
        let scripts = ["path CLI", "empty CLI", "local CLI", "ignored"]
            .map(|dir| root.join(dir).join("codex"));
        stub(&scripts[0], "echo invalid; exit 7")?;
        stub(&scripts[1], "printf '   '")?;
        stub(&scripts[2], "printf 'codex '; printf '1.2.3' >&2")?;
        stub(&scripts[3], "echo forbidden > ran")?;
        let cache = VersionCache::new(root.clone());
        let scans = ScanControl::default();
        let probe = Probe {
            tool: Tool::Coding(Client::Codex),
            paths: &paths,
            cache: &cache,
            permit: scans.start()?,
            search: root.clone().into(),
            force: false,
        };
        assert_eq!(probe.first(scripts[..2].to_vec())?, "");
        assert_eq!(probe.first(scripts)?, "codex 1.2.3");
        assert!(!root.join("ran").exists());
        Ok(())
    }

    #[test]
    fn forced_refresh_replaces_cached_shim_output_and_respects_file_identity() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let home = root.join("mock home");
        fs::create_dir(&home)?;
        let paths = Paths::fixture(Client::Codex, home.clone())?;
        let scans = ScanControl::default();
        let cache = VersionCache::new(root);
        let check = |force| version(Client::Codex, &paths, &cache, &scans, force);
        assert_eq!(check(false)?, "");
        let file = command(Client::Codex, &paths)?;
        assert_eq!(file, home.join("bin/codex"));
        stub(
            &file,
            "echo call >> calls; read -r v < version; echo \"$v\"",
        )?;
        fs::write(home.join("version"), "first\n")?;
        assert_eq!(check(false)?, "first");
        fs::write(home.join("version"), "second\n")?;
        assert_eq!(check(false)?, "first");
        assert_eq!(check(true)?, "second");
        assert_eq!(check(false)?, "second");
        assert_eq!(fs::read_to_string(home.join("calls"))?, "call\ncall\n");
        stub(&file, "echo replaced")?;
        assert_eq!(check(false)?, "replaced");
        fs::remove_file(&file)?;
        assert_eq!(check(false)?, "");
        symlink(home.join("version"), &file)?;
        assert!(check(false).is_err());
        assert!(command(Client::Codex, &paths).is_err());
        Ok(())
    }

    #[test]
    fn closed_or_expired_query_does_not_run_cli() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let paths = Paths::fixture(Client::Kimi, root.clone())?;
        stub(&command(Client::Kimi, &paths)?, "echo called > ran")?;
        let cache = VersionCache::new(root.clone());
        let scans = ScanControl::default();
        let check = || version(Client::Kimi, &paths, &cache, &scans, false);
        let cancel = Cancellation::default();
        cancel.cancel();
        assert!(cancel.run(check).is_err());
        assert!(scan::with_deadline(Instant::now(), check).is_err());
        assert!(!root.join("ran").exists());
        Ok(())
    }
}
