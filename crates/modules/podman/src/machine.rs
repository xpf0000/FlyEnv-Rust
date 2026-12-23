use super::*;
use rustix::fs::{
    AtFlags, Mode, OFlags, RenameFlags, mkdirat, open, openat, renameat_with, unlinkat,
};
use serde_json::Value;
use std::{
    cell::Cell,
    fs::File,
    io::{self, Read, Write},
    os::unix::fs::MetadataExt,
    path::Component,
};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Machine {
    name: String,
    is_default: bool,
    pub state: String,
    cpus: u32,
    memory: u32,
    disk: u32,
    pub rootful: bool,
    user_mode_networking: bool,
    rosetta: bool,
    created: String,
    last_up: String,
    identity_path: String,
    remote_username: String,
    ssh_port: u32,
    pub socket: String,
}
#[derive(Serialize)]
pub(super) struct Init {
    version: String,
    brew: bool,
    arm: bool,
    machines: Vec<Machine>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Action {
    name: String,
    action: String,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Edit {
    edit: bool,
    form: Form,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Form {
    name: String,
    cpus: u32,
    memory: u32,
    disk: u32,
    is_default: bool,
    rootful: bool,
    rosetta: bool,
    remote_username: String,
}

pub(super) fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
pub(super) fn number(v: &Value) -> u32 {
    v.as_u64()
        .and_then(|n| n.try_into().ok())
        .unwrap_or_default()
}

impl Profile {
    pub fn inspect(&self, name: &str) -> Result<Machine> {
        if !valid_name(name) {
            return Err(invalid());
        }
        let info = self.json(&["machine", "inspect", name])?;
        let v = info
            .first()
            .filter(|v| v["Name"] == name)
            .ok_or_else(invalid)?;
        let res = &v["Resources"];
        let ssh = &v["SSHConfig"];
        Ok(Machine {
            name: name.into(),
            state: text(&v["State"]),
            cpus: number(&res["CPUs"]),
            memory: number(&res["Memory"]),
            disk: number(&res["DiskSize"]),
            rootful: v["Rootful"] == true,
            user_mode_networking: v["UserModeNetworking"] == true,
            rosetta: v["Rosetta"] == true,
            created: text(&v["Created"]),
            last_up: text(&v["LastUp"]),
            identity_path: text(&ssh["IdentityPath"]),
            remote_username: text(&ssh["RemoteUsername"]),
            ssh_port: number(&ssh["Port"]),
            socket: text(&v["ConnectionInfo"]["PodmanSocket"]["Path"]),
            is_default: v["Default"] == true,
        })
    }
    fn machines(&self) -> Result<Vec<Machine>> {
        let mut rows = vec![];
        for v in self.json(&["machine", "list", "--format", "json"])? {
            check_active()?;
            let name = text(&v["Name"]);
            if !valid_name(&name) {
                return Err(invalid());
            }
            let mut row = self.inspect(&name).unwrap_or_else(|_| Machine {
                name,
                state: if v["Running"] == true {
                    "running"
                } else {
                    "stopped"
                }
                .into(),
                ..Default::default()
            });
            row.is_default = v["Default"] == true;
            rows.push(row)
        }
        rows.sort_by_cached_key(|row| {
            std::cmp::Reverse(chrono::DateTime::parse_from_rfc3339(&row.created).ok())
        });
        Ok(rows)
    }

    // Shared across machines but deliberately separate from containers.conf.
    fn rosetta(&mut self, enabled: bool, version: &str) -> Result<()> {
        if !cfg!(target_arch = "aarch64") || !supports_rosetta(version) {
            return Ok(());
        }
        let base = self
            .env
            .get("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.home.join(".config"));
        if !base.is_absolute() || self.fixture && !base.starts_with(&self.home) {
            return Err(invalid());
        }
        let dir = base.join("containers/containers.conf.d");
        write_preference(&dir, enabled)?;
        let file = dir.join(PREFERENCE);
        if self.env.contains_key("CONTAINERS_CONF") {
            self.env
                .entry("CONTAINERS_CONF_OVERRIDE".into())
                .or_insert_with(|| file.to_string_lossy().into_owned());
        }
        Ok(())
    }
}
const PREFERENCE: &str = "flyenv-podman.conf";
const MARKER: &str = "# Managed by FlyEnv.";

// Never follow a symlink in HOME or XDG_CONFIG_HOME, including while creating
// missing parents. Publication and cleanup stay relative to the same directory.
fn preference_dir(path: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW_ANY;
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let mut dir = File::from(open("/", flags, Mode::empty())?);
    for part in path.components() {
        let Component::Normal(name) = part else {
            continue;
        };
        dir = match openat(&dir, name, flags, Mode::empty()) {
            Err(rustix::io::Errno::NOENT) => {
                match mkdirat(&dir, name, Mode::RWXU) {
                    Ok(()) | Err(rustix::io::Errno::EXIST) => (),
                    Err(e) => return Err(e.into()),
                }
                openat(&dir, name, flags, Mode::empty())?
            }
            result => result?,
        }
        .into();
    }
    Ok(dir)
}

fn write_preference(path: &Path, enabled: bool) -> Result<()> {
    let dir = preference_dir(path)?;
    let read = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let rename = match openat(&dir, PREFERENCE, read, Mode::empty()) {
        Err(rustix::io::Errno::NOENT) => RenameFlags::NOREPLACE,
        Err(e) => return Err(io::Error::from(e).into()),
        Ok(fd) => {
            let mut file = File::from(fd);
            let meta = file.metadata()?;
            let mut prefix = [0; MARKER.len()];
            if !meta.is_file()
                || meta.nlink() != 1
                || file.read_exact(&mut prefix).is_err()
                || prefix != MARKER.as_bytes()
            {
                return Err(Error::new("ownership", "Unmanaged Podman drop-in"));
            }
            RenameFlags::empty()
        }
    };
    let scratch = format!(".flyenv-podman-{}", uuid::Uuid::new_v4());
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let mut file = File::from(
        openat(&dir, scratch.as_str(), flags, Mode::RUSR | Mode::WUSR).map_err(io::Error::from)?,
    );
    let result = (|| -> io::Result<()> {
        writeln!(
            file,
            "{MARKER} Global Podman [machine] rosetta preference (not per-VM).\n# Safe to delete. Honored by Podman >= 5.1.0 on Apple Silicon.\n[machine]\nrosetta = {enabled}"
        )?;
        file.sync_all()?;
        renameat_with(&dir, scratch.as_str(), &dir, PREFERENCE, rename)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = unlinkat(&dir, scratch.as_str(), AtFlags::empty());
    }
    result.map_err(Error::from)
}

fn supports_rosetta(raw: &str) -> bool {
    let Some(c) = regex::Regex::new(r"(\d+)\.(\d+)")
        .ok()
        .and_then(|re| re.captures(raw))
    else {
        return false;
    };
    match (c[1].parse::<u32>(), c[2].parse::<u32>()) {
        (Ok(major), Ok(minor)) => (major, minor) >= (5, 1),
        _ => false,
    }
}
impl Form {
    fn args(&self, edit: bool) -> Result<Vec<String>> {
        if self.name.len() > 32
            || !valid_name(&self.name)
            || !(1..=16).contains(&self.cpus)
            || !(512..=32768).contains(&self.memory)
        {
            return Err(invalid());
        }
        let mut args = vec![
            "machine".into(),
            if edit { "set" } else { "init" }.into(),
            "--cpus".into(),
            self.cpus.to_string(),
            "--memory".into(),
            self.memory.to_string(),
        ];
        if !edit {
            if !(10..=1024).contains(&self.disk) {
                return Err(invalid());
            }
            args.extend(["--disk-size".into(), self.disk.to_string()]);
            if self.is_default {
                args.push("--now".into())
            }
        }
        args.push(
            if self.rootful {
                "--rootful"
            } else {
                "--rootful=false"
            }
            .into(),
        );
        if !edit && !self.remote_username.is_empty() {
            if !valid_name(&self.remote_username) {
                return Err(invalid());
            }
            args.extend(["--username".into(), self.remote_username.clone()]);
        }
        args.push(self.name.clone());
        Ok(args)
    }
}
impl Podman {
    fn version(&self, p: &Profile, force: bool) -> Result<String> {
        let Some(bin) = p.find("podman")? else {
            return Ok(String::new());
        };
        let probed = Cell::new(false);
        self.cache.version(
            &bin,
            "podman/1",
            check_active,
            |s| (!force || probed.get()) && !s.is_empty() && s.len() < 256,
            |file| {
                probed.set(true);
                p.run(file, &["--version"], 10)?
                    .split_whitespace()
                    .last()
                    .map(str::to_owned)
                    .ok_or_else(invalid)
            },
        )
    }
    pub(super) fn init(&self, force: bool) -> Result<Init> {
        let p = self.profile(force)?;
        let version = self.version(&p, force)?;
        let machines = if version.is_empty() {
            vec![]
        } else {
            p.machines()?
        };
        Ok(Init {
            version,
            brew: p.find("brew")?.is_some(),
            arm: cfg!(target_arch = "aarch64"),
            machines,
        })
    }
    pub(super) fn machine_action(&self, r: Action) -> Result<bool> {
        self.exclusive(&r.name, |p| {
            p.inspect(&r.name)?;
            match r.action.as_str() {
                "start" | "stop" => p.pod(&["machine", &r.action, &r.name])?,
                "remove" if r.confirmed => p.pod(&["machine", "rm", "-f", &r.name])?,
                _ => return Err(invalid()),
            };
            Ok(true)
        })
    }
    pub(super) fn save_machine(&self, r: Edit) -> Result<bool> {
        let form = r.form;
        let args = form.args(r.edit)?;
        self.exclusive(&form.name, |profile| {
            let mut p = profile.clone();
            let restart = if r.edit {
                p.inspect(&form.name)?.state == "running"
            } else {
                if p.machines()?.iter().any(|m| m.name == form.name) {
                    return Err(invalid());
                }
                p.rosetta(form.rosetta, &self.version(&p, false)?)?;
                false
            };
            if restart {
                p.pod(&["machine", "stop", &form.name])?;
            }
            p.pod(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
            if restart {
                p.pod(&["machine", "start", &form.name])?;
            }
            Ok(true)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn preference_rejects_symlinks_before_creating_children() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let home = root.join("fixture");
        let outside = root.join("outside");
        fs::create_dir(&home)?;
        fs::create_dir(&outside)?;
        let base = home.join(".config");
        symlink(&outside, &base)?;
        let dir = base.join("containers/containers.conf.d");
        assert!(write_preference(&dir, true).is_err());
        assert!(!outside.join("containers").exists());
        fs::remove_file(&base)?;
        fs::create_dir(&base)?;
        symlink(&outside, base.join("containers"))?;
        assert!(write_preference(&dir, true).is_err());
        assert!(!outside.join("containers.conf.d").exists());
        fs::remove_file(base.join("containers"))?;
        fs::create_dir_all(&dir)?;
        symlink(outside.join("file"), dir.join(PREFERENCE))?;
        assert!(write_preference(&dir, true).is_err());
        assert!(!outside.join("file").exists());
        assert!(write_preference(&home.join("new/../outside"), true).is_err());
        assert!(!home.join("new").exists());
        Ok(())
    }

    #[test]
    fn preference_replaces_only_managed_private_file() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let dir = root.join("config/containers/containers.conf.d");
        write_preference(&dir, true)?;
        write_preference(&dir, false)?;
        let file = dir.join(PREFERENCE);
        assert!(fs::read_to_string(&file)?.ends_with("rosetta = false\n"));
        fs::hard_link(&file, root.join("other"))?;
        assert!(write_preference(&dir, true).is_err());
        assert_eq!(fs::read_dir(&dir)?.count(), 1);
        Ok(())
    }

    #[test]
    fn init_arguments() {
        let mut form = Form {
            name: "dev".into(),
            cpus: 4,
            memory: 4096,
            disk: 20,
            is_default: true,
            rootful: false,
            remote_username: "demo".into(),
            rosetta: true,
        };
        assert_eq!(
            form.args(false).unwrap().join(" "),
            "machine init --cpus 4 --memory 4096 --disk-size 20 --now --rootful=false --username demo dev"
        );
        form.rootful = true;
        assert_eq!(
            form.args(true).unwrap().join(" "),
            "machine set --cpus 4 --memory 4096 --rootful dev"
        );
        form.disk = 9;
        assert!(form.args(false).is_err());
        form.disk = 1024;
        assert!(form.args(false).is_ok());
    }
    #[test]
    fn rosetta_threshold() {
        for raw in ["podman version 5.1.0", "5.1", "5.2.0-rc1", "6.0"] {
            assert!(supports_rosetta(raw))
        }
        for raw in ["", "unknown", "5.0.9", "4.8.3"] {
            assert!(!supports_rosetta(raw))
        }
    }
    #[test]
    #[cfg(target_arch = "aarch64")]
    fn global_preference_isolated() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut p = Profile::fixture(temp.path().canonicalize()?)?;
        let base = p.home.join("xdg");
        p.env
            .insert("XDG_CONFIG_HOME".into(), base.to_str().unwrap().into());
        p.env.insert("CONTAINERS_CONF".into(), "custom".into());
        p.rosetta(true, "5.0")?;
        assert!(!base.exists());
        p.rosetta(true, "5.1")?;
        let path = base.join("containers/containers.conf.d/flyenv-podman.conf");
        assert!(fs::read_to_string(&path)?.ends_with("rosetta = true\n"));
        assert_eq!(p.env["CONTAINERS_CONF_OVERRIDE"], path.to_str().unwrap());
        fs::write(&path, "# external")?;
        assert!(p.rosetta(false, "6.0").is_err());
        assert_eq!(fs::read_to_string(path)?, "# external");
        Ok(())
    }
}
