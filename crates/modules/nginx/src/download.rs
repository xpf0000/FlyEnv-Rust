use super::*;
use flyenv_core::download::{
    InstallContext, Progress, client, network, request_io, runtime, write_download,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};
use flyenv_shared::archive::{Format, unpack};
use reqwest::Url;
use serde::{Deserialize, Serialize};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";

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
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Release {
    version: String,
    url: String,
}
fn descriptor(release: &Release) -> Result<Url> {
    if !super::scan::valid_version(&release.version) {
        return Err(Error::new("version", &release.version));
    }
    Url::parse(&release.url).map_err(|e| Error::new("url", e))
}
#[cfg(not(target_os = "macos"))]
fn owned_package(dir: &Path) -> bool {
    dir.symlink_metadata().is_ok_and(|m| m.is_dir())
        && dir
            .join(".flyenv-install.json")
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
}

fn package_present(dir: &Path) -> bool {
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
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::PermissionsExt;
        return metadata.is_file() && metadata.permissions().mode() & 0o111 != 0;
    }
    #[cfg(any(not(unix), target_os = "macos"))]
    {
        metadata.is_file()
    }
}

#[cfg(target_os = "macos")]
pub(super) fn removal_identity(packages: &Path, dir: &Path, version: &str) -> Result<String> {
    use flyenv_platform::version_cache::Fingerprint;
    use std::os::unix::fs::MetadataExt;
    let changed = || Error::new("ownership", "Nginx installation changed");
    let identity = |path: &Path| -> Result<_> {
        let meta = path.symlink_metadata()?;
        if !meta.is_dir() || path.canonicalize()? != path {
            return Err(changed());
        }
        Ok((meta.dev(), meta.ino()))
    };
    let entry = identity(dir)?;
    let receipt = dir.join(".flyenv-install.json");
    // Only the original AppDir layout predates receipts. A broken or invalid
    // receipt must never fall back to the receiptless installation path.
    let stamp = match receipt.symlink_metadata() {
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && packages.file_name().is_some_and(|name| name == "app") =>
        {
            None
        }
        Err(error) => return Err(error.into()),
        Ok(_) => {
            let receipt = flyenv_core::files::checked_private_file(&receipt, dir)?;
            let stamp = Fingerprint::read(&receipt)?;
            let release: Release =
                serde_json::from_str(&flyenv_core::files::import_config(&receipt)?)
                    .map_err(|_| changed())?;
            if release.version != version || Fingerprint::read(&receipt)? != stamp {
                return Err(changed());
            }
            Some(stamp)
        }
    };
    let executable = dir.join("sbin/nginx");
    let bin = if executable.try_exists()? || executable.is_symlink() {
        identity(&dir.join("sbin"))?;
        Some(Fingerprint::read(
            &flyenv_core::files::checked_private_file(&executable, dir)?,
        )?)
    } else {
        None
    };
    if stamp.is_none() && bin.is_none() {
        return Err(changed());
    }
    serde_json::to_string(&(identity(packages)?, entry, stamp, bin)).map_err(|_| changed())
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
        #[cfg(target_os = "macos")]
        let removal_identity = removal_identity(packages, &dir, &r.version).ok();
        #[cfg(target_os = "macos")]
        let managed = removal_identity.is_some();
        #[cfg(not(target_os = "macos"))]
        let managed = owned_package(&dir);
        result.push(ReleaseInfo {
            version: r.version.clone(),
            url: r.url.clone(),
            installed: package_present(&dir),
            managed,
            #[cfg(target_os = "macos")]
            removal_identity,
            #[cfg(not(target_os = "macos"))]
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
        #[cfg(target_os = "macos")]
        let directory = self.package_dir.clone();
        let install = folder.join(format!("nginx-{version}"));
        let instance = Arc::clone(&self.instance);
        let revision = self.installed_revision.clone();
        self.transfer.start(version, &install, move |context| {
            let _instance = instance;
            install_release(
                &release,
                context,
                #[cfg(target_os = "macos")]
                &directory,
            )?;
            revision.fetch_add(1, std::sync::atomic::Ordering::Release);
            Ok(())
        })
    }
    #[cfg(target_os = "macos")]
    fn requires_delete_phrase(&self) -> bool {
        true
    }

    #[cfg(target_os = "macos")]
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "confirmation",
            "Confirm the selected Nginx installation",
        ))
    }

    #[cfg(target_os = "macos")]
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let changed = || Error::new("ownership", "Nginx installation changed since confirmation");
        let identity = identity.ok_or_else(changed)?;
        if !super::scan::valid_version(version) {
            return Err(Error::new("version", version));
        }
        let packages = self.packages();
        let dir = packages.join(format!("nginx-{version}"));
        let _operation = lock(&self.operations)?;
        self.transfer.while_idle(|| {
            let verify = |entry: &Path| {
                if removal_identity(&packages, entry, version).is_ok_and(|token| token == identity)
                {
                    Ok(())
                } else {
                    Err(changed())
                }
            };
            verify(&dir)?;
            let state = self.status()?;
            if matches!(
                state.state,
                Phase::Running | Phase::Starting | Phase::Stopping
            ) && state.bin.as_ref().is_some_and(|bin| bin.starts_with(&dir))
            {
                verify(&dir)?;
                self.stop()?;
                if lock(&self.service)?.has_child() {
                    return Err(Error::new("running", "Nginx is still running"));
                }
            }
            // Never auto-clean a raced replacement on this or a subsequent launch.
            let trash = tempfile::Builder::new()
                .prefix(".removal-")
                .tempdir_in(&packages)?;
            let moved = trash.path().join("package");
            verify(&dir)?;
            fs::rename(&dir, &moved)?;
            let recovery = trash.keep();
            self.installed_revision
                .fetch_add(1, std::sync::atomic::Ordering::Release);
            if verify(&moved).is_err() {
                return Ok(Some(format!("{}: {}", changed(), recovery.display())));
            }
            Ok(fs::remove_dir_all(&recovery)
                .err()
                .map(|error| format!("{}: {error}", recovery.display())))
        })
    }
    #[cfg(not(target_os = "macos"))]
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
#[cfg(not(target_os = "macos"))]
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

