use flyenv_core::{
    download::{
        InstallContext, client, github_release, managed_zip::Publisher, network, read_bounded,
        runtime,
    },
    files::checked_private_file,
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct SwooleCli;

const SOURCE: github_release::Source = github_release::Source {
    app: "swoole-cli",
    repository: "swoole/swoole-cli",
    tag_prefix: "v",
    filename: |tag| {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        };
        let version = tag.rsplit_once('.').map_or(tag, |pair| pair.0);
        format!("swoole-cli-v{version}-macos-{arch}.tar.xz")
    },
};

// OneEnv exposes three components. GitHub tags include the release rebuild number.
fn tag(version: &str) -> String {
    let revision = match version {
        "6.2.2" | "5.1.0" => 2,
        "6.1.1" | "5.1.5" => 1,
        _ => 0,
    };
    format!("{version}.{revision}")
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn runtime_files(root: &Path, destination: &Path) -> Result<()> {
    let cert = destination.join("cacert.pem");
    let path = cert
        .to_str()
        .filter(|path| !path.contains(['"', '\n', '\r']))
        .ok_or_else(|| Error::new("path", cert.display()))?;
    let ini = include_str!("swoole.ini").replace("${certFile}", path);
    create(&root.join("php.ini"), ini.as_bytes())?;
    create(
        &root.join("php-fpm.conf"),
        include_bytes!("swoole-fpm.conf"),
    )?;
    let php = root.join("php");
    std::io::copy(
        &mut File::open(root.join("swoole-cli"))?,
        &mut File::create_new(&php)?,
    )?;
    fs::set_permissions(php, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

async fn companion(http: &Client, root: &Path, name: &str, url: &str) -> Result<()> {
    let response = http
        .get(url)
        .timeout(Duration::from_secs(60))
        .send()
        .await
        .and_then(Response::error_for_status)
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new(
            "source",
            format!("Unexpected redirect for {name}"),
        ));
    }
    let bytes = read_bounded(response, 16 * 1024 * 1024, Error::new("size", name)).await?;
    let marker = if name == "composer" {
        "__HALT_COMPILER();"
    } else {
        "-----BEGIN CERTIFICATE-----"
    };
    if !bytes
        .windows(marker.len())
        .any(|part| part == marker.as_bytes())
    {
        return Err(Error::new("resource", format!("Invalid {name} download")));
    }
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    file.write_all(&bytes)?;
    if name == "composer" {
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    file.persist_noclobber(root.join(name))
        .map_err(|error| error.error)?;
    Ok(())
}

// The archive extractor rejects links, duplicate names and escaping paths.
// Older releases may wrap the executable in a subdirectory.
fn promote_binary(root: &Path) -> Result<()> {
    let target = root.join("swoole-cli");
    if target.is_file() {
        return Ok(());
    }
    let mut dirs = vec![root.to_owned()];
    let mut found = None;
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                dirs.push(entry.path());
            } else if kind.is_file() && entry.file_name() == "swoole-cli" {
                if found.is_some() {
                    return Err(Error::new("archive", "Ambiguous Swoole CLI executables"));
                }
                found = Some(entry.path());
            }
        }
    }
    let source = found.ok_or_else(|| Error::new("archive", "Missing Swoole CLI executable"))?;
    std::io::copy(&mut File::open(source)?, &mut File::create_new(target)?)?;
    Ok(())
}

const STAGING: &str = ".flyenv-swoole-cli-transfer";

// Construction holds the exclusive module lease. Only recover directories
// bearing this publisher's private marker, never unknown transfer folders.
pub(super) fn recover(owner: &flyenv_shared::managed::ManagedDirectory) -> Result<()> {
    let packages = owner.create_subdirectory(Path::new(SwooleCli::DIRECTORY))?;
    for entry in fs::read_dir(packages)? {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && entry
                .file_name()
                .to_string_lossy()
                .starts_with(".transfer-")
            && checked_private_file(&entry.path().join(STAGING), &entry.path()).is_ok()
            && let Err(error) = fs::remove_dir_all(entry.path())
        {
            eprintln!("Swoole CLI transfer cleanup: {error}");
        }
    }
    Ok(())
}

