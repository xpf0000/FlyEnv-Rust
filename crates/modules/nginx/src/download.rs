use super::*;
use flyenv_core::download::{
    InstallContext, Progress, client, network, read_bounded, request_io, runtime, write_verified,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};
use flyenv_shared::archive::{Format, unpack};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::process::Command;

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const MAX_PACKAGE: u64 = 128 * 1024 * 1024;

#[derive(Deserialize)]
struct Catalog {
    code: u32,
    #[serde(default)]
    msg: Option<String>,
    data: Option<CatalogData>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum CatalogData {
    Releases(Vec<Release>),
    Other(serde::de::IgnoredAny),
}
#[derive(Serialize)]
struct CatalogRequest<'a> {
    app: &'a str,
    os: &'a str,
    arch: &'a str,
}
#[derive(Serialize)]
struct InstallReceipt<'a> {
    url: &'a str,
    version: &'a str,
    sha256: &'a str,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Release {
    version: String,
    url: String,
    #[serde(default)]
    sha256: Option<String>,
}
fn descriptor(release: &Release) -> Result<Url> {
    if !super::scan::valid_version(&release.version) {
        return Err(Error::new("version", &release.version));
    }
    let url = Url::parse(&release.url).map_err(|e| Error::new("url", e))?;
    let ok = match url.host_str() {
        Some("github.com") => {
            url.path()
                .starts_with("/jingjingxyk/build-static-nginx/releases/download/")
                && url.path().ends_with(".tar.xz")
        }
        Some("nginx.org") => url.path() == format!("/download/nginx-{}.zip", release.version),
        _ => false,
    };
    if !ok || url.scheme() != "https" {
        return Err(Error::new(
            "source",
            format!("Unrecognized Nginx release URL {url}"),
        ));
    }
    Ok(url)
}
fn owned_package(dir: &Path) -> bool {
    dir.symlink_metadata().is_ok_and(|m| m.is_dir())
        && dir
            .join(".flyenv-install.json")
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
}

fn package_executable(dir: &Path) -> bool {
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return false;
    }
    #[cfg(windows)]
    let bin = dir.join("nginx.exe");
    #[cfg(not(windows))]
    let bin = {
        let sbin = dir.join("sbin");
        if !sbin.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return false;
        }
        sbin.join("nginx")
    };
    let Ok(metadata) = bin.symlink_metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

fn catalog_rows(packages: &Path, releases: &[Release]) -> Result<Vec<ReleaseInfo>> {
    let mut result = vec![];
    let mut versions = std::collections::HashSet::new();
    for r in releases {
        descriptor(r)?;
        if !versions.insert(&r.version) {
            return Err(Error::new(
                "catalog",
                format!("Ambiguous Nginx release {}", r.version),
            ));
        }
        let dir = packages.join(format!("nginx-{}", r.version));
        let managed = owned_package(&dir);
        result.push(ReleaseInfo {
            version: r.version.clone(),
            url: r.url.clone(),
            installed: package_executable(&dir),
            managed,
            removal_identity: None,
        });
    }
    result.sort_by_cached_key(|r| {
        std::cmp::Reverse(flyenv_platform::discovery::version_components(&r.version))
    });
    Ok(result)
}

impl VersionProvider for NginxModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        let os = match std::env::consts::OS {
            "macos" => "mac",
            "windows" => "win",
            "linux" => "linux",
            p => return Err(Error::new("platform", p)),
        };
        let arch = if os == "win" {
            "x86"
        } else {
            match std::env::consts::ARCH {
                "aarch64" | "arm" => "arm",
                "x86_64" | "x86" => "x86",
                p => return Err(Error::new("platform", p)),
            }
        };
        let raw: Catalog = request_io(async {
            client()?
                .post(CATALOG)
                .timeout(std::time::Duration::from_secs(120))
                .json(&CatalogRequest {
                    app: "nginx",
                    os,
                    arch,
                })
                .send()
                .await
                .map_err(network)?
                .error_for_status()
                .map_err(network)?
                .json()
                .await
                .map_err(network)
        })?;
        if raw.code != 200 {
            return Err(Error::new(
                "catalog",
                raw.msg.as_deref().unwrap_or("Catalog request failed"),
            ));
        }
        let Some(CatalogData::Releases(releases)) = raw.data else {
            return Err(Error::new(
                "catalog",
                "Catalog response has no release list",
            ));
        };
        let result = catalog_rows(&self.packages(), &releases)?;
        *lock(&self.catalog)? = releases;
        Ok(result)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        let release = lock(&self.catalog)?
            .iter()
            .find(|r| r.version == version)
            .cloned()
            .ok_or_else(|| Error::new("catalog", "Refresh versions before installing"))?;
        let folder = self.packages();
        let install = folder.join(format!("nginx-{version}"));
        let instance = Arc::clone(&self.instance);
        let revision = self.installed_revision.clone();
        self.transfer.start(version, &install, move |context| {
            let _instance = instance;
            install_release(&release, context)?;
            revision.fetch_add(1, std::sync::atomic::Ordering::Release);
            Ok(())
        })
    }
    fn uninstall(&self, version: &str) -> Result<()> {
        let _operation = lock(&self.operations)?;
        if !super::scan::valid_version(version) {
            return Err(Error::new("version", version));
        }
        self.transfer
            .while_idle(|| self.remove_installation(version))
    }
    fn progress(&self) -> Result<Progress> {
        self.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.transfer.cancel()
    }
}
impl NginxModule {
    fn remove_installation(&self, version: &str) -> Result<()> {
        let dir = self.packages().join(format!("nginx-{version}"));
        if !owned_package(&dir) {
            return Err(Error::new(
                "ownership",
                "Only PoC installations can be removed",
            ));
        }
        let state = self.status()?;
        if matches!(
            state.state,
            Phase::Starting | Phase::Running | Phase::Stopping
        ) && state.bin.as_ref().is_some_and(|bin| bin.starts_with(&dir))
        {
            return Err(Error::new("running", "Stop this Nginx version first"));
        }
        // Renaming first removes the entire version from the scanner atomically.
        let trash = tempfile::Builder::new()
            .prefix(".uninstall-")
            .tempdir_in(self.packages())?;
        fs::rename(&dir, trash.path().join("package"))?;
        self.installed_revision
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        trash.close()?;
        Ok(())
    }
}