#[cfg(target_os = "macos")]
fn cached_release(
    context: &InstallContext,
    version: &str,
    archive: &Path,
    fetch: impl FnOnce() -> Result<()>,
    extract: impl Fn() -> Result<tempfile::TempDir>,
) -> Result<tempfile::TempDir> {
    use flyenv_core::download::managed_zip::{cached_archive, directory_entry_matches};
    let root = context
        .destination()
        .ancestors()
        .nth(2)
        .ok_or_else(|| Error::new("ownership", context.destination().display()))?;
    let dir = if context.destination().parent() == Some(root.join("app").as_path()) {
        let server = root.join("server");
        if server.canonicalize()? != server {
            return Err(Error::new("ownership", server.display()));
        }
        server.join("cache")
    } else {
        root.join("cache")
    };
    if !dir.is_symlink() && !dir.try_exists()? {
        fs::create_dir(&dir)?;
    }
    let cache = dir.join(format!("static-nginx-{version}.tar.xz"));
    let validate = || -> Result<()> {
        context.ensure_active()?;
        if dir.canonicalize()? != dir || !dir.is_dir() {
            return Err(Error::new("ownership", dir.display()));
        }
        Ok(())
    };
    validate()?;
    if let Some(source) = cached_archive(context, &cache, archive)? {
        match context.extract_cached(&extract) {
            Ok(tree) => return Ok(tree),
            Err(error) => {
                validate()?;
                let damaged = matches!(error.code, "archive" | "archivePath")
                    || (error.code == "io"
                        && flyenv_shared::archive::broken_tar_xz(archive, || {
                            context.ensure_active()
                        })?);
                if !damaged || !directory_entry_matches(&cache, &source)? {
                    return Err(error);
                }
                validate()?;
                fs::remove_file(&cache)?;
                fs::remove_file(archive)?;
            }
        }
    }
    fetch()?;
    validate()?;
    // The complete archive survives uninstall. Never replace a concurrent file.
    if let Err(error) = fs::hard_link(archive, &cache) {
        tracing::warn!("Nginx archive cache: {error}");
    }
    extract()
}

#[cfg(target_os = "macos")]
fn verify_package_dir(destination: &Path, directory: &File) -> Result<()> {
    use flyenv_core::download::managed_zip::directory_entry_matches;
    let parent = destination
        .parent()
        .ok_or_else(|| Error::new("path", destination.display()))?;
    if parent.canonicalize()? != parent || !directory_entry_matches(parent, directory)? {
        return Err(Error::new("ownership", parent.display()));
    }
    Ok(())
}

fn install_release(
    release: &Release,
    context: &InstallContext,
    #[cfg(target_os = "macos")] directory: &File,
) -> Result<()> {
    #[cfg(target_os = "macos")]
    verify_package_dir(context.destination(), directory)?;
    let url = descriptor(release)?;
    let staging = context.staging()?;
    let archive = staging.path().join("download");
    let format = if url.path().ends_with(".zip") {
        Format::Zip
    } else {
        Format::TarXz
    };
    let fetch = || -> Result<()> {
        runtime()?.block_on(context.cancellable(async {
            let response = client()?.get(url.clone()).send().await.map_err(network)?;
            write_download(response, &archive, context).await
        }))
    };
    let extract = || {
        context.ensure_active()?;
        unpack(&archive, &staging, format)
    };
    #[cfg(target_os = "macos")]
    let tree = if format == Format::TarXz {
        cached_release(context, &release.version, &archive, fetch, extract)?
    } else {
        fetch()?;
        extract()?
    };
    #[cfg(not(target_os = "macos"))]
    let tree = {
        fetch()?;
        extract()?
    };
    context.ensure_active()?;
    #[cfg(target_os = "macos")]
    verify_package_dir(context.destination(), directory)?;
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
    fs::write(
        root.join(".flyenv-install.json"),
        serde_json::to_vec(&InstallReceipt {
            url: &release.url,
            version: &release.version,
        })
        .map_err(|e| Error::new("receipt", e))?,
    )?;
    #[cfg(target_os = "macos")]
    verify_package_dir(context.destination(), directory)?;
    context.publish(staging, &root)
}

