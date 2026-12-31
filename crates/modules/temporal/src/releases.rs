use super::Distribution;
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, GOARCH as ARCH, GOOS, Source},
        managed_zip::Publisher,
    },
    service_files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable, unpack_with_file_alias},
};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

#[cfg(unix)]
use std::{fs, io::Read, os::unix::fs::PermissionsExt};

const MAIN_ARCHIVE: (Format, &str) = if cfg!(windows) {
    (Format::Zip, "zip")
} else {
    (Format::TarGz, "tar.gz")
};
const MAX_EXPANDED_ARCHIVE: u64 = 512 * 1024 * 1024;

#[derive(Default)]
pub struct Server;
#[derive(Default)]
pub struct Cli;

const SERVER: Source = Source {
    app: "temporal",
    repository: "temporalio/temporal",
    tag_prefix: "v",
    filename: |version| format!("temporal_{version}_{GOOS}_{ARCH}.{}", MAIN_ARCHIVE.1),
};
const CLI: Source = Source {
    app: "temporal-cli",
    repository: "temporalio/cli",
    tag_prefix: "v",
    filename: |version| format!("temporal_cli_{version}_{GOOS}_{ARCH}.{}", MAIN_ARCHIVE.1),
};

fn root(tree: &Path, bin: &str, archive_dir: &str) -> PathBuf {
    if tree.join(bin).exists() {
        tree.to_owned()
    } else {
        tree.join(archive_dir)
    }
}

pub(super) fn require_native_executable(bin: &Path) -> Result<()> {
    #[cfg(target_os = "linux")]
    let matches_host = {
        // ELF64 little endian, ET_EXEC or position-independent ET_DYN.
        let mut header = [0; 20];
        fs::File::open(bin)?.read_exact(&mut header)?;
        let machine = if cfg!(target_arch = "aarch64") {
            183
        } else {
            62
        };
        header[..7] == *b"\x7fELF\x02\x01\x01"
            && matches!(u16::from_le_bytes([header[16], header[17]]), 2 | 3)
            && u16::from_le_bytes([header[18], header[19]]) == machine
    };
    #[cfg(windows)]
    let matches_host = {
        use flyenv_platform::discovery::windows::{PeMachine, matches_executable};
        let machine =
            if cfg!(target_arch = "aarch64") && bin.file_name() == Some("ui-server.exe".as_ref()) {
                PeMachine::Arm64
            } else {
                PeMachine::Amd64
            };
        matches_executable(bin, machine)?
    };
    #[cfg(all(unix, not(target_os = "linux")))]
    let matches_host = {
        let mut header = [0; 16];
        fs::File::open(bin)?.read_exact(&mut header)?;
        let cpu = if cfg!(target_arch = "aarch64") {
            [0x0c, 0, 0, 1]
        } else {
            [0x07, 0, 0, 1]
        };
        header[..4] == [0xcf, 0xfa, 0xed, 0xfe]
            && header[4..8] == cpu
            && header[12..16] == [2, 0, 0, 0]
    };
    if !matches_host {
        return Err(Error::new(
            "architecture",
            "Temporal release contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

/// A desktop helper can predate native receipts. Only the distributor's
/// executable in its fixed directory is eligible for automatic invocation.
pub(super) fn desktop_helper<P: Publisher>(
    module: &Path,
    directory: &Path,
    version: &str,
) -> Result<PathBuf> {
    use flyenv_core::download::managed_zip::{Packages, RECEIPT};
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    let bin = checked_private_file(&directory.join(P::EXECUTABLE), directory)?;
    #[cfg(windows)]
    {
        flyenv_platform::paths::check_profile(module)?;
        flyenv_platform::windows_private::check_desktop_executable(directory, &bin)?;
    }
    #[cfg(unix)]
    let owner = module.metadata()?.uid();
    #[cfg(unix)]
    for item in [directory, bin.as_path()] {
        let meta = item.symlink_metadata()?;
        if item.canonicalize()? != item || meta.uid() != owner || meta.mode() & 0o022 != 0 {
            return Err(Error::new("ownership", item.display()));
        }
    }
    if directory.join(RECEIPT).is_symlink() || directory.join(RECEIPT).try_exists()? {
        Packages::<P>::verify_receipt(directory, version)?;
    }
    require_native_executable(&bin)?;
    Ok(bin)
}

fn verify<D: Distribution>(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
    let bin = checked_private_file(&root.join(D::EXECUTABLE), root)?;
    require_native_executable(&bin)?;
    #[cfg(unix)]
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let output = isolated_output(&mut probe(&bin, root), Duration::from_secs(15), || {
        ctx.ensure_active().map_err(io::Error::other)
    })?;
    ctx.ensure_active()?;
    if parse_version::<D>(&output)? != version {
        return Err(Error::new(
            "version",
            "Executable does not report the selected Temporal release",
        ));
    }
    Ok(())
}

impl Publisher for Server {
    const BIN: &'static str = "temporal-server";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "temporal-server.exe";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;
    const INSTALLED_ROW_REMOVAL: bool = cfg!(windows);

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new("temporal").join(version),
            format!("temporal-{version}.{}", MAIN_ARCHIVE.1),
        ))
    }
    const ARCHIVE: (Format, &'static str) = MAIN_ARCHIVE;

    fn url(version: &str) -> String {
        SERVER.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SERVER.catalog(cache)
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_with_file_alias(
            archive,
            staging,
            Self::ARCHIVE.0,
            MAX_EXPANDED_ARCHIVE,
            Path::new("config/development.yaml"),
            Path::new("development-sqlite.yaml"),
            || ctx.ensure_active(),
        )
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        root(
            tree,
            Self::EXECUTABLE,
            &format!("temporal_{version}_{GOOS}_{ARCH}"),
        )
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        verify::<Self>(ctx, root, version)
    }
}

impl Publisher for Cli {
    const BIN: &'static str = "temporal";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "temporal.exe";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;
    const INSTALLED_ROW_REMOVAL: bool = cfg!(windows);

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new("temporal-cli").join(version),
            format!("temporal-cli-{version}.{}", MAIN_ARCHIVE.1),
        ))
    }
    const ARCHIVE: (Format, &'static str) = MAIN_ARCHIVE;

    fn url(version: &str) -> String {
        CLI.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        CLI.catalog(cache)
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(
            archive,
            staging,
            Self::ARCHIVE.0,
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        root(
            tree,
            Self::EXECUTABLE,
            &format!("temporal_cli_{version}_{GOOS}_{ARCH}"),
        )
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        verify::<Self>(ctx, root, version)
    }
}

pub(super) fn probe(bin: &Path, home: &Path) -> std::process::Command {
    let mut command = flyenv_platform::process::service_probe(bin, home);
    command.arg("--version");
    command
}

pub(super) fn parse_version<D: Distribution>(output: &std::process::Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = stdout.lines().chain(stderr.lines()).find_map(|line| {
        if !D::DEV_SERVER && line.contains(" (Server ") {
            return None;
        }
        flyenv_platform::discovery::version_in_banner(line, "version ")
    });
    if let (true, Some(version)) = (output.status.success(), version) {
        Ok(version.into())
    } else {
        Err(Error::new("version", "Expected a Temporal version banner"))
    }
}
