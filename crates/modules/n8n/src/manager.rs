//! N8N/version.ts + setup.ts. The only global package accepted here is n8n.
use super::{Empty, N8n, Profile};
use flyenv_core::download;
use flyenv_module_api::module::ModuleOperation;
use flyenv_platform::command::{check_active, command_output, isolated_output};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Read,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::Duration,
};

const LIMIT: usize = 64 * 1024 * 1024;
const REGISTRY: &str = "https://registry.npmjs.org/n8n";

pub(super) struct Manager {
    versions: Mutex<Option<Vec<Version>>>,
    session: Mutex<Option<u64>>,
}

impl Default for Manager {
    fn default() -> Self {
        Self {
            versions: Mutex::new(Some(vec![])),
            session: Mutex::default(),
        }
    }
}

#[derive(Deserialize)]
struct Package {
    versions: BTreeMap<String, IgnoredAny>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    version: String,
    m_version: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Action {
    version: String,
    installed: bool,
    confirmed: bool,
    resume_only: bool,
    cols: u16,
    rows: u16,
}

fn invalid() -> Error {
    Error::new(
        "npm",
        "Cannot verify the global n8n package. Refresh installed versions and try again.",
    )
}

fn stable(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.');
    let mut values = [0; 3];
    for value in &mut values {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *value = part.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}

fn versions(bytes: &[u8]) -> Result<Vec<Version>> {
    let package: Package = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let mut entries: Vec<_> = package
        .versions
        .into_keys()
        .filter_map(|version| Some((stable(&version)?, version)))
        .collect();
    entries.sort_by_key(|v| std::cmp::Reverse(v.0));
    Ok(entries
        .into_iter()
        .take(20)
        .map(|(_, version)| Version {
            url: format!("https://www.npmjs.com/package/n8n/v/{version}"),
            m_version: version.rsplit_once('.').map_or("", |v| v.0).into(),
            version,
        })
        .collect())
}

fn read_regular(file: &Path, limit: usize) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(file)?;
    if !meta.is_file() || meta.len() > limit as u64 || meta.nlink() != 1 {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    fs::File::open(file)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid());
    }
    Ok(bytes)
}

fn catalog(profile: &Profile) -> Result<Vec<Version>> {
    let data = if profile.fixture {
        read_regular(&profile.home.join("catalog.json"), LIMIT)?
    } else {
        download::request_io(async {
            let response = download::client()?
                .get(REGISTRY)
                .timeout(Duration::from_secs(30))
                .send()
                .await
                .map_err(download::network)?
                .error_for_status()
                .map_err(download::network)?;
            if response.url().as_str() != REGISTRY {
                return Err(invalid());
            }
            download::read_bounded(response, LIMIT, invalid()).await
        })?
    };
    versions(&data)
}

fn executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn npm(profile: &Profile) -> Result<PathBuf> {
    if profile.fixture {
        let path = profile.home.join("bin/npm");
        if !executable(&path) || path.canonicalize()? != path || path.metadata()?.nlink() != 1 {
            return Err(invalid());
        }
        return Ok(path);
    }
    env::split_paths(&profile.search)
        .filter(|path| path.is_absolute())
        .map(|dir| dir.join("npm"))
        .find(|file| executable(file))
        .ok_or_else(|| Error::new("npm", "npm was not found"))
}

// A global npm uninstall may disregard the requested version. Never remove a
// different package just because another prefix reported this version.
fn verify_installed(profile: &Profile, program: &Path, version: &str) -> Result<()> {
    let mut command = Command::new(program);
    command.args(["root", "-g"]).current_dir(&profile.home);
    let timeout = Duration::from_secs(10);
    let output = if profile.fixture {
        command
            .env_clear()
            .env("HOME", &profile.home)
            .env("PATH", "/usr/bin:/bin");
        isolated_output(&mut command, timeout, || Ok(()))?
    } else {
        command
            .env("HOME", &profile.home)
            .env("PATH", &profile.search);
        command_output(&mut command, timeout)?
    };
    if !output.status.success() {
        return Err(invalid());
    }
    let root = std::str::from_utf8(&output.stdout)
        .map_err(|_| invalid())?
        .trim();
    if !Path::new(root).is_absolute() || root.chars().any(char::is_control) {
        return Err(invalid());
    }
    let root = Path::new(root).canonicalize()?;
    if profile.fixture && !root.starts_with(&profile.home) {
        return Err(invalid());
    }
    let package = root.join("n8n");
    if package.canonicalize()? != package {
        return Err(invalid());
    }
    let manifest = read_regular(&package.join("package.json"), 1024 * 1024)?;
    let package: serde_json::Value = serde_json::from_slice(&manifest).map_err(|_| invalid())?;
    if package["name"] != "n8n" || package["version"] != version {
        return Err(invalid());
    }
    Ok(())
}

