use flyenv_core::download::{InstallContext, github_release, managed_zip::Publisher};
use flyenv_shared::{
    Result,
    archive::{Format, unpack_cancellable},
};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct RoadRunner;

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

impl Publisher for RoadRunner {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "rr";
    const ARCHIVE: (Format, &'static str) = if ARM {
        (Format::TarGz, "tar.gz")
    } else {
        (Format::Zip, "zip")
    };

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(cache)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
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
    use std::{
        fs,
        sync::Arc,
        time::{Duration, Instant},
    };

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
                assert_eq!(progress.sha256, None);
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
        let port = std::net::TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        fs::write(
            owner.join(".rr.yaml"),
            include_str!("roadrunner.yaml").replace(":8080", &format!(":{port}")),
        )
        .unwrap();
        let lifecycle = app.mcp_service().unwrap();
        use flyenv_module_api::service::ServiceAction;
        lifecycle
            .control(ServiceAction::StartVersion, Some(&bin))
            .unwrap();
        let uninstall =
            || provider.uninstall_confirmed(version, installed.removal_identity.as_deref());
        assert_eq!(uninstall().unwrap_err().code, "running");
        assert!(bin.is_file());
        lifecycle.control(ServiceAction::Stop, Some(&bin)).unwrap();
        uninstall().unwrap();
        assert!(!dir.exists());
    }
}
