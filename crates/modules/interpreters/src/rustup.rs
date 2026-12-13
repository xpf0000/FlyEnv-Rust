//! Read the selected Rustup installation without invoking its install commands.
use super::rust_roots::{cargo_home, rustup_home};
use flyenv_platform::{
    command::{check_active, isolated_output},
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::{Duration, Instant},
};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);
const PROBE_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_TOOLCHAINS: usize = 256;
const MAX_TARGETS: usize = 1024;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Toolchain {
    pub(super) id: String,
    name: String,
    pub(super) version: String,
    pub(super) is_default: bool,
}

#[derive(Clone, Serialize)]
pub(super) struct Target {
    pub(super) name: String,
    pub(super) installed: bool,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Snapshot {
    pub(super) installed: bool,
    pub(super) toolchains: Vec<Toolchain>,
    pub(super) targets: Vec<Target>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) target_toolchain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) toolchain_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) target_error: Option<String>,
}

#[derive(Default)]
pub(super) struct Catalog {
    reading: Mutex<()>,
    selection: Mutex<Option<Verified>>,
}

struct Verified {
    program: Program,
    toolchains: BTreeMap<String, ToolchainIdentity>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Program {
    path: PathBuf,
    identity: Fingerprint,
    pub(super) cargo_home: PathBuf,
    pub(super) rustup_home: PathBuf,
    pub(super) cwd: PathBuf,
}

#[derive(PartialEq, Eq)]
struct ToolchainIdentity {
    path: PathBuf,
    dev: u64,
    ino: u64,
    cargo: Fingerprint,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Reveal {
    pub(super) id: String,
}

fn executable(path: &Path) -> Result<Fingerprint> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
        return Err(Error::new(
            "version",
            format!("Not executable: {}", path.display()),
        ));
    }
    Ok(Fingerprint::read(path)?)
}

impl Program {
    pub(super) fn detect() -> Result<Option<Self>> {
        let (Some(cargo), Some(rustup)) = (cargo_home(), rustup_home()) else {
            return Ok(None);
        };
        Self::in_roots(cargo, rustup)
    }

