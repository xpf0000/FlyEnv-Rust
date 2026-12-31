//! Private env/<flag> entries. The caller holds the command environment lock.
//! Keep the record on the entry itself (never on the installation it links
//! to), so a single rename publishes or exchanges the entire binding.
//! Linux disallows user xattrs on symlinks. Place the link in its own
//! directory and bind the record to both identities on that platform.
use flyenv_module_api::service::Installation;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use rustix::fs::{CWD, RenameFlags, XattrFlags, lgetxattr, lsetxattr, renameat_with};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    os::unix::fs::{MetadataExt, symlink},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize)]
pub(super) struct Slot {
    pub flag: String,
    pub bin: PathBuf,
    pub root: PathBuf,
    pub paths: Vec<PathBuf>,
}

#[cfg(not(target_os = "linux"))]
const ATTRIBUTE: &str = "com.flyenv.path-binding";
#[cfg(target_os = "linux")]
const ATTRIBUTE: &str = "user.com.flyenv.path-binding";
const MAX_RECORD: usize = 16 * 1024;

#[derive(Serialize, Deserialize, PartialEq)]
struct Binding {
    flag: String,
    bin: PathBuf,
    inode: u64,
    target: Target,
    #[cfg(target_os = "linux")]
    link: Option<(u64, i64, i64)>,
}

#[derive(Serialize, Deserialize, PartialEq)]
enum Target {
    Installation(PathBuf),
    Shims {
        directory: u64,
        links: BTreeMap<String, u64>,
    },
}

fn valid_flag(flag: &str) -> bool {
    !flag.is_empty()
        && flag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn python_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("python") else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    rest.is_empty()
        || digits(rest)
        || rest
            .split_once('.')
            .is_some_and(|(a, b)| digits(a) && digits(b))
}

fn shims(path: &Path, item: &Installation) -> Result<Target> {
    let bin = &item.bin;
    let mut names = BTreeSet::from([String::from("python")]);
    let selected = bin
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if python_name(selected) {
        names.insert(selected.to_owned());
    }
    if !selected.to_ascii_lowercase().starts_with("python2")
        && !item.version.trim().starts_with("2.")
    {
        names.insert(String::from("python3"));
    }
    if let Some(parent) = bin.parent()
        && let Ok(entries) = fs::read_dir(parent)
    {
        for entry in entries.flatten() {
            if let Ok(name) = entry.file_name().into_string()
                && python_name(&name)
                && entry.path().canonicalize().is_ok_and(|p| p == *bin)
            {
                names.insert(name);
            }
        }
    }

    fs::create_dir(path)?;
    let dir = path.join("bin");
    fs::create_dir(&dir)?;
    let mut links = BTreeMap::new();
    for name in names {
        let link = dir.join(&name);
        symlink(bin, &link)?;
        links.insert(name, link.symlink_metadata()?.ino());
    }
    Ok(Target::Shims {
        directory: dir.symlink_metadata()?.ino(),
        links,
    })
}

fn executable(bin: &Path) -> bool {
    bin.is_absolute()
        && bin
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.mode() & 0o111 != 0)
        && bin.canonicalize().is_ok_and(|p| p == bin)
}

pub(super) enum Layout {
    Installation,
    Python,
}

fn installation_link(path: &Path) -> PathBuf {
    if cfg!(target_os = "linux") {
        path.join("installation")
    } else {
        path.to_path_buf()
    }
}

#[cfg(target_os = "linux")]
fn link_identity(path: &Path) -> io::Result<(u64, i64, i64)> {
    let meta = path.symlink_metadata()?;
    Ok((meta.ino(), meta.ctime(), meta.ctime_nsec()))
}

fn prepare(path: &Path, flag: &str, item: &Installation, layout: Layout) -> Result<()> {
    let root = &item.install_dir;
    if !executable(&item.bin)
        || !root.is_absolute()
        || !root.is_dir()
        || root.parent().is_none()
        || !item.bin.starts_with(root)
        || root.canonicalize()? != *root
    {
        return Err(Error::new("invalidInstallation", item.bin.display()));
    }
    let target = if matches!(layout, Layout::Python) {
        shims(path, item)?
    } else {
        #[cfg(target_os = "linux")]
        fs::create_dir(path)?;
        symlink(root, installation_link(path))?;
        Target::Installation(root.clone())
    };
    let binding = Binding {
        flag: flag.to_owned(),
        bin: item.bin.clone(),
        inode: path.symlink_metadata()?.ino(),
        #[cfg(target_os = "linux")]
        link: if matches!(target, Target::Installation(_)) {
            Some(link_identity(&installation_link(path))?)
        } else {
            None
        },
        target,
    };
    let data = serde_json::to_vec(&binding).map_err(|e| Error::new("invalidInstallation", e))?;
    if data.len() > MAX_RECORD {
        return Err(Error::new("invalidInstallation", item.bin.display()));
    }
    lsetxattr(path, ATTRIBUTE, &data, XattrFlags::CREATE).map_err(io::Error::from)?;
    Ok(())
}

