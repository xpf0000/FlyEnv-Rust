//! The Site owner supplies registered vhosts. Apache owns listener adoption, private
//! logs, validation and application to its current generation.
use super::*;
use flyenv_core::files;
use flyenv_module_api::service::{Phase, ServiceAction};
use flyenv_platform::command::isolated_output;
use flyenv_shared::Error;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read};
use std::{io::Write, process::Command, time::Duration};

#[derive(Default)]
pub struct SiteConfiguration {
    pub content: String,
    pub listeners: BTreeMap<u16, bool>,
    pub ids: Vec<String>,
    pub certificates: Vec<(String, PathBuf, PathBuf)>,
    pub fastcgi: bool,
    pub warnings: Vec<String>,
}
pub type SiteSource = Arc<dyn Fn(&Path) -> Result<SiteConfiguration> + Send + Sync>;

pub(super) struct Plan {
    pub sites: SiteConfiguration,
    pub signature: String,
    pub credentials: Vec<(String, Vec<u8>, Vec<u8>)>,
}
fn pem(path: &Path) -> Result<Vec<u8>> {
    use std::os::unix::fs::OpenOptionsExt;
    if path.canonicalize()? != path {
        return Err(Error::new(
            "certificate",
            "The saved credentials path changed",
        ));
    }
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(Error::new(
            "certificate",
            "Expected a regular credentials file",
        ));
    }
    let mut data = Vec::new();
    file.take(1024 * 1024 + 1).read_to_end(&mut data)?;
    if data.len() > 1024 * 1024 {
        return Err(Error::new("certificate", "Apache credential exceeds 1 MiB"));
    }
    Ok(data)
}
// Apache's syntax check can succeed before mod_ssl has loaded the key.
// Verify only public-key output using the OS OpenSSL tool and private PEM snapshots.
fn public_key(root: &Path, pem: &[u8], private: bool) -> Result<Vec<u8>> {
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    file.write_all(pem)?;
    let mut cmd = Command::new("/usr/bin/openssl");
    cmd.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C");
    if private {
        cmd.args(["pkey", "-pubout", "-passin", "pass:"]);
    } else {
        cmd.args(["x509", "-pubkey", "-noout"]);
    }
    cmd.arg("-in").arg(file.path());
    let output = isolated_output(&mut cmd, Duration::from_secs(4), || Ok(())).map_err(|_| {
        Error::new(
            "certificate",
            "The system OpenSSL tool could not validate Apache site credentials",
        )
    })?;
    if !output.status.success() || !output.stdout.starts_with(b"-----BEGIN PUBLIC KEY-----") {
        return Err(Error::new(
            "certificate",
            if private {
                "Invalid or encrypted Apache site private key"
            } else {
                "Invalid Apache site certificate"
            },
        ));
    }
    Ok(output.stdout)
}
impl ApacheModule {
    pub fn with_sites(mut self, source: SiteSource) -> Self {
        self.sites = Some(source);
        self
    }
    pub(super) fn registered_sites(&self) -> Result<Plan> {
        let logs = self.owner.create_subdirectory(Path::new("common/logs"))?;
        let plan = match &self.sites {
            Some(source) => source(&logs)?,
            None => SiteConfiguration::default(),
        };
        for id in &plan.ids {
            for suffix in ["access_log", "error_log"] {
                let log = logs.join(format!("{id}-{suffix}"));
                if log.try_exists()? || log.is_symlink() {
                    files::checked_private_file(&log, &logs)?;
                }
            }
        }
        let mut credentials = Vec::new();
        let mut digest = Sha256::new();
        digest.update(plan.content.as_bytes());
        for (id, cert, key) in &plan.certificates {
            let chain = pem(cert)?;
            let secret = pem(key)?;
            if public_key(&self.owner.path, &chain, false)?
                != public_key(&self.owner.path, &secret, true)?
            {
                return Err(Error::new(
                    "certificate",
                    "The Apache site certificate and key do not match",
                ));
            }
            digest.update(Sha256::digest(&chain));
            credentials.push((id.clone(), chain, secret));
        }
        Ok(Plan {
            sites: plan,
            credentials,
            signature: format!("{:x}", digest.finalize()),
        })
    }
    pub fn remove_retired_site_logs(&self, ids: &std::collections::BTreeSet<String>) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        // Serialize against generation preparation, attach, stop and rollback.
        let _operation = lock(&self.operation)?;
        let _ = self.status()?;
        if lock(&self.runtime)?
            .as_ref()
            .is_some_and(|runtime| runtime.site_ids.iter().any(|id| ids.contains(id)))
        {
            return Err(Error::new(
                "inUse",
                "Apache still owns a removed site's logs; retry after applying its configuration",
            ));
        }
        if self.owner.path.canonicalize()? != self.owner.path {
            return Err(Error::new("ownership", "The Apache data directory changed"));
        }
        use rustix::fs::{AtFlags, FileType, Mode, OFlags, open, openat, statat, unlinkat};
        use std::io::Error as IoError;
        let dir_flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let root = open(&self.owner.path, dir_flags, Mode::empty()).map_err(IoError::from)?;
        let common = openat(&root, "common", dir_flags, Mode::empty()).map_err(IoError::from)?;
        let logs = openat(&common, "logs", dir_flags, Mode::empty()).map_err(IoError::from)?;
        let mut entries = Vec::new();
        for id in ids {
            if id.is_empty()
                || id.len() > 64
                || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err(Error::new("sites", "Invalid Apache log owner ID"));
            }
            for suffix in ["access_log", "error_log"] {
                let name = format!("{id}-{suffix}");
                let stat = match statat(&logs, name.as_str(), AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) => stat,
                    Err(rustix::io::Errno::NOENT) => continue,
                    Err(error) => return Err(IoError::from(error).into()),
                };
                if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile
                    || stat.st_nlink != 1
                {
                    return Err(Error::new(
                        "ownership",
                        format!("Cannot remove changed Apache log {name}"),
                    ));
                }
                entries.push((name, stat.st_dev, stat.st_ino));
            }
        }
        // Use the opened directory even if its path changes while cleaning the pair.
        for (name, device, inode) in entries {
            let stat =
                statat(&logs, name.as_str(), AtFlags::SYMLINK_NOFOLLOW).map_err(IoError::from)?;
            if stat.st_dev != device || stat.st_ino != inode || stat.st_nlink != 1 {
                return Err(Error::new(
                    "ownership",
                    format!("Apache log {name} changed during cleanup"),
                ));
            }
            unlinkat(&logs, name.as_str(), AtFlags::empty()).map_err(IoError::from)?;
        }
        Ok(())
    }

    pub fn apply_sites(&self) -> Result<(Vec<String>, bool)> {
        let plan = self.registered_sites()?;
        let state = self.status()?;
        if state.state == Phase::Running {
            let bin = state
                .bin
                .ok_or_else(|| Error::new("service", "Missing Apache owner identity"))?;
            if lock(&self.runtime)?
                .as_ref()
                .is_some_and(|r| r.site_signature == plan.signature)
            {
                return Ok((plan.sites.warnings, false));
            }
            self.control_bound(
                ServiceAction::RestartSaved {
                    generation: state.generation,
                },
                Some(&bin),
                true,
            )?;
            Ok((plan.sites.warnings, false))
        } else {
            Ok((plan.sites.warnings, !plan.sites.listeners.is_empty()))
        }
    }
}