    fn in_roots(cargo_home: PathBuf, rustup_home: PathBuf) -> Result<Option<Self>> {
        let cwd = env::current_dir()?;
        let cargo_home = cwd.join(cargo_home);
        let rustup_home = cwd.join(rustup_home);
        let path = cargo_home.join("bin/rustup");
        match path.symlink_metadata() {
            Ok(_) => Ok(Some(Self {
                identity: executable(&path)?,
                path,
                cargo_home,
                rustup_home,
                cwd,
            })),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn check(&self) -> Result<()> {
        let current = Self::detect()?;
        if current.as_ref() != Some(self) {
            return Err(Error::new(
                "superseded",
                "Rustup installation changed. Refresh the list.",
            ));
        }
        Ok(())
    }

    fn command(&self, path: &Path) -> Command {
        let mut cmd = Command::new(path);
        cmd.env_clear()
            .current_dir(&self.cwd)
            .env("PATH", "/usr/bin:/bin")
            .env("CARGO_HOME", &self.cargo_home)
            .env("RUSTUP_HOME", &self.rustup_home)
            .env("RUSTUP_AUTO_INSTALL", "0")
            .env("LC_ALL", "C");
        for name in ["HOME", "RUSTUP_TOOLCHAIN"] {
            if let Some(value) = env::var_os(name) {
                cmd.env(name, value);
            }
        }
        cmd
    }

    fn query<const N: usize>(&self, action: [&str; N]) -> Result<String> {
        output(self.command(self.path()).args(action), COMMAND_TIMEOUT)
    }

    fn active_toolchain(&self) -> Result<String> {
        let text = self.query(["show", "active-toolchain"])?;
        text.split_whitespace()
            .next()
            .filter(|id| valid_id(id))
            .map(str::to_owned)
            .ok_or_else(|| Error::new("rustup", "No active Rustup toolchain"))
    }

    pub(super) fn default_host(&self) -> Result<String> {
        let text = self.query(["show"])?;
        text.lines()
            .find_map(|line| line.strip_prefix("Default host:"))
            .map(str::trim)
            .filter(|host| valid_id(host))
            .map(str::to_owned)
            .ok_or_else(|| Error::new("rustup", "Rustup did not report its default host"))
    }
}

fn output(cmd: &mut Command, timeout: Duration) -> Result<String> {
    let result = isolated_output(cmd, timeout, check_active)?;
    if !result.status.success() {
        let detail: String = String::from_utf8_lossy(&result.stderr)
            .trim()
            .chars()
            .take(512)
            .collect();
        return Err(Error::new(
            "rustup",
            format!("{}: {}", result.status, detail),
        ));
    }
    String::from_utf8(result.stdout).map_err(|error| Error::new("rustup", error))
}

fn valid_id(id: &str) -> bool {
    id.len() <= 128
        && id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

fn list(text: &str, limit: usize, marker: impl Fn(&str) -> bool) -> Result<Vec<(String, bool)>> {
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line == "no installed toolchains" {
            continue;
        }
        let end = line.find(char::is_whitespace).unwrap_or(line.len());
        let (id, status) = line.split_at(end);
        if !valid_id(id) {
            return Err(Error::new("rustup", "Invalid Rustup list entry"));
        }
        if seen.insert(id) {
            if rows.len() >= limit {
                return Err(Error::new("rustup", "Rustup list exceeds its limit"));
            }
            rows.push((id.into(), marker(status.trim())));
        }
    }
    Ok(rows)
}

fn toolchain_list(text: &str) -> Result<Vec<(String, bool)>> {
    // Rustup releases have used both markers. In both cases a default is explicit.
    list(text, MAX_TOOLCHAINS, |marker| {
        matches!(marker, "(active, default)" | "(default)")
    })
}

fn target_list(text: &str) -> Result<Vec<Target>> {
    Ok(list(text, MAX_TARGETS, |marker| marker == "(installed)")?
        .into_iter()
        .map(|(name, installed)| Target { name, installed })
        .collect())
}

fn valid_cargo_version(version: &str) -> bool {
    let base = version.split(['-', '+']).next().unwrap_or_default();
    valid_id(&version.replace('+', "-"))
        && (2..=5).contains(&base.split('.').count())
        && base
            .split('.')
            .all(|field| !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit()))
}

fn cargo_version(text: &str) -> Result<String> {
    let mut fields = text.split_whitespace();
    if fields.next() == Some("cargo")
        && let Some(version) = fields.next().filter(|version| valid_cargo_version(version))
    {
        return Ok(version.into());
    }
    Err(Error::new("version", "Unrecognized cargo version"))
}

impl ToolchainIdentity {
    fn read(program: &Program, id: &str) -> Result<Self> {
        if !valid_id(id) {
            return Err(Error::new("path", "Invalid Rustup toolchain name"));
        }
        // rustup toolchain link may store a symlink to a locally linked toolchain.
        // Only the exact listed ID can resolve here. The canonical target must agree
        // with what the catalog inspected before revealing or changing the toolchain.
        let path = program
            .rustup_home
            .join("toolchains")
            .join(id)
            .canonicalize()?;
        let meta = fs::metadata(&path)?;
        if !meta.is_dir() {
            return Err(Error::new("path", "Rustup toolchain directory is missing"));
        }
        Ok(Self {
            cargo: executable(&path.join("bin/cargo"))?,
            path,
            dev: meta.dev(),
            ino: meta.ino(),
        })
    }