fn inspect(path: &Path, flag: &str) -> Result<Binding> {
    let foreign = || Error::new("ownership", path.display());
    let meta = path.symlink_metadata()?;
    let mut bytes = [0; MAX_RECORD];
    let size = lgetxattr(path, ATTRIBUTE, &mut bytes[..]).map_err(|_| foreign())?;
    let binding: Binding = serde_json::from_slice(&bytes[..size]).map_err(|_| foreign())?;
    if binding.flag != flag || binding.inode != meta.ino() {
        return Err(foreign());
    }
    match &binding.target {
        Target::Installation(root) => {
            let entry = installation_link(path);
            #[cfg(target_os = "linux")]
            if !meta.is_dir()
                || fs::read_dir(path)?.count() != 1
                || binding.link != Some(link_identity(&entry)?)
            {
                return Err(foreign());
            }
            if !entry.is_symlink()
                || fs::read_link(&entry)? != *root
                || !binding.bin.starts_with(root)
            {
                return Err(foreign());
            }
        }
        Target::Shims { directory, links } => {
            if !meta.is_dir() || fs::read_dir(path)?.count() != 1 || !links.contains_key("python") {
                return Err(foreign());
            }
            let dir = path.join("bin");
            let child = dir.symlink_metadata()?;
            if !child.is_dir()
                || child.ino() != *directory
                || fs::read_dir(&dir)?.count() != links.len()
            {
                return Err(foreign());
            }
            for (name, inode) in links {
                let link = dir.join(name);
                if !python_name(name)
                    || link.symlink_metadata()?.ino() != *inode
                    || fs::read_link(link)? != binding.bin
                {
                    return Err(foreign());
                }
            }
        }
    }
    Ok(binding)
}

pub(super) fn read(owner: &ManagedDirectory) -> Result<Vec<Slot>> {
    let env = owner.path.join("env");
    if env.is_symlink() || owner.path.canonicalize()? != owner.path {
        return Err(Error::new("outsideRoot", env.display()));
    }
    if !env.try_exists()? {
        return Ok(Vec::new());
    }
    let mut slots = Vec::new();
    for entry in fs::read_dir(env)? {
        let entry = entry?;
        let Ok(flag) = entry.file_name().into_string() else {
            continue;
        };
        let path = entry.path();
        // An unrelated file or broken installation cannot suppress healthy slots.
        if !valid_flag(&flag) {
            continue;
        }
        let Ok(binding) = inspect(&path, &flag) else {
            continue;
        };
        if !executable(&binding.bin) {
            continue;
        }
        let (root, path) = match binding.target {
            Target::Installation(root) => (root, installation_link(&path)),
            Target::Shims { .. } => (path.clone(), path),
        };
        let mut paths = vec![path.clone()];
        if let Some(dir) = [path.join("bin"), path.join("sbin")]
            .into_iter()
            .find(|p| p.is_dir())
        {
            paths.push(dir);
        }
        slots.push(Slot {
            flag,
            bin: binding.bin,
            root,
            paths,
        });
    }
    slots.sort_by(|a, b| a.flag.cmp(&b.flag));
    Ok(slots)
}

pub(super) fn change(
    owner: &ManagedDirectory,
    flag: &str,
    item: &Installation,
    enable: bool,
    python: bool,
) -> Result<()> {
    if !valid_flag(flag) || owner.path.canonicalize()? != owner.path {
        return Err(Error::new("outsideRoot", flag));
    }
    let path = owner.create_subdirectory(Path::new("env"))?.join(flag);
    let previous = match path.symlink_metadata() {
        Ok(_) => Some(inspect(&path, flag)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    if !enable {
        let Some(old) = &previous else { return Ok(()) };
        if old.bin != item.bin {
            return Err(Error::new("ownership", path.display()));
        }
    }

    let stage = tempfile::tempdir_in(&owner.path)?;
    let candidate = stage.path().join("slot");
    if enable {
        prepare(
            &candidate,
            flag,
            item,
            if python {
                Layout::Python
            } else {
                Layout::Installation
            },
        )?;
        inspect(&candidate, flag)?;
    }
    let rename = |src: &Path, dst: &Path, flags| {
        renameat_with(CWD, src, CWD, dst, flags).map_err(io::Error::from)
    };
    let Some(old) = previous else {
        return Ok(rename(&candidate, &path, RenameFlags::NOREPLACE)?);
    };
    if enable {
        rename(&candidate, &path, RenameFlags::EXCHANGE)?;
    } else {
        rename(&path, &candidate, RenameFlags::NOREPLACE)?;
    }
    // Verify the displaced entry before allowing TempDir to remove it.
    if !inspect(&candidate, flag).is_ok_and(|moved| moved == old) {
        let flags = if enable {
            RenameFlags::EXCHANGE
        } else {
            RenameFlags::NOREPLACE
        };
        if let Err(error) = rename(&candidate, &path, flags) {
            let kept = stage.keep();
            return Err(Error::new(
                "ownership",
                format!("{}: {error}", kept.display()),
            ));
        }
        return Err(Error::new("ownership", path.display()));
    }
    stage.close().map_err(|e| Error::new("savedRefresh", e))
}

#[cfg(test)]
mod tests;
