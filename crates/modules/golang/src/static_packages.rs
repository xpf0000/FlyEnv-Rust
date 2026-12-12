use super::{parse, probe_command, release, releases, runtime_root};
use flyenv_core::{
    download::{
        InstallContext, Progress, Transfer, client, network, parse_sha256, runtime, write_verified,
    },
    files::{checked_private_file, import_config},
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_platform::command::command_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack},
    lock,
    managed::ManagedDirectory,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

const ARCHIVE_LIMIT: u64 = 256 * 1024 * 1024;
const RECEIPT: &str = ".flyenv-install.json";
const CATALOG_CACHE: &str = ".flyenv-catalog.json";
const CATALOG_FRESHNESS: Duration = Duration::from_secs(15 * 60);

pub(super) struct Packages {
    root: PathBuf,
    lease: Arc<File>,
    catalog: Mutex<BTreeMap<String, Pinned>>,
    transfer: Arc<Transfer>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Pinned {
    version: String,
    filename: String,
    sha256: String,
}

impl Pinned {
    fn url(&self) -> String {
        format!("https://dl.google.com/go/{}", self.filename)
    }

    fn matches(&self, version: &str) -> bool {
        releases::archive_suffix().is_some_and(|suffix| {
            self.version == version
                && valid_version(version)
                && self.filename == format!("go{version}{suffix}")
                && parse_sha256(&format!("sha256:{}", self.sha256)).is_ok()
        })
    }
}

fn valid_version(value: &str) -> bool {
    release(value).is_some()
}

fn package_bin(path: &Path) -> PathBuf {
    path.join("bin")
        .join(format!("go{}", env::consts::EXE_SUFFIX))
}

impl Packages {
    pub(super) fn new(owner: &ManagedDirectory) -> Result<Self> {
        Ok(Self {
            root: owner.create_subdirectory(Path::new("packages"))?,
            lease: owner.lease.clone(),
            catalog: Default::default(),
            transfer: Default::default(),
        })
    }

    pub(super) fn root(&self) -> Result<&Path> {
        if !self.root.is_dir() || self.root.canonicalize()? != self.root {
            return Err(Error::new("ownership", "Go package directory changed"));
        }
        Ok(&self.root)
    }

    pub(super) fn shutdown(&self) -> Result<()> {
        self.transfer.shutdown(Duration::from_secs(5))
    }

    fn directory(&self, version: &str) -> Result<PathBuf> {
        if !valid_version(version) {
            return Err(Error::new("argument", "Select an official Go version"));
        }
        Ok(self.root()?.join(format!("go-{version}")))
    }

    fn receipt(path: &Path, version: &str) -> Result<Pinned> {
        if path.canonicalize()? != path || !path.is_dir() {
            return Err(Error::new("ownership", "Go installation directory changed"));
        }
        let receipt = checked_private_file(&path.join(RECEIPT), path)?;
        let receipt: Pinned = serde_json::from_str(&import_config(&receipt)?)
            .map_err(|e| Error::new("ownership", e))?;
        if !receipt.matches(version) {
            return Err(Error::new("ownership", "Go installation receipt changed"));
        }
        Ok(receipt)
    }