    fn probe(&self, program: &Program, cache: &VersionCache, deadline: Instant) -> Result<String> {
        let cargo = self.path.join("bin/cargo");
        if self.cargo == program.identity {
            return Err(Error::new(
                "version",
                "Expected a toolchain cargo executable",
            ));
        }
        let check = || {
            check_active()?;
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Toolchain probe timed out",
                ));
            }
            Ok(())
        };
        let (version, identity) = cache.probe_with_fingerprint(
            &cargo,
            "rustup/cargo/version/1",
            check,
            |version: &String| valid_cargo_version(version),
            |_| {
                let timeout =
                    COMMAND_TIMEOUT.min(deadline.saturating_duration_since(Instant::now()));
                cargo_version(&output(program.command(&cargo).arg("version"), timeout)?)
            },
        )?;
        if self.cargo != identity {
            return Err(Error::new("superseded", "Toolchain executable changed"));
        }
        Ok(version)
    }
}

impl Catalog {
    pub(super) fn read(&self, cache: &VersionCache) -> Result<Snapshot> {
        let _query = self
            .reading
            .try_lock()
            .map_err(|_| Error::new("busy", "Rustup is refreshing"))?;
        // Any new read invalidates mutation authorization until it completes.
        *lock(&self.selection)? = None;
        let Some(program) = Program::detect()? else {
            return Ok(Snapshot::default());
        };
        let (snapshot, toolchains) = Self::collect(&program, cache)?;
        program.check()?;
        *lock(&self.selection)? = Some(Verified {
            program,
            toolchains,
        });
        Ok(snapshot)
    }

    fn collect(
        program: &Program,
        cache: &VersionCache,
    ) -> Result<(Snapshot, BTreeMap<String, ToolchainIdentity>)> {
        let mut state = Snapshot {
            installed: true,
            ..Snapshot::default()
        };
        let mut verified = BTreeMap::new();
        // Both list commands are independent. Either successful result stays visible.
        let names = program
            .query(["toolchain", "list"])
            .and_then(|text| toolchain_list(&text));
        match program.active_toolchain().and_then(|id| {
            let text = program.query(["target", "list", "--toolchain", &id])?;
            Ok((id, target_list(&text)?))
        }) {
            Ok((id, targets)) => {
                state.target_toolchain = Some(id);
                state.targets = targets;
            }
            Err(error) => state.target_error = Some(error.message),
        }
        match names {
            Ok(names) => {
                let deadline = Instant::now() + PROBE_TIMEOUT;
                for (id, is_default) in names {
                    check_active()?;
                    if Instant::now() >= deadline {
                        state.toolchain_error = Some("Toolchain probe timed out".into());
                        break;
                    }
                    let probe = ToolchainIdentity::read(program, &id).and_then(|identity| {
                        let version = identity.probe(program, cache, deadline)?;
                        Ok((version, identity))
                    });
                    match probe {
                        Ok((version, identity)) => {
                            let name = id.split('-').next().unwrap_or(&id).into();
                            state.toolchains.push(Toolchain {
                                id: id.clone(),
                                name,
                                version,
                                is_default,
                            });
                            verified.insert(id, identity);
                        }
                        Err(error) => {
                            state
                                .toolchain_error
                                .get_or_insert_with(|| format!("{id}: {}", error.message));
                        }
                    }
                }
            }
            Err(error) => state.toolchain_error = Some(error.message),
        }
        check_active()?;
        Ok((state, verified))
    }

    pub(super) fn verified_rustup(&self) -> Result<Program> {
        let guard = lock(&self.selection)?;
        let selected = guard
            .as_ref()
            .ok_or_else(|| Error::new("superseded", "Refresh the Rustup catalog"))?;
        selected.program.check()?;
        Ok(selected.program.clone())
    }

    pub(super) fn verified_toolchain(&self, id: &str) -> Result<PathBuf> {
        let guard = lock(&self.selection)?;
        let selected = guard
            .as_ref()
            .ok_or_else(|| Error::new("superseded", "Refresh the Rustup catalog"))?;
        selected.program.check()?;
        let current = ToolchainIdentity::read(&selected.program, id)?;
        if selected.toolchains.get(id) != Some(&current) {
            return Err(Error::new(
                "superseded",
                "Rustup toolchain changed. Refresh the list.",
            ));
        }
        Ok(current.path)
    }