fn command(profile: &Profile, action: &Action) -> Result<CommandSpec> {
    let version = &action.version;
    if stable(version).is_none() {
        return Err(invalid());
    }
    let path = npm(profile)?;
    if action.installed {
        verify_installed(profile, &path, version)?;
    }
    let verb = if action.installed {
        "uninstall"
    } else {
        "install"
    };
    let args = vec![verb.into(), "-g".into(), format!("n8n@{version}")];
    let home = profile.home.to_str().ok_or_else(invalid)?;
    let mut env = BTreeMap::new();
    let program = if profile.fixture {
        let mut isolated = vec![
            "-i".into(),
            format!("HOME={home}"),
            "PATH=/usr/bin:/bin".into(),
            "TERM=xterm-256color".into(),
            path.to_str().ok_or_else(invalid)?.into(),
        ];
        isolated.extend(args);
        Program::Executable {
            path: "/usr/bin/env".into(),
            args: isolated,
        }
    } else {
        env.insert(
            "PATH".into(),
            profile.search.to_str().ok_or_else(invalid)?.into(),
        );
        env.insert("HOME".into(), home.into());
        Program::Executable { path, args }
    };
    Ok(CommandSpec {
        program,
        cwd: Some(profile.home.clone()),
        env,
    })
}

fn terminal(message: String) -> Error {
    Error::new("terminal", message)
}

