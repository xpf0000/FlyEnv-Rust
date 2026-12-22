//! Official Mailpit macOS releases and their exact packaged contents.
use super::discovery::{probe_in, probe_version};
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs,
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const FILES: [&str; 3] = ["mailpit", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "mailpit",
    repository: "axllent/mailpit",
    tag_prefix: "v",
    filename: |_| {
        if cfg!(target_arch = "aarch64") {
            "mailpit-darwin-arm64.tar.gz".into()
        } else {
            "mailpit-darwin-amd64.tar.gz".into()
        }
    },
};

#[derive(Default)]
pub(super) struct MailpitRelease(Pins);

impl Publisher for MailpitRelease {
    const BIN: &'static str = "mailpit";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str = "Mailpit GitHub asset digest";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(root)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        if !Self::valid(version) {
            return Err(Error::new("version", "Invalid Mailpit release version"));
        }
        SOURCE.verified_asset(&self.0, client, version).await
    }

    async fn asset(client: &Client, id: u64) -> Result<Response> {
        SOURCE.asset(client, id).await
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
            Format::TarGz,
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false)?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::BIN);
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let home = tempfile::tempdir_in(root)?;
        let reported = probe_version(|args| {
            ctx.ensure_active()?;
            let mut command = probe_in(&bin, home.path());
            command.args(args);
            let output = isolated_output(&mut command, Duration::from_secs(12), || {
                ctx.ensure_active().map_err(io::Error::other)
            });
            ctx.ensure_active()?;
            Ok(output?)
        })?;
        if reported != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected Mailpit release",
            ));
        }
        Ok(())
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root, true)
    }
}

fn check_entries(root: &Path, installed: bool) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name
            .to_str()
            .is_some_and(|name| FILES.contains(&name) || (installed && name == RECEIPT));
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!(
                    "Unexpected Mailpit package entry: {}",
                    entry.path().display()
                ),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}

fn require_macos_executable(bin: &Path) -> Result<()> {
    let mut header = [0; 16];
    fs::File::open(bin)?.read_exact(&mut header)?;
    let cpu = if cfg!(target_arch = "aarch64") {
        [0x0c, 0, 0, 1]
    } else {
        [0x07, 0, 0, 1]
    };
    if header[..4] != [0xcf, 0xfa, 0xed, 0xfe]
        || header[4..8] != cpu
        || header[12..16] != [2, 0, 0, 0]
    {
        return Err(Error::new(
            "architecture",
            "Mailpit archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}
