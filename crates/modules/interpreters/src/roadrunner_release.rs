use flyenv_core::{
    download::{InstallContext, github_release, managed_zip::Publisher, network},
    files::checked_private_file,
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs::{self, File},
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct RoadRunner(github_release::Pins);

const ARM: bool = cfg!(target_arch = "aarch64");
const SOURCE: github_release::Source = github_release::Source {
    app: "roadrunner",
    repository: "roadrunner-server/roadrunner",
    tag_prefix: "v",
    filename: |version| format!("{}.{}", directory(version), RoadRunner::ARCHIVE.1),
};

fn directory(version: &str) -> String {
    let arch = if ARM { "arm64" } else { "amd64" };
    format!("roadrunner-{version}-darwin-{arch}")
}

// Published GitHub asset digests allow a cached installation even when
// the tag endpoint is rate limited. Keep each digest bound to its exact asset.
fn pinned(asset: &str) -> Option<&'static str> {
    match asset {
        "roadrunner-2025.1.15-darwin-arm64.tar.gz" => {
            Some("cc0521bd31478cc39403c2f090fc73db45e87e33a66b6783e9bcf096f321729a")
        }
        "roadrunner-2025.1.15-darwin-amd64.zip" => {
            Some("2059b1564de0352c8d010ffc9f630f9da2174e9430ee1a6aa83d6c2b38bdc6c6")
        }
        _ => None,
    }
}

impl Publisher for RoadRunner {
    const BIN: &'static str = "rr";
    const ARCHIVE: (Format, &'static str) = if ARM {
        (Format::TarGz, "tar.gz")
    } else {
        (Format::Zip, "zip")
    };
    const METADATA_SOURCE: &'static str = "GitHub release SHA256";
    type Asset = String;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(cache)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(String, String)> {
        let digest = match pinned(&(SOURCE.filename)(version)) {
            Some(hash) => hash.to_owned(),
            None => SOURCE.verified_asset(&self.0, client, version).await?.1,
        };
        Ok((SOURCE.url(version), digest))
    }
    async fn asset(client: &Client, url: String) -> Result<Response> {
        let response = client
            .get(&url)
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(|error| network(error.without_url()))?;
        let target = response.url();
        if target.as_str() != url
            && (target.scheme() != "https"
                || target.host_str() != Some("release-assets.githubusercontent.com"))
        {
            return Err(Error::new("source", "Unexpected RoadRunner asset redirect"));
        }
        Ok(response)
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(archive, staging, Self::ARCHIVE.0, 512 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        if tree.join(Self::BIN).is_file() {
            tree.to_owned()
        } else {
            tree.join(directory(version))
        }
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        let cpu = if ARM { 12 } else { 7 };
        let mut header = [0; 8];
        File::open(&bin)?.read_exact(&mut header)?;
        if header != [0xcf, 0xfa, 0xed, 0xfe, cpu, 0, 0, 1] {
            return Err(Error::new(
                "architecture",
                "Unexpected RoadRunner Mach-O architecture",
            ));
        }
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let detected = super::roadrunner_probe::probe(
            || ctx.ensure_active(),
            |arg| {
                let mut cmd = Command::new(&bin);
                cmd.env_clear().current_dir(root).env("HOME", root).arg(arg);
                Ok(flyenv_platform::command::command_output(
                    &mut cmd,
                    Duration::from_secs(5),
                )?)
            },
        )?;
        if detected != version {
            return Err(Error::new(
                "version",
                format!("Expected RoadRunner {version}, found {detected}"),
            ));
        }
        ctx.ensure_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InterpreterModule, Runtime};
    use flyenv_module_api::{
        download::TransferState,
        module::{InstallationProvider, SoftwareModule},
    };
    use flyenv_platform::version_cache::VersionCache;
    use std::{sync::Arc, time::Instant};

    #[test]
    fn one_env_must_match_the_macos_asset_and_release() {
        let version = "2025.1.15";
        let catalog = |url: String| {
            serde_json::to_vec(
                &serde_json::json!({"code":200,"data":[{"version":version,"url":url}]}),
            )
            .unwrap()
        };
        let url = RoadRunner::url(version);
        assert_eq!(SOURCE.versions(&catalog(url.clone())).unwrap(), [version]);
        assert!(
            SOURCE
                .versions(&catalog(url.replace("darwin-", "other-")))
                .is_err()
        );
        assert!(
            SOURCE
                .versions(&catalog(RoadRunner::url("2025.1.14")))
                .is_err()
        );
        assert!(pinned(&(SOURCE.filename)(version)).is_some());
        assert!(pinned("roadrunner-2025.1.15-darwin-arm64.zip").is_none());
    }

    #[test]
    #[ignore = "requires the original RoadRunner catalog and official macOS release"]
    fn official_install_and_uninstall() {
        let root = tempfile::tempdir().unwrap();
        let app = InterpreterModule::new(
            Runtime::RoadRunner,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let provider = app.versions().unwrap();
        let version = "2025.1.15";
        let owner = root.path().join("roadrunner");
        let cached = std::env::var_os("FLYENV_ROADRUNNER_ARCHIVE");
        let rows = provider.catalog().unwrap();
        let row = rows.iter().find(|row| row.version == version).unwrap();
        eprintln!("{} candidates, selected {}", rows.len(), row.url);
        if let Some(archive) = &cached {
            fs::copy(
                archive,
                owner
                    .join("cache")
                    .join(format!("rr-{version}.{}", RoadRunner::ARCHIVE.1)),
            )
            .unwrap();
        }
        provider.install(version).unwrap();
        let started = Instant::now();
        loop {
            let progress = provider.progress().unwrap();
            if progress.state == TransferState::Installed {
                eprintln!("{progress:?}");
                assert_eq!(
                    progress.sha256.as_deref(),
                    pinned(&(SOURCE.filename)(version))
                );
                assert_eq!(progress.bytes == 0, cached.is_some());
                break;
            }
            assert!(
                started.elapsed().as_secs() < 300
                    && !matches!(
                        progress.state,
                        TransferState::Error | TransferState::Cancelled
                    ),
                "{progress:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        let dir = owner.join("packages").join(RoadRunner::dirname(version));
        let bin = dir.join("rr").canonicalize().unwrap();
        assert!(
            app.scan(&[])
                .unwrap()
                .iter()
                .any(|item| item.bin == bin && item.version == version)
        );
        let installed = provider
            .catalog()
            .unwrap()
            .into_iter()
            .find(|row| row.version == version && row.installed && row.managed)
            .unwrap();
        provider
            .uninstall_confirmed(version, installed.removal_identity.as_deref())
            .unwrap();
        assert!(!dir.exists());
    }
}
