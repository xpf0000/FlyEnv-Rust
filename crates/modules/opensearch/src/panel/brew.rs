use super::*;
use flyenv_core::package_manager::catalog;
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_platform::{command::isolated_output, version_cache::Fingerprint};
use serde_json::Value;
use std::{os::unix::fs::PermissionsExt, process::Command};

const FORMULA: &str = "opensearch-dashboards";
pub(super) struct Package {
    pub root: PathBuf,
    pub node: PathBuf,
    pub cli: PathBuf,
    fingerprints: [Fingerprint; 3],
}
impl Package {
    pub fn verify(&self) -> Result<()> {
        if self.root.canonicalize()? != self.root
            || self.root.join("plugins/securityDashboards").try_exists()?
        {
            return Err(invalid());
        }
        for (file, fp) in [&self.node, &self.cli, &self.root.join("package.json")]
            .iter()
            .zip(&self.fingerprints)
        {
            if file.canonicalize()? != **file || Fingerprint::read(file)? != *fp {
                return Err(invalid());
            }
        }
        Ok(())
    }
}
fn unavailable() -> Error {
    Error::new(
        "dashboardsHomebrewVersionUnavailable",
        "The exact OpenSearch Dashboards version is unavailable through Homebrew",
    )
}

fn command(task: &Task<'_>, executable: &Path, args: &[&str], timeout: u64) -> Result<Vec<u8>> {
    let mut cmd = Command::new(executable);
    cmd.env_clear()
        .args(args)
        .env(
            "PATH",
            "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin",
        )
        .env("HOMEBREW_NO_AUTO_UPDATE", "1")
        .env("LANG", "en_US.UTF-8");
    for key in [
        "HOME",
        "TMPDIR",
        "HOMEBREW_PREFIX",
        "HOMEBREW_CELLAR",
        "HOMEBREW_REPOSITORY",
        "HOMEBREW_API_DOMAIN",
        "HOMEBREW_BOTTLE_DOMAIN",
        "HTTPS_PROXY",
        "HTTP_PROXY",
        "NO_PROXY",
        "https_proxy",
        "http_proxy",
        "no_proxy",
    ] {
        if let Some(v) = std::env::var_os(key) {
            cmd.env(key, v);
        }
    }
    let output = isolated_output(&mut cmd, Duration::from_secs(timeout), || {
        task.active().map_err(io::Error::other)
    });
    task.active()?;
    let output = output?;
    if !output.status.success() {
        if args == ["--version"] {
            return Err(Error::new(
                "dashboardsNodeVersionFailed",
                "Node.js version check failed",
            ));
        }
        return Err(unavailable());
    }
    Ok(output.stdout)
}

fn installed(root: &Path, version: &str) -> Result<bool> {
    if !root.try_exists()? {
        return Ok(false);
    }
    if root.canonicalize()? != root {
        return Err(invalid());
    }
    let package = root.join("package.json");
    if !package.is_file() || !root.join("src/cli/dist.js").is_file() {
        return Ok(false);
    }
    let text = flyenv_core::files::import_config(&package)?;
    let info: Value = serde_json::from_str(&text).map_err(|_| unavailable())?;
    Ok(info["version"].as_str() == Some(version))
}

pub(super) fn locate(task: &Task<'_>, version: &str) -> Result<Package> {
    let brew = catalog::locate(PackageSource::Brew, false)?.ok_or_else(unavailable)?;
    let manager = brew.canonicalize()?;
    let fp = Fingerprint::read(&manager)?;
    let raw = command(task, &brew, &["--cellar"], 30)?;
    let cellar = Path::new(std::str::from_utf8(&raw).map_err(|_| invalid())?.trim());
    if !cellar.is_absolute() || !cellar.is_dir() {
        return Err(invalid());
    }
    let cellar = cellar.canonicalize()?;
    let root = cellar.join(FORMULA).join(version);
    if !installed(&root, version)? {
        let info = command(task, &brew, &["info", "--json", "--formula", FORMULA], 30)?;
        let info: Value = serde_json::from_slice(&info).map_err(|_| unavailable())?;
        if info[0]["versions"]["stable"].as_str() != Some(version) {
            return Err(unavailable());
        }
        task.stage("installing")?;
        if brew.canonicalize()? != manager
            || Fingerprint::read(&manager)? != fp
            || catalog::locate(PackageSource::Brew, false)?.as_ref() != Some(&brew)
        {
            return Err(invalid());
        }
        command(task, &brew, &["install", "--force-bottle", FORMULA], 240)?;
        if !installed(&root, version)? {
            return Err(unavailable());
        }
    }
    if root.join("plugins/securityDashboards").try_exists()? {
        return Err(Error::new(
            "dashboardsDevModeOnly",
            "Only a development-mode Dashboards instance is supported",
        ));
    }
    let cli = root.join("src/cli/dist.js");
    let node = find_node(task, &root)?;
    let fingerprints = [
        Fingerprint::read(&node)?,
        Fingerprint::read(&cli)?,
        Fingerprint::read(&root.join("package.json"))?,
    ];
    let result = Package {
        root,
        node,
        cli,
        fingerprints,
    };
    result.verify()?;
    Ok(result)
}

fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
fn bundled(dir: &Path, depth: usize) -> Result<Option<PathBuf>> {
    if depth > 4 || !dir.is_dir() || dir.is_symlink() {
        return Ok(None);
    }
    for item in fs::read_dir(dir)? {
        let entry = item?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            if let Some(found) = bundled(&path, depth + 1)? {
                return Ok(Some(found));
            }
        } else if entry.file_type()?.is_file() && entry.file_name() == "node" && executable(&path) {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

fn find_node(task: &Task<'_>, root: &Path) -> Result<PathBuf> {
    let bundled_node = root.join("node/bin/node");
    if executable(&bundled_node) && bundled_node.canonicalize()? == bundled_node {
        return Ok(bundled_node);
    }
    if let Some(path) = bundled(&root.join("node"), 1)? {
        return Ok(path);
    }
    let missing = || {
        Error::new(
            "dashboardsNodeMissing",
            "OpenSearch Dashboards needs its bundled Node.js or Homebrew's Node.js 22",
        )
    };
    let script =
        flyenv_core::files::import_config(&root.join("bin/use_node")).map_err(|_| missing())?;
    let re =
        regex::Regex::new(r#"(?m)^\s*NODE\s*=\s*["']?(/[^\s"']+)["']?"#).map_err(|_| missing())?;
    let path = PathBuf::from(&re.captures(&script).ok_or_else(missing)?[1]);
    if !executable(&path) || !path.ends_with("node") {
        return Err(missing());
    }
    let node = path.canonicalize()?;
    if !command(task, &node, &["--version"], 10)?.starts_with(b"v22.") {
        return Err(missing());
    }
    Ok(node)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failing_node_check_does_not_report_a_missing_dashboards_formula() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let panel = Panel::default();
        let task = Task {
            owner: &panel,
            check: &|| Ok(()),
            epoch: 0,
            until: Instant::now() + Duration::from_secs(10),
            dir: root.clone(),
            generation: coordination::generation(&root)?,
        };
        let bin = root.join("bin");
        fs::create_dir(&bin)?;
        let node = bin.join("node");
        fs::write(&node, "#!/bin/sh\nexit 1\n")?;
        fs::set_permissions(&node, fs::Permissions::from_mode(0o700))?;
        fs::write(bin.join("use_node"), format!("NODE={}", node.display()))?;
        assert_eq!(
            find_node(&task, &root).unwrap_err().code,
            "dashboardsNodeVersionFailed"
        );
        assert_eq!(
            command(&task, &node, &["--cellar"], 2).unwrap_err().code,
            "dashboardsHomebrewVersionUnavailable"
        );
        Ok(())
    }

    #[test]
    fn exact_version_and_cli_are_required_and_bundled_node_search_is_bounded() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        fs::write(root.join("package.json"), br#"{"version":"3.9.0"}"#)?;
        assert!(!installed(&root, "3.9.0")?);
        fs::create_dir_all(root.join("src/cli"))?;
        fs::write(root.join("src/cli/dist.js"), "")?;
        assert!(installed(&root, "3.9.0")?);
        assert!(!installed(&root, "3.9.1")?);
        let nested = root.join("node/a/b/c/d");
        fs::create_dir_all(&nested)?;
        let node = nested.join("node");
        fs::write(&node, b"")?;
        fs::set_permissions(&node, fs::Permissions::from_mode(0o700))?;
        assert!(bundled(&root.join("node"), 1)?.is_none());
        let inside = root.join("node/a/b/c/node");
        fs::rename(node, &inside)?;
        assert_eq!(bundled(&root.join("node"), 1)?, Some(inside));
        Ok(())
    }
}