impl N8n {
    pub(super) fn manager_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("fetchAllOnlineVersion", |_: Empty| {
                check_active()?;
                let profile = self.profile(false)?;
                // None means the previous catalog is invalid while acquiring its replacement.
                if lock(&self.manager.versions)?.take().is_none() {
                    return Err(Error::new("busy", "The n8n catalog is being fetched"));
                }
                let result = catalog(&profile).unwrap_or_default();
                *lock(&self.manager.versions)? = Some(result.clone());
                check_active()?;
                Ok(result)
            }),
            ModuleOperation::new("openTerminal", |req: Action| self.npm_terminal(req)),
        ]
    }

    // Called while the service operation lock is held.
    pub(super) fn ensure_npm_idle(&self) -> Result<()> {
        if let Some(id) = *lock(&self.manager.session)?
            && self.terminals.running(id).map_err(terminal)? == Some(true)
        {
            return Err(Error::new("busy", "n8n installation is in progress"));
        }
        Ok(())
    }

    fn npm_terminal(&self, action: Action) -> Result<Opened> {
        if !action.confirmed && !action.resume_only {
            return Err(invalid());
        }
        let _operation = lock(&self.operation)?;
        let options = SessionOptions {
            namespace: Some("n8n".into()),
            key: "npm".into(),
            mode: if action.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
            cols: action.cols,
            rows: action.rows,
        };
        let owner = format!("npm:{}:{}", action.installed, action.version);
        if let Some(opened) = self
            .terminals
            .existing(&options, &owner)
            .map_err(terminal)?
        {
            return Ok(opened);
        }
        if action.resume_only {
            return Err(terminal("terminal.session_missing".into()));
        }
        if !lock(&self.manager.versions)?
            .as_ref()
            .is_some_and(|versions| versions.iter().any(|v| v.version == action.version))
        {
            return Err(invalid());
        }
        {
            let mut service = lock(&self.service)?;
            service.observe("n8n")?;
            if service.has_child() {
                return Err(Error::new(
                    "busy",
                    "Stop n8n before changing its installation",
                ));
            }
        }
        let spec = command(&self.profile(false)?, &action)?;
        let mut session = lock(&self.manager.session)?;
        check_active()?;
        let opened = self
            .terminals
            .open_managed(options, &owner, spec, || Ok(()))
            .map_err(terminal)?;
        *session = Some(opened.id);
        Ok(opened)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn registry_numeric_order_stable_only_and_bounded() {
        let mut map = serde_json::Map::new();
        for bad in [
            "1.2.3-beta.1",
            "99.88.7\n",
            "1..3",
            "2.0",
            "+1.0.0",
            "3.4.5.6",
            "0.0.1;echo",
            "latest",
        ] {
            map.insert(bad.into(), serde_json::Value::Null);
        }
        for n in 1..=30 {
            map.insert(format!("2.{n}.1"), serde_json::Value::Null);
        }
        map.insert("12.0.2".into(), serde_json::Value::Null);
        let rows = versions(
            serde_json::json!({"versions":map,"dist-tags":{"latest":"99.0.0"}})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(rows.len(), 20);
        assert_eq!(rows[0].version, "12.0.2");
        assert_eq!(rows[0].url, "https://www.npmjs.com/package/n8n/v/12.0.2");
        assert_eq!(rows[1].m_version, "2.30");
        assert_eq!(rows[19].version, "2.12.1");
        assert!(versions(b"{}").is_err());
        assert!(versions(br#"{"versions":{}}"#).unwrap().is_empty());
    }

    fn fixture() -> (tempfile::TempDir, Profile) {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().canonicalize().unwrap().join("n8n user");
        fs::create_dir_all(home.join("bin")).unwrap();
        let profile = Profile {
            home,
            fixture: true,
            search: "/usr/bin:/bin".into(),
        };
        (tmp, profile)
    }

    #[test]
    fn fixture_has_no_registry_or_command_fallback() {
        let (_tmp, profile) = fixture();
        assert!(npm(&profile).is_err());
        assert!(catalog(&profile).is_err());
        let json = profile.home.join("catalog.json");
        fs::write(&json, br#"{"versions":{"2.0.0":{},"2.1.0-alpha":{}}}"#).unwrap();
        assert_eq!(catalog(&profile).unwrap().len(), 1);
        let other = profile.home.join("other");
        fs::rename(&json, &other).unwrap();
        symlink(other, json).unwrap();
        symlink("/bin/sh", profile.home.join("bin/npm")).unwrap();
        assert!(npm(&profile).is_err());
        assert!(catalog(&profile).is_err());
    }

    #[test]
    fn npm_global_prefix_and_package_must_match_before_removal() -> Result<()> {
        let (_tmp, profile) = fixture();
        let tool = profile.home.join("bin/npm");
        fs::write(
            &tool,
            r#"#!/bin/sh
test "$*" = 'root -g' || exit 9
test -z "$HTTPS_PROXY" || exit 8
printf '%s\n' "$HOME/lib/node_modules"
"#,
        )?;
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o700))?;
        let mut action = Action {
            version: "2.2.1".into(),
            installed: false,
            confirmed: true,
            resume_only: false,
            cols: 80,
            rows: 24,
        };
        let spec = command(&profile, &action)?;
        let Program::Executable { path, args } = spec.program else {
            panic!("expected direct argv")
        };
        assert_eq!(path, Path::new("/usr/bin/env"));
        assert_eq!(args[0], "-i");
        assert_eq!(args[args.len() - 3..], ["install", "-g", "n8n@2.2.1"]);
        action.installed = true;
        let package = profile.home.join("lib/node_modules/n8n");
        fs::create_dir_all(&package)?;
        let json = package.join("package.json");
        for invalid in [
            r#"{"name":"other","version":"2.2.1"}"#,
            r#"{"name":"n8n","version":"2.2.0"}"#,
        ] {
            fs::write(&json, invalid)?;
            assert!(command(&profile, &action).is_err());
        }
        fs::write(&json, br#"{"name":"n8n","version":"2.2.1"}"#)?;
        let Program::Executable { args, .. } = command(&profile, &action)?.program else {
            panic!("expected direct argv")
        };
        assert_eq!(args[args.len() - 3..], ["uninstall", "-g", "n8n@2.2.1"]);
        let moved = package.with_file_name("redirected");
        fs::rename(&package, &moved)?;
        symlink(&moved, &package)?;
        assert!(command(&profile, &action).is_err());
        Ok(())
    }
}
