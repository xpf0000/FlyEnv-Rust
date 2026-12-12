use super::*;
use flyenv_core::{
    files,
    release_claim::{MARKER, ReleaseClaim},
    web_panel::owned_connection,
};
use std::io::{Read, Write};

pub(super) enum ProfileAccess {
    Check,
    Launch,
    Reopen,
}
pub(super) struct Plan {
    pub bin: PathBuf,
    pub version: String,
    identity: Fingerprint,
    member: std::sync::OnceLock<super::storage::MemberIdentity>,
    pub settings: settings::Settings,
    pub work: tempfile::TempDir,
}
impl Plan {
    pub fn prepare(module: &EtcdModule, bin: &Path) -> Result<Self> {
        let install = module.verified_installation(bin)?;
        let version = install.version;
        let profile = module.owner.path.join("profiles").join(&version);
        let settings = settings::effective(&module.raw()?.text, bin, &profile)?;
        let work = tempfile::Builder::new()
            .prefix("etcd-")
            .tempdir_in(module.owner.create_subdirectory(Path::new("runtime"))?)?;
        fs::write(work.path().join("etcd.yaml"), &settings.yaml)?;
        let plan = Self {
            bin: bin.into(),
            version,
            identity: install.identity,
            member: Default::default(),
            settings,
            work,
        };
        plan.paths(&module.owner, ProfileAccess::Check)?;
        Ok(plan)
    }
    pub fn matches(&self, install: &super::discovery::Install) -> bool {
        self.version == install.version && self.identity == install.identity
    }
    pub fn require_current(&self, module: &EtcdModule) -> Result<()> {
        if module
            .verified_installation(&self.bin)
            .is_ok_and(|install| self.matches(&install))
        {
            return Ok(());
        }
        Err(Error::new(
            "installationChanged",
            format!(
                "etcd {} installation changed since the launch plan was prepared: {}. Refresh installations before opening this member.",
                self.version,
                self.bin.display()
            ),
        ))
    }
    pub fn paths(
        &self,
        owner: &ManagedDirectory,
        access: ProfileAccess,
    ) -> Result<Option<ReleaseClaim>> {
        let existing = matches!(access, ProfileAccess::Reopen) || self.member.get().is_some();
        if existing
            && !owner
                .path
                .join("profiles")
                .join(&self.version)
                .join(MARKER)
                .is_file()
        {
            return Err(Error::new(
                "ownership",
                "The running etcd member lost its release marker; keep it running until ownership is restored",
            ));
        }
        let profile = owner.create_subdirectory(&Path::new("profiles").join(&self.version))?;
        super::storage::reopenable(&profile, &owner.path)?;
        let marker = profile.join(MARKER);
        if marker.try_exists()? {
            files::checked_private_file(&marker, &owner.path)?;
            if fs::read_to_string(&marker)?.trim() != self.version {
                return Err(Error::new(
                    "dataVersion",
                    "The etcd member belongs to a different release",
                ));
            }
            let identity = super::storage::MemberIdentity::read(&profile)?;
            if self.member.get().is_some_and(|old| *old != identity) {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "The etcd member changed in {}. Restore the original database and WAL before restarting.",
                        profile.display()
                    ),
                ));
            }
            self.member.get_or_init(|| identity);
            // A private member may only contain directories and singly linked regular files.
            let mut dirs = vec![profile];
            while let Some(dir) = dirs.pop() {
                for entry in fs::read_dir(dir)? {
                    let entry = entry?;
                    if entry.file_type()?.is_dir() {
                        dirs.push(entry.path())
                    } else {
                        files::checked_private_file(&entry.path(), &owner.path)?;
                    }
                }
            }
            return Ok(None);
        }
        if existing {
            return Err(Error::new(
                "ownership",
                "The running etcd member lost its release marker",
            ));
        }
        if fs::read_dir(&profile)?.next().is_some() {
            return Err(Error::new(
                "ownership",
                "Existing etcd data has no verified release ownership",
            ));
        }
        if matches!(access, ProfileAccess::Launch) {
            Ok(Some(ReleaseClaim::create(&profile, &self.version)?))
        } else {
            Ok(None)
        }
    }
    pub fn ready(&self, pid: u32) -> Result<()> {
        let mut stream = owned_connection(pid, self.settings.api)?;
        stream
            .write_all(b"GET /health HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")?;
        let mut response = String::new();
        stream.take(32768).read_to_string(&mut response)?;
        let healthy = response
            .split_once("\r\n\r\n")
            .is_some_and(|(header, body)| {
                header.split_whitespace().nth(1) == Some("200")
                    && serde_json::from_str::<serde_json::Value>(body)
                        .is_ok_and(|value| value["health"] == "true")
            });
        if !healthy {
            return Err(Error::new(
                "ready",
                "etcd client has not confirmed member health",
            ));
        }
        drop(owned_connection(pid, self.settings.peer)?);
        Ok(())
    }
}