    pub(super) fn reveal(&self, request: Reveal) -> Result<bool> {
        let path = self.verified_toolchain(&request.id)?;
        let result = flyenv_platform::command::command_output(
            Command::new("/usr/bin/open").arg("-R").arg(path),
            COMMAND_TIMEOUT,
        )?;
        if !result.status.success() {
            return Err(Error::new("open", "Finder could not reveal the toolchain"));
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_channel_identifiers_and_markers() {
        let rows = toolchain_list(
            "stable-aarch64-apple-darwin (active, default)\n1.84.0-aarch64-apple-darwin\nnightly-aarch64-apple-darwin",
        ).unwrap();
        assert_eq!(
            rows,
            vec![
                ("stable-aarch64-apple-darwin".into(), true),
                ("1.84.0-aarch64-apple-darwin".into(), false),
                ("nightly-aarch64-apple-darwin".into(), false),
            ]
        );
        assert!(
            toolchain_list("no installed toolchains")
                .unwrap()
                .is_empty()
        );
        assert!(toolchain_list("../outside").is_err());
        let targets =
            target_list("wasm32-unknown-unknown\naarch64-apple-darwin (installed)").unwrap();
        assert!(!targets[0].installed);
        assert!(targets[1].installed);
        assert_eq!(
            cargo_version("cargo 1.85.0 (123 2025-02-01)").unwrap(),
            "1.85.0"
        );
        assert_eq!(
            cargo_version("cargo 1.86.0-nightly (123)").unwrap(),
            "1.86.0-nightly"
        );
        assert!(cargo_version("rustc 1.85.0").is_err());
    }

    #[test]
    fn missing_cargo_does_not_erase_other_toolchains_or_targets() {
        fn script(path: &Path, body: &str) {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }

        let root = tempfile::tempdir().unwrap();
        let path = root.path().canonicalize().unwrap();
        let cargo_home = path.join("cargo");
        let rustup_home = path.join("rustup");
        assert!(
            Program::in_roots(cargo_home.clone(), rustup_home.clone())
                .unwrap()
                .is_none()
        );
        script(
            &cargo_home.join("bin/rustup"),
            r#"
case "$1 $2" in
  "toolchain list") printf 'broken-aarch64-apple-darwin\nstable-aarch64-apple-darwin (active, default)\n';;
  "show active-toolchain") echo 'stable-aarch64-apple-darwin (default)';;
  "target list")
    [ "$3 $4" = '--toolchain stable-aarch64-apple-darwin' ] || exit 98
    printf 'aarch64-apple-darwin (installed)\nwasm32-unknown-unknown\n';;
  *) exit 99;;
esac
"#,
        );
        let path_to_cargo = rustup_home.join("toolchains/stable-aarch64-apple-darwin/bin/cargo");
        script(
            &path_to_cargo,
            r#"
test "$1" = version || exit 99
printf 'cargo 1.85.0 (123)\n'
"#,
        );
        let program = Program::in_roots(cargo_home, rustup_home).unwrap().unwrap();
        let cache = VersionCache::new(path.join("cache"));
        let (snapshot, mut identities) = Catalog::collect(&program, &cache).unwrap();
        assert!(snapshot.installed);
        assert_eq!(snapshot.toolchains[0].version, "1.85.0");
        assert_eq!(snapshot.toolchains.len(), 1);
        assert!(snapshot.toolchain_error.unwrap().contains("broken-aarch64"));
        assert_eq!(snapshot.targets.len(), 2);
        assert!(snapshot.target_error.is_none());
        let before = identities.remove("stable-aarch64-apple-darwin").unwrap();
        script(&path_to_cargo, "echo 'cargo 1.86.0'");
        let after = ToolchainIdentity::read(&program, "stable-aarch64-apple-darwin").unwrap();
        assert!(before != after);
    }
}