fn install_release(release: &Release, context: &InstallContext) -> Result<()> {
    let url = descriptor(release)?;
    let staging = context.staging()?;
    let archive = staging.path().join("download");
    let format = if url.path().ends_with(".zip") {
        Format::Zip
    } else {
        Format::TarXz
    };
    let runtime = runtime()?;
    let hash = runtime.block_on(context.cancellable(async {
        let client = client()?;
        let publisher = if url.host_str() == Some("github.com") {
            let metadata = super::github::metadata(&client, &url).await?;
            context.metadata_source(metadata.source)?;
            metadata.digest
        } else {
            None
        };
        let expected: Vec<_> = [publisher.as_deref(), release.sha256.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        let response = client.get(url.clone()).send().await.map_err(network)?;
        write_verified(response, &archive, MAX_PACKAGE, &expected, context).await
    }))?;
    context.ensure_active()?;
    if format == Format::Zip {
        // Windows nginx.org ZIP files are distributed with a detached PGP signature.
        let ring = std::env::var_os("FLYENV_NGINX_KEYRING").ok_or_else(|| {
            Error::new(
                "signature",
                "Set FLYENV_NGINX_KEYRING to a trusted nginx.org signing keyring",
            )
        })?;
        let signature = staging.path().join("nginx.asc");
        runtime.block_on(context.cancellable(async {
            let response = client()?
                .get(format!("{url}.asc"))
                .send()
                .await
                .map_err(network)?
                .error_for_status()
                .map_err(network)?;
            let bytes = read_bounded(
                response,
                64 * 1024,
                Error::new("signature", "Oversized signature"),
            )
            .await?;
            tokio::fs::write(&signature, bytes)
                .await
                .map_err(Error::from)
        }))?;
        let out = flyenv_platform::command::command_output(
            Command::new("gpgv")
                .arg("--keyring")
                .arg(ring)
                .arg(signature)
                .arg(&archive),
            std::time::Duration::from_secs(8),
        )?;
        if !out.status.success() {
            return Err(Error::new(
                "signature",
                String::from_utf8_lossy(&out.stderr),
            ));
        }
    }
    context.installing()?;
    let tree = unpack(&archive, &staging, format)?;
    context.ensure_active()?;
    let root = if format == Format::Zip {
        tree.path().join(format!("nginx-{}", release.version))
    } else {
        tree.path().join("nginx")
    };
    let bin = root.join(if format == Format::Zip {
        "nginx.exe"
    } else {
        "sbin/nginx"
    });
    #[cfg(unix)]
    if format == Format::TarXz {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    }
    if super::scan::version(&bin)? != release.version {
        return Err(Error::new(
            "version",
            "Installed binary reports a different version",
        ));
    }
    fs::write(
        root.join(".flyenv-install.json"),
        serde_json::to_vec(&InstallReceipt {
            url: &release.url,
            version: &release.version,
            sha256: &hash,
        })
        .map_err(|e| Error::new("receipt", e))?,
    )?;
    context.publish(staging, &root)
}

#[cfg(test)]
mod static_catalog_tests {
    use super::*;
    #[test]
    fn receipt_without_the_platform_executable_is_only_removable() {
        let temp = tempfile::tempdir().unwrap();
        let release = |v: &str| Release {
            version: v.to_owned(),
            url: format!("https://nginx.org/download/nginx-{v}.zip"),
            sha256: None,
        };
        let releases = [release("1.2"), release("1.11.3.0")];
        let rows = || catalog_rows(temp.path(), &releases).unwrap();
        assert_eq!(rows()[0].version, "1.11.3.0");
        assert!(!rows()[0].managed);
        assert!(catalog_rows(temp.path(), &[release("1.2"), release("1.2")]).is_err());
        let root = temp.path().join("nginx-1.11.3.0");
        fs::create_dir(&root).unwrap();
        let root = root.as_path();
        fs::write(root.join(".flyenv-install.json"), "{}").unwrap();
        assert!(rows()[0].managed);
        assert!(!rows()[0].installed);
        assert!(!package_executable(root));
        let bin = if cfg!(windows) {
            root.join("nginx.exe")
        } else {
            fs::create_dir(root.join("sbin")).unwrap();
            root.join("sbin/nginx")
        };
        fs::write(&bin, "").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o644)).unwrap();
            assert!(!package_executable(root));
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert!(rows()[0].installed);
        fs::remove_file(root.join(".flyenv-install.json")).unwrap();
        assert!(!rows()[0].managed);
        assert!(rows()[0].installed);
    }
}
