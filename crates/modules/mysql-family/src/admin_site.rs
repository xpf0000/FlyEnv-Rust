//! The web root is published separately from profiles, sockets and credentials.
use super::*;
use flyenv_core::download::{self, InstallContext, Progress, TransferState};
use flyenv_shared::{Error, archive};
use serde::Serialize;

const RELEASE: &str = "phpMyAdmin-5.2.3-all-languages";
const SHA256: &str = "2d2e13c735366d318425c78e4ee2cc8fc648d77faba3ddea2cd516e43885733f";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Serialize)]
struct Snapshot {
    root: Option<PathBuf>,
    state: TransferState,
    percent: Option<f64>,
    error: Option<String>,
}

impl SqlModule {
    fn site_snapshot(&self, progress: Progress) -> Result<Snapshot> {
        let path = self.owner.path.join(RELEASE);
        let root = if path.try_exists()? {
            let index = path.join("index.php");
            if path.is_symlink()
                || index.is_symlink()
                || !index.is_file()
                || std::fs::read_to_string(path.join(".flyenv-release"))? != SHA256
            {
                return Err(Error::new(
                    "installation",
                    "Unexpected phpMyAdmin directory",
                ));
            }
            Some(path)
        } else {
            None
        };
        Ok(Snapshot {
            root,
            state: progress.state,
            percent: progress.percent,
            error: progress.error,
        })
    }

    pub(super) fn site_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("adminSiteStatus", |_: Empty| {
                self.site_snapshot(self.admin_site.snapshot()?)
            }),
            ModuleOperation::new("adminSiteCancel", |_: Empty| {
                self.site_snapshot(self.admin_site.cancel()?)
            }),
            ModuleOperation::new("adminSiteInstall", |_: Empty| {
                let state = self.site_snapshot(self.admin_site.snapshot()?)?;
                if state.root.is_some() {
                    return Ok(state);
                }
                let lease = self.owner.lease.clone();
                let progress =
                    self.admin_site
                        .start(RELEASE, &self.owner.path.join(RELEASE), move |ctx| {
                            let _lease = lease;
                            install(ctx)
                        })?;
                self.site_snapshot(progress)
            }),
        ]
    }
}

fn install(ctx: &InstallContext) -> Result<()> {
    let staging = ctx.staging()?;
    let zip = staging.path().join("release.zip");
    download::runtime()?.block_on(ctx.cancellable(async {
        let response = download::client()?
            .get(format!(
                "https://files.phpmyadmin.net/phpMyAdmin/5.2.3/{RELEASE}.zip"
            ))
            .send()
            .await
            .map_err(download::network)?
            .error_for_status()
            .map_err(download::network)?;
        download::write_verified(response, &zip, 24 << 20, &[SHA256], ctx).await
    }))?;
    ctx.installing()?;
    let tree =
        archive::unpack_cancellable(&zip, &staging, archive::Format::Zip, 160 << 20, || {
            ctx.ensure_active()
        })?;
    let root = tree.path().join(RELEASE);
    if !root.join("index.php").is_file() {
        return Err(Error::new("archive", "Missing phpMyAdmin index.php"));
    }
    std::fs::write(root.join(".flyenv-release"), SHA256)?;
    ctx.publish(staging, &root)
}
