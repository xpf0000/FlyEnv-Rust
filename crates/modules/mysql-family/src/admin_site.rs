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
    std::fs::write(root.join("config.inc.php"), DISABLED)?;
    std::fs::write(root.join(".flyenv-release"), SHA256)?;
    ctx.publish(staging, &root)
}

// Never let PHP silently use a different installation's default socket.
const DISABLED: &str = "<?php\nhttp_response_code(503); exit('Open phpMyAdmin from the running database instance in FlyEnv.');\n";

impl SqlModule {
    pub(super) fn bind_admin_site(&self, socket: &Path) -> Result<PathBuf> {
        let root = self
            .site_snapshot(self.admin_site.snapshot()?)?
            .root
            .ok_or_else(|| Error::new("installation", "Install phpMyAdmin first"))?;
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let meta = socket.symlink_metadata()?;
        let path = socket.to_string_lossy();
        if !meta.file_type().is_socket() || !socket::valid_path(&path) {
            return Err(Error::new("path", "Unsupported socket path"));
        }
        let file = root.join("config.inc.php");
        flyenv_core::files::checked_private_file(&file, &root)?;
        let existing = std::fs::read_to_string(&file)?;
        if !managed_configuration(&existing, self.endpoints.checked()?) {
            return Err(Error::new(
                "config",
                "Custom phpMyAdmin configuration preserved",
            ));
        }
        let config = bound_configuration(&path, meta.ino());
        if existing != config {
            use std::io::Write;
            let mut tmp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            tmp.write_all(config.as_bytes())?;
            tmp.persist(&file).map_err(|e| e.error)?;
        }
        Ok(root)
    }
}

fn configuration(path: &str) -> String {
    format!(
        r#"<?php
// FlyEnv private MySQL socket
if (@filetype('{path}') !== 'socket') {{
    http_response_code(503);
    exit('The FlyEnv database instance is stopped.');
}}
$cfg['AllowArbitraryServer'] = false;
$cfg['Servers'][1]['auth_type'] = 'cookie';
$cfg['Servers'][1]['host'] = 'localhost';
$cfg['Servers'][1]['socket'] = '{path}';
$cfg['Servers'][1]['AllowNoPassword'] = false;
$cfg['VersionCheck'] = false;
"#
    )
}

// A shared socket can later be occupied by an unrelated server.
fn bound_configuration(path: &str, inode: u64) -> String {
    configuration(path).replacen("// FlyEnv private MySQL socket", &format!(
        "// FlyEnv MySQL socket\nif (@fileinode('{path}') !== {inode}) {{ http_response_code(503); exit('The FlyEnv database instance is stopped.'); }}"
    ), 1)
}

fn legacy_message(text: &str) -> String {
    text.replace(
        "exit('The FlyEnv database instance is stopped.');",
        "exit('The FlyEnv MySQL instance is stopped.');",
    )
}

fn managed_configuration(text: &str, directory: &Path) -> bool {
    if text == DISABLED || text == DISABLED.replace("database instance", "MySQL instance") {
        return true;
    }
    let Some(path) = text.lines().find_map(|line| {
        line.strip_prefix("$cfg['Servers'][1]['socket'] = '")?
            .strip_suffix("';")
    }) else {
        return false;
    };
    if !socket::valid_path(path) {
        return false;
    }
    if let Some(inode) = text
        .lines()
        .nth(2)
        .and_then(|line| line.rsplit_once(" !== "))
        .and_then(|(_, rest)| rest.split_once(')'))
        .and_then(|(value, _)| value.parse::<u64>().ok())
    {
        let expected = bound_configuration(path, inode);
        return text == expected || text == legacy_message(&expected);
    }
    // Previous releases only generated private, series-specific bindings.
    let socket = Path::new(path);
    let numeric = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    socket.parent() == Some(directory)
        && socket
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".sock"))
            .and_then(|series| series.split_once('.'))
            .is_some_and(|(major, minor)| numeric(major) && numeric(minor))
        && (text == configuration(path) || text == legacy_message(&configuration(path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rebind_only_unmodified_owned_configuration() {
        let directory = Path::new("/private/tmp/flyenv-db-test");
        let old = configuration("/private/tmp/flyenv-db-test/5.7.sock");
        let bound = bound_configuration("/tmp/custom !== db.sock", 123);
        assert!(managed_configuration(&bound, directory));
        assert!(managed_configuration(&legacy_message(&bound), directory));
        assert!(managed_configuration(&legacy_message(&old), directory));
        assert!(!managed_configuration(&(bound + "// edited"), directory));
        assert!(managed_configuration(DISABLED, directory));
        assert!(managed_configuration(&old, directory));
        assert!(!managed_configuration(
            &(old.clone() + "// custom option"),
            directory
        ));
        assert!(!managed_configuration(
            &old.replace("localhost", "127.0.0.1"),
            directory
        ));
        assert!(!managed_configuration(
            &old,
            Path::new("/private/tmp/other")
        ));
        assert!(!managed_configuration(
            &configuration("/private/tmp/flyenv-db-test/custom.sock"),
            directory
        ));
    }
}
