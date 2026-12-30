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
    os::unix::fs::{MetadataExt, PermissionsExt},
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

// Installed runtimes may have been edited since publication. Recreate a
// missing companion atomically. Never follow a link, replace a user file
// or trigger a download while scanning. Staged archives still require that
// the generated configuration and executable names are unoccupied.
fn runtime_file(
    root: &Path,
    name: &str,
    published: bool,
    guard: &impl Fn() -> Result<()>,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    let path = root.join(name);
    if published {
        match path.symlink_metadata() {
            Ok(_) => return checked_private_file(&path, root).map(|_| ()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
    }
    flyenv_core::files::create_private_file(root, name, guard, write)
}

pub(super) fn runtime_files(
    root: &Path,
    destination: &Path,
    guard: impl Fn() -> Result<()>,
) -> Result<()> {
    let published = root == destination;
    let cert = destination.join("cacert.pem");
    let path = cert
        .to_str()
        .filter(|path| !path.contains(['"', '\n', '\r']))
        .ok_or_else(|| Error::new("path", cert.display()))?;
    runtime_file(root, "php", published, &guard, |file| {
        let bin = checked_private_file(&root.join("swoole-cli"), root)?;
        std::io::copy(&mut File::open(bin)?, file)?;
        file.set_permissions(fs::Permissions::from_mode(0o755))?;
        Ok(())
    })?;
    runtime_file(root, "php.ini", published, &guard, |file| {
        let ini = include_str!("swoole.ini").replace("${certFile}", path);
        Ok(file.write_all(ini.as_bytes())?)
    })?;
    runtime_file(root, "php-fpm.conf", published, &guard, |file| {
        Ok(file.write_all(include_bytes!("swoole-fpm.conf"))?)
    })
}

async fn companion(http: &Client, root: &Path, name: &str, url: &str) -> Result<()> {
    let destination = root.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(before) => {
            checked_private_file(&destination, root)?;
            if name == "composer" {
                // Only the private installation tree is passed here. Permissions
                // are applied to the verified open file, never on a later scan.
                let file = File::open(&destination)?;
                let current = file.metadata()?;
                if current.nlink() != 1
                    || !current.is_file()
                    || (before.dev(), before.ino()) != (current.dev(), current.ino())
                {
                    return Err(Error::new("ownership", "Bundled Composer changed"));
                }
                file.set_permissions(fs::Permissions::from_mode(0o755))?;
            }
            return Ok(());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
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
    file.persist_noclobber(destination)
        .map_err(|error| error.error)?;
    Ok(())
}

// These are independent optional resources. A Composer error must not
// prevent the CA request, and the installer reports both as one warning.
async fn prepare_companions(
    http: &Client,
    root: &Path,
    composer_url: &str,
    ca_url: &str,
) -> Result<()> {
    let composer = companion(http, root, "composer", composer_url).await;
    let ca = companion(http, root, "cacert.pem", ca_url).await;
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
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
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
        let tree = unpack_cancellable(archive, staging, Format::TarXz, 512 * 1024 * 1024, || {
            ctx.ensure_active()
        })?;
        // The common publisher checks the assigned executable before verify.
        ctx.ensure_active()?;
        promote_binary(tree.path())?;
        Ok(tree)
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        ctx.ensure_active()?;
        runtime_files(root, ctx.destination(), || ctx.ensure_active())
    }

    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        let root = bin
            .parent()
            .ok_or_else(|| Error::new("path", bin.display()))?;
        let http = client()?;
        runtime()?.block_on(ctx.cancellable(prepare_companions(
            &http,
            root,
            "https://getcomposer.org/download/latest-stable/composer.phar",
            "https://curl.se/ca/cacert.pem",
        )))?;
        Ok(None)
    }
}

#[cfg(test)]
mod companion_tests;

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
    fn existing_companions_are_checked_without_making_a_request() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let http = client().unwrap();
        let rt = runtime().unwrap();
        for name in ["composer", "cacert.pem"] {
            let file = root.join(name);
            fs::write(&file, "existing").unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
            rt.block_on(companion(&http, &root, name, "never requested"))
                .unwrap();
            assert_eq!(fs::read_to_string(&file).unwrap(), "existing");
            assert_eq!(
                fs::metadata(&file).unwrap().permissions().mode() & 0o777,
                if name == "composer" { 0o755 } else { 0o640 }
            );
            fs::remove_file(&file).unwrap();
            std::os::unix::fs::symlink("absent", &file).unwrap();
            assert!(
                rt.block_on(companion(&http, &root, name, "never requested"))
                    .is_err()
            );
            assert!(file.is_symlink());
        }
    }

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
    fn cancelled_repair_keeps_completed_files_and_discards_pending_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        fs::write(root.join("swoole-cli"), "source").unwrap();
        let result = runtime_files(&root, &root, || {
            if root.join("php").exists() && fs::read_dir(&root)?.count() > 2 {
                return Err(Error::new("cancelled", "scan expired"));
            }
            Ok(())
        });
        assert_eq!(result.unwrap_err().code, "cancelled");
        assert_eq!(fs::read(root.join("php")).unwrap(), b"source");
        assert_eq!(fs::read_dir(root).unwrap().count(), 2);
    }

    #[test]
    fn swap_before_commit_cannot_publish_into_a_replacement_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let root = base.join("assigned");
        let moved = base.join("moved");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("swoole-cli"), "source").unwrap();
        let result = runtime_files(&root, &root, || {
            if !moved.exists() && fs::read_dir(&root)?.count() > 1 {
                fs::rename(&root, &moved)?;
                fs::create_dir(&root)?;
                fs::write(root.join("swoole-cli"), "foreign")?;
            }
            Ok(())
        });
        assert!(result.is_err());
        for (dir, expected) in [(root, "foreign"), (moved, "source")] {
            assert_eq!(
                fs::read_to_string(dir.join("swoole-cli")).unwrap(),
                expected
            );
            assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
        }
    }

    #[test]
    fn nested_package_is_published_before_probe_and_only_missing_runtime_files_are_repaired() {
        use std::process::Command;

        let root = tempfile::tempdir().unwrap();
        let app = InterpreterModule::new(
            Runtime::SwooleCli,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let owner = root.path().canonicalize().unwrap().join("swoole-cli");
        let cache = owner.join("cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join(github_release::CACHE), r#"["5.1.8"]"#).unwrap();
        let source = app.versions().unwrap();
        let files = root.path().join("input");
        fs::create_dir_all(files.join("wrapper")).unwrap();
        fs::write(
            files.join("wrapper/swoole-cli"),
            "#!/bin/sh\necho 'Swoole 5.1.8 (cli)'\n",
        )
        .unwrap();
        for name in ["cacert.pem", "composer"] {
            fs::write(files.join(name), "existing").unwrap();
        }
        let archive = cache.join("swoole-cli-5.1.8.tar.xz");
        assert!(
            Command::new("/usr/bin/tar")
                .env("LC_ALL", "C")
                .env("COPYFILE_DISABLE", "1")
                .arg("-cJf")
                .arg(&archive)
                .arg("-C")
                .arg(&files)
                .args(["wrapper", "composer", "cacert.pem"])
                .status()
                .unwrap()
                .success()
        );

        // Check the actual installation path (including the generic executable
        // check), not only the binary promotion helper.
        source.catalog().unwrap();
        source.install("5.1.8").unwrap();
        let begin = Instant::now();
        loop {
            let status = source.progress().unwrap();
            if status.state == TransferState::Installed {
                break;
            }
            assert!(
                !matches!(
                    status.state,
                    TransferState::Cancelled | TransferState::Error
                ) && begin.elapsed() < Duration::from_secs(15),
                "{status:?}"
            );
            std::thread::sleep(Duration::from_millis(30));
        }
        let dir = owner.join("packages/swoole-cli-5.1.8");
        let bin = dir.join("swoole-cli");
        assert_eq!(
            fs::read(&bin).unwrap(),
            fs::read(files.join("wrapper/swoole-cli")).unwrap()
        );
        let php = dir.join("php");
        let ini = dir.join("php.ini");
        let fpm = dir.join("php-fpm.conf");
        fs::write(&ini, "; user edits\n").unwrap();
        fs::remove_file(&fpm).unwrap();
        fs::remove_file(&php).unwrap();
        assert_eq!(
            dir.join("composer")
                .metadata()
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o755
        );
        fs::remove_file(dir.join("composer")).unwrap();
        let rows = app.scan(&[]).unwrap();
        assert!(
            rows.iter()
                .any(|row| row.bin == bin && row.version == "5.1.8")
        );
        assert_eq!(fs::read(&php).unwrap(), fs::read(&bin).unwrap());
        assert_eq!(php.metadata().unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(fs::read_to_string(&ini).unwrap(), "; user edits\n");
        assert!(fpm.is_file());
        assert!(!dir.join("composer").exists());
        fs::write(&php, "custom").unwrap();
        fs::remove_file(&ini).unwrap();
        app.scan(&[]).unwrap();
        assert_eq!(fs::read_to_string(&php).unwrap(), "custom");
        assert!(
            fs::read_to_string(&ini)
                .unwrap()
                .contains(dir.join("cacert.pem").to_str().unwrap())
        );
        let outside = root.path().join("outside");
        fs::write(&outside, "keep").unwrap();
        fs::remove_file(&php).unwrap();
        std::os::unix::fs::symlink(&outside, &php).unwrap();
        assert!(runtime_files(&dir, &dir, || Ok(())).is_err());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "keep");
        fs::remove_file(&php).unwrap();
        fs::write(
            &bin,
            "#!/bin/sh\necho 'Swoole 5.1.8 (cli)'\necho replaced\n",
        )
        .unwrap();
        assert!(!app.scan(&[]).unwrap().iter().any(|row| row.bin == bin));
        assert!(!php.exists());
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