impl Publisher for SwooleCli {
    const STAGING_MARKER: Option<&'static str> = Some(STAGING);
    const BIN: &'static str = "swoole-cli";
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
    fn url(version: &str) -> String {
        SOURCE.url(&tag(version))
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(cache, Self::BIN, Self::url)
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
        unpack_cancellable(archive, staging, Format::TarXz, 512 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        ctx.ensure_active()?;
        promote_binary(root)?;
        runtime_files(root, ctx.destination())
    }

    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        let root = bin
            .parent()
            .ok_or_else(|| Error::new("path", bin.display()))?;
        let http = client()?;
        runtime()?.block_on(ctx.cancellable(async {
            let composer = companion(
                &http,
                root,
                "composer",
                "https://getcomposer.org/download/latest-stable/composer.phar",
            )
            .await;
            let ca = companion(&http, root, "cacert.pem", "https://curl.se/ca/cacert.pem").await;
            match (composer, ca) {
                (Ok(()), Ok(())) => Ok(()),
                (Err(first), Err(second)) => Err(Error::new(
                    "resource",
                    format!(
                        "Composer: {}\ncacert.pem: {}",
                        first.message, second.message
                    ),
                )),
                (Err(error), _) => Err(Error::new(
                    "resource",
                    format!("Composer: {}", error.message),
                )),
                (_, Err(error)) => Err(Error::new(
                    "resource",
                    format!("cacert.pem: {}", error.message),
                )),
            }
        }))?;
        Ok(None)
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
    fn interrupted_download_only_reclaims_private_staging() {
        let temp = tempfile::tempdir().unwrap();
        let owner =
            flyenv_shared::managed::ManagedDirectory::open(temp.path(), "swoole-cli").unwrap();
        let packages = owner.create_subdirectory(Path::new("packages")).unwrap();
        let marked = packages.join(".transfer-own");
        let unknown = packages.join(".transfer-other");
        let link = packages.join(".transfer-link");
        fs::create_dir(&marked).unwrap();
        fs::create_dir(&unknown).unwrap();
        File::create_new(marked.join(STAGING)).unwrap();
        std::os::unix::fs::symlink(&unknown, &link).unwrap();
        recover(&owner).unwrap();
        assert!(!marked.exists());
        assert!(unknown.is_dir() && link.is_symlink());
    }

    #[test]
    fn nested_binary_must_be_unique() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        assert!(promote_binary(root).is_err());
        for folder in ["v1", "v2"] {
            fs::create_dir(root.join(folder)).unwrap();
            fs::write(root.join(folder).join("swoole-cli"), folder).unwrap();
        }
        assert!(promote_binary(root).is_err());
        fs::remove_file(root.join("v1/swoole-cli")).unwrap();
        promote_binary(root).unwrap();
        assert_eq!(fs::read(root.join("swoole-cli")).unwrap(), b"v2");
    }

    #[test]
    #[ignore = "downloads the original OneEnv catalog and official runtime files"]
    fn official_install_and_uninstall() {
        let root = tempfile::tempdir().unwrap();
        let app = InterpreterModule::new(
            Runtime::SwooleCli,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let source = app.versions().unwrap();
        let version = "5.1.8";
        let rows = source.catalog().unwrap();
        let row = rows.iter().find(|item| item.version == version).unwrap();
        eprintln!("{} candidates, selected {}", rows.len(), row.url);
        if let Some(archive) = std::env::var_os("FLYENV_SWOOLE_ARCHIVE") {
            fs::copy(
                archive,
                root.path().join("swoole-cli/cache/swoole-cli-5.1.8.tar.xz"),
            )
            .unwrap();
        }
        source.install(version).unwrap();
        let started = Instant::now();
        loop {
            let progress = source.progress().unwrap();
            if progress.state == TransferState::Installed {
                eprintln!("{progress:?}");
                break;
            }
            assert!(
                started.elapsed().as_secs() < 600
                    && !matches!(
                        progress.state,
                        TransferState::Error | TransferState::Cancelled
                    ),
                "{progress:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        let dir = root.path().join("swoole-cli/packages/swoole-cli-5.1.8");
        for file in [
            "swoole-cli",
            "php",
            "php.ini",
            "php-fpm.conf",
            "composer",
            "cacert.pem",
        ] {
            assert!(dir.join(file).is_file(), "{file}");
        }
        let ini = dir.join("php.ini");
        let mut contents = fs::read_to_string(&ini).unwrap();
        assert!(
            contents.contains(
                &dir.canonicalize()
                    .unwrap()
                    .join("cacert.pem")
                    .display()
                    .to_string()
            )
        );
        contents.push_str("\n; preserve edits\n");
        fs::write(&ini, &contents).unwrap();
        let rows = app.scan(&[]).unwrap();
        assert!(rows.iter().any(|row| row.version == version
            && row.bin == dir.join("swoole-cli").canonicalize().unwrap()));
        assert_eq!(fs::read_to_string(&ini).unwrap(), contents);
        let row = source
            .catalog()
            .unwrap()
            .into_iter()
            .find(|row| row.version == version && row.installed)
            .unwrap();
        source
            .uninstall_confirmed(version, row.removal_identity.as_deref())
            .unwrap();
        assert!(!dir.exists());
    }
}