    fn read_catalog(&self) -> Result<BTreeMap<String, Pinned>> {
        let root = self.root()?;
        let path = root.join(CATALOG_CACHE);
        let cached = (|| {
            let file = checked_private_file(&path, root).ok()?;
            let modified = file.metadata().ok()?.modified().ok()?;
            if SystemTime::now().duration_since(modified).ok()? >= CATALOG_FRESHNESS {
                return None;
            }
            let entries: BTreeMap<String, Pinned> =
                serde_json::from_str(&import_config(&file).ok()?).ok()?;
            (!entries.is_empty() && entries.iter().all(|(version, row)| row.matches(version)))
                .then_some(entries)
        })();
        if let Some(entries) = cached {
            return Ok(entries);
        }
        let entries = released_packages()?;
        if let Err(error) = save_catalog(root, &path, &entries) {
            tracing::warn!(%error, "Could not cache Go release metadata");
        }
        Ok(entries)
    }
}

fn save_catalog(root: &Path, target: &Path, entries: &BTreeMap<String, Pinned>) -> Result<()> {
    if target.is_symlink() {
        return Err(Error::new("ownership", "Go catalog cache changed"));
    }
    let mut staging = tempfile::NamedTempFile::new_in(root)?;
    let body = serde_json::to_vec(entries).map_err(|e| Error::new("catalog", e))?;
    staging.write_all(&body)?;
    staging.as_file().sync_all()?;
    staging.persist(target).map_err(|e| e.error)?;
    Ok(())
}

fn released_packages() -> Result<BTreeMap<String, Pinned>> {
    let suffix = releases::archive_suffix()
        .ok_or_else(|| Error::new("platform", "Go has no archive for this platform"))?;
    let mut entries = BTreeMap::new();
    for row in releases::official()? {
        let Some(version) = row.version.strip_prefix("go").filter(|v| valid_version(v)) else {
            continue;
        };
        let expected = format!("{}{suffix}", row.version);
        for file in row
            .files
            .into_iter()
            .filter(|file| file.filename == expected)
        {
            let release = Pinned {
                version: version.to_owned(),
                filename: file.filename,
                sha256: parse_sha256(&format!("sha256:{}", file.sha256))?,
            };
            if entries.insert(version.to_owned(), release).is_some() {
                return Err(Error::new("catalog", "Duplicate official Go archive"));
            }
        }
    }
    if entries.is_empty() {
        return Err(Error::new(
            "catalog",
            "No official Go archives for this platform",
        ));
    }
    Ok(entries)
}

impl VersionProvider for Packages {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        let entries = self.read_catalog()?;
        let packages = self.root()?;
        let mut rows = Vec::with_capacity(entries.len());
        for release in entries.values() {
            let path = packages.join(format!("go-{}", release.version));
            let managed = Self::receipt(&path, &release.version).is_ok();
            let bin = package_bin(&path);
            let installed = managed
                && bin.is_file()
                && bin.canonicalize().is_ok_and(|p| p == bin)
                && runtime_root(&bin).is_ok();
            rows.push(ReleaseInfo {
                version: release.version.clone(),
                url: release.url(),
                installed,
                managed,
                removal_identity: None,
            });
        }
        rows.sort_by_cached_key(|row| std::cmp::Reverse(release(&row.version)));
        *lock(&self.catalog)? = entries;
        Ok(rows)
    }

    fn install(&self, version: &str) -> Result<Progress> {
        let release = lock(&self.catalog)?
            .get(version)
            .cloned()
            .ok_or_else(|| Error::new("catalog", "Refresh versions before installing"))?;
        let dest = self.directory(version)?;
        if dest.is_symlink() {
            return Err(Error::new("ownership", "Go installation directory changed"));
        }
        let lease = self.lease.clone();
        self.transfer.start(version, &dest, move |ctx| {
            let _lease = lease;
            install_release(&release, ctx)
        })
    }

    fn progress(&self) -> Result<Progress> {
        self.transfer.snapshot()
    }

    fn cancel(&self) -> Result<Progress> {
        self.transfer.cancel()
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        self.transfer.while_idle(|| {
            let dest = self.directory(version)?;
            Self::receipt(&dest, version)?;
            let trash = tempfile::Builder::new()
                .prefix(".uninstall-")
                .tempdir_in(self.root()?)?;
            fs::rename(dest, trash.path().join("package"))?;
            trash.close()?;
            Ok(())
        })
    }
}

fn install_release(pinned: &Pinned, ctx: &InstallContext) -> Result<()> {
    let staging = ctx.staging()?;
    let archive = staging.path().join("download");
    let rt = runtime()?;
    rt.block_on(ctx.cancellable(async {
        let response = client()?.get(pinned.url()).send().await.map_err(network)?;
        let url = response.url();
        if url.host_str() != Some("dl.google.com")
            || url.path().strip_prefix("/go/") != Some(pinned.filename.as_str())
        {
            return Err(Error::new(
                "source",
                "The official Go archive source changed",
            ));
        }
        ctx.metadata_source("go.dev")?;
        write_verified(response, &archive, ARCHIVE_LIMIT, &[&pinned.sha256], ctx).await
    }))?;
    ctx.installing()?;
    let format = if pinned.filename.ends_with(".zip") {
        Format::Zip
    } else {
        Format::TarGz
    };
    let tree = unpack(&archive, &staging, format)?;
    ctx.ensure_active()?;
    let root = tree.path().join("go");
    let bin = package_bin(&root);
    if parse(command_output(
        &mut probe_command(&bin, runtime_root(&bin)?),
        Duration::from_secs(12),
    )?)? != pinned.version
    {
        return Err(Error::new(
            "version",
            "The archive reports a different Go version",
        ));
    }
    let receipt = serde_json::to_vec(pinned).map_err(|e| Error::new("receipt", e))?;
    std::fs::write(root.join(RECEIPT), receipt)?;
    ctx.publish(staging, &root)
}
