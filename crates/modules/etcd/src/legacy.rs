//! Continue the original single member in its installation directory. Never
//! create a member there or stamp the publisher's tree with a managed marker.
mod history;
mod store;
#[cfg(test)]
mod tests;

use super::{storage::MemberIdentity, *};
use flyenv_core::{download::managed_zip::Publisher, service_files as files};
use flyenv_platform::{
    command::check_active,
    paths::{ServerPaths, check_profile},
};
use std::{io::Write, sync::OnceLock};

pub(super) const RECEIPT: &str = ".flyenv-legacy-member";

pub(super) fn unverified(data: &Path) -> Error {
    Error::new(
        "ownership",
        format!(
            "Cannot verify the original FlyEnv etcd member at {}. Check its installation, database, WAL and startup log.",
            data.display()
        ),
    )
}

pub(super) fn desktop_bin(
    owner: &ManagedDirectory,
    config: &Path,
    version: &str,
) -> Result<Option<PathBuf>> {
    let Some(profile) = owner.path.parent() else {
        return Ok(None);
    };
    let Some(paths) = ServerPaths::for_service_profile(profile)? else {
        return Ok(None);
    };
    Ok(
        (config == paths.server.join("etcd").join(document::LIVE)).then(|| {
            paths
                .app
                .join("etcd")
                .join(version)
                .join(releases::Publisher::EXECUTABLE)
        }),
    )
}

pub(super) struct Member {
    profile: PathBuf,
    data: PathBuf,
    bin: PathBuf,
    receipt: Vec<u8>,
    history: Option<history::Proof>,
    bound: OnceLock<()>,
}

impl Member {
    pub(super) fn open(
        profile: &Path,
        data: &Path,
        bin: &Path,
        config: &Path,
        version: &str,
        settings: &settings::Settings,
    ) -> Result<Self> {
        let receipt = identity(profile, data, bin)?;
        let bound = OnceLock::new();
        let history = if registered(profile, &receipt)? {
            bound.get_or_init(|| ());
            None
        } else {
            Some(history::Proof::read(
                bin, config, version, data, settings, profile,
            )?)
        };
        Ok(Self {
            profile: profile.to_owned(),
            data: data.to_owned(),
            bin: bin.to_owned(),
            receipt,
            history,
            bound,
        })
    }

    fn unchanged(&self) -> Result<()> {
        if identity(&self.profile, &self.data, &self.bin)? != self.receipt {
            return Err(unverified(&self.data));
        }
        Ok(())
    }

    pub(super) fn check(&self) -> Result<()> {
        self.unchanged()?;
        if registered(&self.profile, &self.receipt)? != self.bound.get().is_some() {
            return Err(unverified(&self.data));
        }
        Ok(())
    }

    pub(super) fn before_spawn(&self) -> Result<()> {
        self.check()?;
        if self.bound.get().is_none()
            && let Some(proof) = &self.history
        {
            proof.unchanged(&self.data)?;
        }
        self.available()
    }

    // Never probe the DB lock while our own process is using it.
    pub(super) fn available(&self) -> Result<()> {
        store::available(&self.data)
    }

    /// Called under the service lock, after both listeners have proved ownership.
    pub(super) fn bind(&self, current: impl Fn() -> Result<()>) -> Result<()> {
        if self.bound.get().is_some() {
            return current();
        }
        files::create_private_file(
            &self.profile,
            RECEIPT,
            || {
                self.unchanged()?;
                current()?;
                check_active()?;
                Ok(())
            },
            |file| {
                file.write_all(&self.receipt)?;
                file.sync_all()?;
                Ok(())
            },
        )?;
        self.bound.get_or_init(|| ());
        self.check()
    }
}

fn registered(profile: &Path, expected: &[u8]) -> Result<bool> {
    let path = profile.join(RECEIPT);
    let mut entries = fs::read_dir(profile)?;
    let Some(entry) = entries.next() else {
        return Ok(false);
    };
    if entry?.path() != path || entries.next().is_some() {
        return Err(Error::new(
            "ownership",
            "An existing private etcd profile conflicts with the original member",
        ));
    }
    trusted(profile, &path)?;
    files::checked_private_file(&path, profile)?;
    if path.metadata()?.len() != expected.len() as u64 || fs::read(path)? != expected {
        return Err(unverified(profile));
    }
    Ok(true)
}

fn trusted(profile: &Path, path: &Path) -> Result<()> {
    let meta = path.symlink_metadata()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.uid() != profile.metadata()?.uid() || meta.mode() & 0o022 != 0 {
            return Err(unverified(path));
        }
    }
    #[cfg(windows)]
    let _ = profile;
    if meta.is_symlink() || path.canonicalize()? != path {
        return Err(unverified(path));
    }
    Ok(())
}

fn identity(profile: &Path, data: &Path, bin: &Path) -> Result<Vec<u8>> {
    check_profile(profile)?;
    check_profile(data)?;
    // Install, publisher, AppDir and the selected RunPath.
    for dir in data.ancestors().skip(1).take(4) {
        trusted(profile, dir)?;
    }
    for dir in profile.ancestors().take(3) {
        trusted(profile, dir)?;
    }
    trusted(profile, bin)?;
    let install = data.parent().ok_or_else(|| unverified(data))?;
    files::checked_private_file(bin, install)?;
    check_tree(profile, data)?;
    let wal = data.join("member/wal");
    storage::reopenable(profile, data, &wal, data)?;
    let member = MemberIdentity::read(data, &wal)?;
    #[cfg(unix)]
    let owner = flyenv_core::files::file_id(&profile.metadata()?)?;
    #[cfg(windows)]
    let owner = flyenv_platform::windows_private::directory_index(profile)?;
    let value = serde_json::json!({
        "version": profile.file_name().and_then(|n| n.to_str()),
        "directory": data.file_name().and_then(|n| n.to_str()),
        "owner": owner,
        "member": member,
    });
    Ok(value.to_string().into_bytes())
}

fn check_tree(profile: &Path, data: &Path) -> Result<()> {
    let mut dirs = vec![data.to_owned()];
    while let Some(dir) = dirs.pop() {
        check_active()?;
        trusted(profile, &dir)?;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                dirs.push(path);
            } else {
                trusted(profile, &path)?;
                files::checked_private_file(&path, data)?;
            }
        }
    }
    Ok(())
}

fn open_read(path: &Path) -> Result<fs::File> {
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        fs::File::from(
            open(
                path,
                OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(std::io::Error::from)?,
        )
    };
    #[cfg(windows)]
    let file = flyenv_platform::windows_private::open(path, false)?;
    Ok(file)
}
