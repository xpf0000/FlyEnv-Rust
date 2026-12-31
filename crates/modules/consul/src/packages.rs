use super::*;
use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_core::{
    download::{Progress, managed_zip},
    service_files::checked_private_file,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider, service::Phase};
use flyenv_platform::discovery::version_components;
use managed_zip::Publisher;
use reqwest::Response;
use serde::Deserialize;
use std::time::{Duration, SystemTime};

pub(super) type Packages = managed_zip::Packages<HashiCorp>;
impl VersionProvider for ConsulModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.snapshot()
    }
    fn progress_for(&self, version: &str) -> Result<Progress> {
        self.packages.transfer_for(Some(version))?.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, version: &str) -> Result<()> {
        if let Some(warning) = self.remove_package(version, None)? {
            return Err(Error::new("cleanup", warning));
        }
        Ok(())
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the Consul version before removal"))?;
        self.remove_package(version, Some(identity))
    }
}

impl ConsulModule {
    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        use flyenv_module_api::service::ServiceAction;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let status = self.status()?;
                let active = matches!(
                    status.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) || lock(&self.service)?.has_child();
                if active && status.bin.as_ref().is_none_or(|b| b.starts_with(dir)) {
                    let bin = dir.join(HashiCorp::EXECUTABLE);
                    if identity.is_none()
                        || status.bin.as_ref() != Some(&bin)
                        || status.state != Phase::Running
                    {
                        return Err(Error::new(
                            "running",
                            "Stop this Consul member before uninstalling",
                        ));
                    }
                    self.verify_active_owner(ServiceAction::Stop, Some(&bin))?;
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "Consul is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const TTL: Duration = Duration::from_secs(3600);
const TIMEOUT: Duration = Duration::from_secs(30);
use flyenv_core::download::github_release::CACHE;
use flyenv_core::download::github_release::{GOARCH as ARCH, GOOS, catalog_parameters};

#[derive(Deserialize)]
struct Catalog {
    code: u32,
    data: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    version: String,
    url: String,
}

fn versions(response: Catalog) -> Result<Vec<String>> {
    if response.code != 200 {
        return Err(Error::new("catalog", "Consul catalog unavailable"));
    }
    let mut versions = Vec::new();
    for row in response.data {
        if !HashiCorp::valid(&row.version) || row.url != HashiCorp::url(&row.version) {
            return Err(Error::new(
                "source",
                "Unexpected Consul release URL or architecture",
            ));
        }
        versions.push(row.version);
    }
    versions.sort_by_cached_key(|v| std::cmp::Reverse(version_components(v)));
    versions.dedup();
    Ok(versions)
}

async fn exact(response: reqwest::RequestBuilder, expected: &str) -> Result<Response> {
    let response = response
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != expected {
        return Err(Error::new("source", "Consul release request redirected"));
    }
    Ok(response)
}
async fn metadata(request: reqwest::RequestBuilder, expected: &str) -> Result<Vec<u8>> {
    read_bounded(
        exact(request.timeout(TIMEOUT), expected).await?,
        1024 * 1024,
        Error::new("size", "Consul release metadata too large"),
    )
    .await
}

fn filename(version: &str) -> String {
    format!("consul_{version}_{GOOS}_{ARCH}.zip")
}
fn endpoint(version: &str) -> String {
    format!("https://releases.hashicorp.com/consul/{version}")
}

#[derive(Default)]
pub(super) struct HashiCorp;

impl Publisher for HashiCorp {
    const BIN: &'static str = "consul";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "consul.exe";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;
    const INSTALLED_ROW_REMOVAL: bool = cfg!(windows);

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new("consul").join(version),
            format!("consul-{version}.zip"),
        ))
    }

    fn url(version: &str) -> String {
        format!("{}/{}", endpoint(version), filename(version))
    }
    fn valid(version: &str) -> bool {
        version_components(version).is_some_and(|v| v.len() == 3)
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        let path = root.join(CACHE);
        if let Ok(file) = checked_private_file(&path, root)
            && let Ok(modified) = file.metadata().and_then(|m| m.modified())
            && SystemTime::now()
                .duration_since(modified)
                .is_ok_and(|age| age < TTL)
            && let Ok(json) = flyenv_core::service_files::import_config(&file)
            && let Ok(list) = serde_json::from_str::<Vec<String>>(&json)
            && !list.is_empty()
            && list.iter().all(|v| Self::valid(v))
        {
            return Ok(list);
        }

        let request = client()?.post(CATALOG).json(&catalog_parameters("consul"));
        let bytes = request_io(metadata(request, CATALOG))?;
        let list = versions(serde_json::from_slice(&bytes).map_err(|e| Error::new("catalog", e))?)?;
        if !list.is_empty()
            && !path.is_symlink()
            && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &list)
        {
            eprintln!("Could not cache Consul releases: {e}");
        }
        Ok(list)
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_path_buf()
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(
                entry.file_name().to_str(),
                Some(Self::EXECUTABLE | managed_zip::RECEIPT | "LICENSE.txt")
            ) || !entry.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Preserve the unrecognized file at {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::{MetadataExt, symlink};

    #[test]
    fn flyenv_rows_require_the_exact_platform_community_zip() {
        let rows = |items: Vec<Entry>| {
            versions(Catalog {
                code: 200,
                data: items,
            })
        };
        let entry = |version: &str| Entry {
            version: version.into(),
            url: HashiCorp::url(version),
        };
        assert_eq!(
            rows(
                ["1.22.5", "2.1.1", "1.9.2", "2.1.1"]
                    .into_iter()
                    .map(entry)
                    .collect()
            )
            .unwrap(),
            ["2.1.1", "1.22.5", "1.9.2"]
        );
        for v in ["../2.1.1", "2.1.1+ent", "2.1", "2.1.1-beta"] {
            assert!(rows(vec![entry(v)]).is_err());
        }
        let url = HashiCorp::url("2.1.1");
        for wrong in [
            url.replace(ARCH, "other"),
            url.replace("https:", "http:"),
            url.replace("2.1.1", "2.0.4"),
            format!("{url}?download=1"),
            url.replace("hashicorp.com", "example.invalid"),
        ] {
            assert!(
                rows(vec![Entry {
                    version: "2.1.1".into(),
                    url: wrong
                }])
                .is_err()
            );
        }
        assert!(rows(vec![]).unwrap().is_empty());
    }

    fn fixture(root: &Path) -> (ConsulModule, PathBuf) {
        let module = ConsulModule::new(
            root,
            Arc::new(VersionCache::new(root.join("versions"))),
            Default::default(),
        )
        .unwrap();
        let cache = module
            .owner
            .create_subdirectory(Path::new("cache"))
            .unwrap();
        fs::write(cache.join(CACHE), br#"["2.1.1","1.22.7"]"#).unwrap();
        let dir = module
            .owner
            .create_subdirectory(Path::new("packages/consul-2.1.1"))
            .unwrap();
        (module, dir)
    }

    #[test]
    fn replacing_a_receipt_invalidates_open_confirmation_even_after_refresh() {
        let tmp = tempfile::tempdir().unwrap();
        let (module, dir) = fixture(tmp.path());
        let bin = dir.join(HashiCorp::EXECUTABLE);
        let receipt = dir.join(".flyenv-install.json");
        let foreign = tmp.path().join("other");
        fs::write(&foreign, "preserved").unwrap();
        #[cfg(unix)]
        symlink(&foreign, &bin).unwrap();
        #[cfg(windows)]
        fs::hard_link(&foreign, &bin).unwrap();
        assert!(!module.catalog().unwrap()[0].installed);
        assert!(module.install("2.1.1").is_err());
        assert!(module.uninstall("2.1.1").is_err());
        fs::remove_file(&bin).unwrap();
        fs::write(&bin, "fixture").unwrap();
        #[cfg(unix)]
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        #[cfg(unix)]
        let directory = {
            let meta = dir.metadata().unwrap();
            (meta.dev(), meta.ino())
        };
        #[cfg(windows)]
        let directory = flyenv_platform::windows_private::directory_index(&dir).unwrap();
        let data=serde_json::json!({"url":HashiCorp::url("2.1.1"),"sha256":"34".repeat(32),"directory":directory,"executable":Fingerprint::read(&bin).unwrap()}).to_string();
        fs::write(&receipt, &data).unwrap();
        let token = module
            .catalog()
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap();
        fs::rename(&receipt, tmp.path().join("old")).unwrap();
        fs::write(&receipt, &data).unwrap();
        assert!(module.uninstall_confirmed("2.1.1", Some(&token)).is_err());
        let rows = module.catalog().unwrap();
        assert!(rows[0].managed && !rows[1].installed);
        assert!(module.uninstall_confirmed("2.1.1", Some(&token)).is_err());
        assert!(module.uninstall_confirmed("2.1.1", None).is_err());
        let custom = dir.join("private-notes");
        fs::write(&custom, b"preserve").unwrap();
        assert!(
            module
                .uninstall_confirmed("2.1.1", rows[0].removal_identity.as_deref())
                .is_err()
        );
        assert_eq!(fs::read(&custom).unwrap(), b"preserve");
        fs::remove_file(&bin).unwrap();
        assert!(!module.catalog().unwrap()[0].managed);
        assert!(
            module
                .uninstall_confirmed("2.1.1", rows[0].removal_identity.as_deref())
                .is_err()
        );
        assert_eq!(module.installation_revision(), 0);
        assert_eq!(fs::read_to_string(receipt).unwrap(), data);
        assert_eq!(fs::read_to_string(foreign).unwrap(), "preserved");
    }

    #[test]
    fn cancelling_before_publish_releases_the_lease_and_private_stage() {
        let tmp = tempfile::tempdir().unwrap();
        let (module, dir) = fixture(tmp.path());
        fs::remove_dir(&dir).unwrap();
        module.catalog().unwrap();
        module.install("2.1.1").unwrap();
        module.cancel().unwrap();
        module.shutdown().unwrap();
        assert_eq!(
            module.progress().unwrap().state,
            flyenv_core::download::TransferState::Cancelled
        );
        assert_eq!(dir.parent().unwrap().read_dir().unwrap().count(), 0);
        drop(module);
        assert!(fixture(tmp.path()).1.exists());
    }
}
