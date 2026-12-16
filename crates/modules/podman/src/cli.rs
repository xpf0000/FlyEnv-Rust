use super::*;
use flyenv_platform::{
    command::{catalog_output, isolated_output},
    macos_login,
};
use std::{
    collections::BTreeMap, env, ffi::OsStr, os::unix::fs::PermissionsExt, process::Command,
    time::Duration,
};

#[derive(Clone)]
pub(super) struct Profile {
    pub home: PathBuf,
    pub fixture: bool,
    pub env: BTreeMap<String, String>,
    paths: Vec<PathBuf>,
}
fn denied() -> Error {
    Error::new("permission", "Podman profile unavailable")
}
impl Profile {
    pub fn resolve(root: &Path) -> Result<Self> {
        let base = flyenv_platform::paths::data_dir().map_err(|e| Error::new("permission", e))?;
        if base.canonicalize()? != root.canonicalize()? {
            return Err(denied());
        }
        if env::var_os("FLYENV_POC_HOME").is_some() {
            #[cfg(debug_assertions)]
            if let Some(path) = env::var_os("FLYENV_PODMAN_FIXTURE") {
                let home = PathBuf::from(path).canonicalize()?;
                if home.parent() != Some(root.canonicalize()?.as_path()) || !home.is_dir() {
                    return Err(denied());
                }
                return Self::fixture(home);
            }
            return Err(denied());
        }
        let home = PathBuf::from(env::var_os("HOME").ok_or_else(denied)?);
        if !home.is_absolute() || home.parent().is_none() {
            return Err(denied());
        }
        let (login, paths) = macos_login::read(env::vars_os().collect())?;
        let mut vars = BTreeMap::new();
        for name in [
            "XDG_CONFIG_HOME",
            "CONTAINERS_CONF",
            "CONTAINERS_CONF_OVERRIDE",
            "CONTAINERS_MACHINE_PROVIDER",
            "XDG_RUNTIME_DIR",
        ] {
            if let Some(v) = login
                .get(OsStr::new(name))
                .and_then(|v| v.to_str())
                .filter(|v| !v.is_empty())
            {
                vars.insert(name.into(), v.into());
            }
        }
        vars.insert(
            "PATH".into(),
            env::join_paths(&paths)
                .map_err(|_| denied())?
                .into_string()
                .map_err(|_| denied())?,
        );
        vars.insert("HOME".into(), home.to_str().ok_or_else(denied)?.into());
        Ok(Self {
            home,
            env: vars,
            paths,
            fixture: false,
        })
    }
    #[cfg(any(debug_assertions, test))]
    pub fn fixture(home: PathBuf) -> Result<Self> {
        let paths = vec![home.join("bin")];
        let env = BTreeMap::from([
            ("PATH".into(), "/usr/bin:/bin".into()),
            ("HOME".into(), home.to_str().ok_or_else(denied)?.into()),
        ]);
        Ok(Self {
            home,
            env,
            paths,
            fixture: true,
        })
    }
    pub fn find(&self, name: &str) -> Result<Option<PathBuf>> {
        for dir in &self.paths {
            let bin = dir.join(name);
            if !dir.is_absolute() {
                continue;
            }
            if self.fixture && (dir.is_symlink() || bin.is_symlink()) {
                return Err(denied());
            }
            if bin
                .metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            {
                return Ok(Some(bin));
            }
        }
        Ok(None)
    }
    pub fn tool(&self, name: &str) -> Result<PathBuf> {
        self.find(name)?.ok_or_else(|| Error::new("missing", name))
    }
    pub fn run(&self, bin: &Path, args: &[&str], limit: u64) -> Result<String> {
        let mut cmd = Command::new(bin);
        if self.fixture {
            if bin.parent() != Some(self.home.join("bin").as_path()) || bin.canonicalize()? != bin {
                return Err(denied());
            }
            cmd.env_clear();
        }
        cmd.current_dir(&self.home).envs(&self.env).args(args);
        let timeout = Duration::from_secs(limit);
        let out = if self.fixture {
            isolated_output(&mut cmd, timeout, check_active)
        } else {
            catalog_output(&mut cmd, timeout)
        }?;
        if !out.status.success() {
            let detail = String::from_utf8_lossy(&out.stderr);
            return Err(Error::new(
                "cli",
                if detail.trim().is_empty() {
                    format!("Podman command failed ({})", out.status)
                } else {
                    detail.trim().chars().take(2048).collect()
                },
            ));
        }
        String::from_utf8(out.stdout).map_err(|_| Error::new("cli", "Unexpected Podman output"))
    }
    pub fn pod(&self, args: &[&str]) -> Result<String> {
        self.run(&self.tool("podman")?, args, 180)
    }
    pub fn json(&self, args: &[&str]) -> Result<Vec<serde_json::Value>> {
        serde_json::from_str(&self.pod(args)?).map_err(|e| Error::new("cli", e))
    }
}