#[cfg(test)]
mod static_catalog_tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn original_package_can_be_removed_without_a_receipt() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let packages = root.join("app");
        let dir = packages.join("nginx-1.28.0");
        let bin = dir.join("sbin/nginx");
        fs::create_dir_all(dir.join("sbin"))?;
        fs::write(&bin, "nginx")?;
        let mut module = NginxModule::open(root.join("private"))?;
        module.packages = packages.clone();
        module.package_dir = Arc::new(File::open(&packages)?);
        let releases = [Release {
            version: "1.28.0".into(),
            url: "https://nginx.org/".into(),
        }];
        let row = catalog_rows(&packages, &releases)?.remove(0);
        assert!(row.installed && row.managed);
        assert!(!dir.join(".flyenv-install.json").exists());
        module.uninstall_confirmed("1.28.0", row.removal_identity.as_deref())?;
        assert!(!dir.exists());
        Ok(())
    }

    #[test]
    fn receipt_without_the_platform_executable_is_only_removable() {
        let temp = tempfile::tempdir().unwrap();
        let release = |v: &str| Release {
            version: v.to_owned(),
            url: format!("https://nginx.org/download/nginx-{v}.zip"),
        };
        let releases = [release("1.2"), release("1.11.3.0")];
        let packages = temp.path().canonicalize().unwrap();
        let rows = || catalog_rows(&packages, &releases).unwrap();
        assert_eq!(rows()[0].version, "1.11.3.0");
        assert!(!rows()[0].managed);
        assert!(catalog_rows(temp.path(), &[release("1.2"), release("1.2")]).is_err());
        let root = temp.path().join("nginx-1.11.3.0");
        fs::create_dir(&root).unwrap();
        let root = root.as_path();
        fs::write(
            root.join(".flyenv-install.json"),
            r#"{"version":"1.11.3.0","url":"https://nginx.org/"}"#,
        )
        .unwrap();
        assert!(rows()[0].managed);
        assert!(!rows()[0].installed);
        assert!(!package_present(root));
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
            assert_eq!(package_present(root), cfg!(target_os = "macos"));
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert!(rows()[0].installed);
        fs::remove_file(root.join(".flyenv-install.json")).unwrap();
        assert!(!rows()[0].managed);
        assert!(rows()[0].installed);
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn cached_install_counts_fetches_and_clears_progress_before_retry() -> Result<()> {
    use flyenv_core::download::{Transfer, TransferState};
    use std::{sync::mpsc, time::Duration};
    for (failure, expected) in [(None, 0), (Some("archive"), 1), (Some("permission"), 0)] {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        fs::create_dir(root.join("cache"))?;
        fs::create_dir(root.join("packages"))?;
        let cache = root.join("cache/static-nginx-1.0.tar.xz");
        fs::write(&cache, b"cached")?;
        let transfer = Arc::new(Transfer::default());
        let monitor = transfer.clone();
        let (tx, rx) = mpsc::channel();
        transfer.start("1.0", &root.join("packages/nginx-1.0"), move |ctx| {
            let staging = ctx.staging()?;
            let archive = staging.path().join("download");
            let mut calls = 0;
            let result = cached_release(
                ctx,
                "1.0",
                &archive,
                || {
                    calls += 1;
                    let progress = monitor.snapshot()?;
                    assert_eq!(progress.state, TransferState::Downloading);
                    assert_eq!(progress.percent, None);
                    fs::write(&archive, b"new")?;
                    Ok(())
                },
                || {
                    if fs::read(&archive)? == b"cached" {
                        let progress = monitor.snapshot()?;
                        assert_eq!(progress.state, TransferState::Installing);
                        assert_eq!(progress.percent, Some(100.0));
                    }
                    if let Some(code) = failure {
                        return Err(Error::new(code, "fixture"));
                    }
                    Ok(tempfile::tempdir_in(staging.path())?)
                },
            );
            tx.send((calls, result.as_ref().err().map(|e| e.code)))
                .unwrap();
            ctx.publish(staging, result?.path())
        })?;
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(5)).unwrap(),
            (expected, failure)
        );
        transfer.shutdown(Duration::from_secs(3))?;
        let bytes = fs::read(cache)?;
        assert_eq!(
            bytes,
            if expected == 0 {
                b"cached".as_slice()
            } else {
                b"new".as_slice()
            }
        );
    }
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod cache_failures;
