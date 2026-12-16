//! Compose preview is pure. Only the save path can materialize the original
//! sibling flyenv-docker-compose/ tree, and it publishes the YAML last.
use super::*;
use rustix::fs::{
    AtFlags, Dir, FileType, Mode, OFlags, RenameFlags, mkdirat, open, openat, renameat_with,
    statat, unlinkat,
};
use serde_yaml_ng::Value;
use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs::File,
    io::{self, Write},
    os::unix::fs::MetadataExt,
    path::Component,
    sync::OnceLock,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildRequest {
    pub name: String,
    pub dir: String,
    pub flag: String,
    pub comment: String,
    pub mirror: String,
    pub json: String,
    pub files: Vec<BuildFile>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildFile {
    pub kind: String,
    pub path: String,
    pub content: String,
}

fn malformed() -> Error {
    // A serde diagnostic may contain a password or command from a service.
    Error::new("compose", "Invalid Compose document")
}

fn encode(json: &str, saving: bool) -> Result<String> {
    // Deserialize JSON directly to a YAML mapping to retain the form's order.
    let doc: Value = serde_json::from_str(json).map_err(|_| malformed())?;
    let mut keys = doc.as_mapping().ok_or_else(malformed)?.keys();
    if keys.any(|key| !matches!(key.as_str(), Some("services" | "networks")))
        || doc.get("networks").is_some_and(|n| !n.is_mapping())
    {
        return Err(malformed());
    }
    let services = doc
        .get("services")
        .and_then(Value::as_mapping)
        .filter(|m| !m.is_empty())
        .ok_or_else(malformed)?;
    for (name, service) in services {
        let image = service
            .get("image")
            .and_then(Value::as_str)
            .ok_or_else(malformed)?;
        let name = name.as_str().ok_or_else(malformed)?;
        if saving && (name.trim().is_empty() || image.trim().is_empty()) {
            return Err(malformed());
        }
        for key in ["ports", "volumes"] {
            if service.get(key).is_some_and(|v| !v.is_sequence()) {
                return Err(malformed());
            }
        }
        if service.get("environment").is_some_and(|v| !v.is_mapping()) {
            return Err(malformed());
        }
    }
    serde_yaml_ng::to_string(&doc).map_err(|_| malformed())
}

pub(super) fn preview(json: &str) -> Result<String> {
    encode(json, false)
}

const FOLDER: &str = "flyenv-docker-compose";
const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW_ANY);
fn bad_path() -> Error {
    Error::new("path", "Invalid Compose output path")
}

impl BuildFile {
    fn data(&self) -> Result<Option<&str>> {
        if self.kind != "write" && !self.content.is_empty() {
            return Err(bad_path());
        }
        match (self.kind.as_str(), self.path.as_str()) {
            (
                "mkdir",
                "apache/conf" | "nginx/conf" | "caddy/config" | "go/cache" | "python/pip_cache"
                | "ruby/gems_bundle" | "rust/cargo_home" | "consul/data" | "elasticsearch/data"
                | "etcd/data" | "mariadb/data" | "meilisearch/data" | "mongodb/data" | "mysql/data"
                | "postgresql/data" | "rabbitmq/data" | "redis/data",
            ) => Ok(None),
            ("apache", "apache/conf/httpd.conf") => Ok(Some(include_str!("docker-apache.conf"))),
            ("nginx", "nginx/conf/nginx.conf") => Ok(Some(include_str!("docker-nginx.conf"))),
            (
                "write",
                "apache/conf/vhost.conf" | "nginx/conf/vhost.conf" | "caddy/config/Caddyfile",
            ) if !self.content.is_empty() && !self.content.contains('\0') => {
                Ok(Some(&self.content))
            }
            _ => Err(bad_path()),
        }
    }
}

// The root is an already opened, user-selected directory. Every subsequent
// component comes from the whitelist and is opened relative to its parent.
fn walk(root: &File, path: &Path, create: bool) -> io::Result<Option<File>> {
    let mut dir = root.try_clone()?;
    for part in path {
        dir = match openat(&dir, part, DIRECTORY, Mode::empty()) {
            Err(rustix::io::Errno::NOENT) if !create => return Ok(None),
            Err(rustix::io::Errno::NOENT) => {
                mkdirat(&dir, part, Mode::RWXU)?;
                openat(&dir, part, DIRECTORY, Mode::empty())?
            }
            other => other?,
        }
        .into();
    }
    Ok(Some(dir))
}

struct Output<'a> {
    path: PathBuf,
    content: Option<&'a str>,
    existing: Option<[u8; 32]>,
}

impl Output<'_> {
    fn parent(&self, root: &File, create: bool) -> Result<Option<File>> {
        let dir = if self.content.is_some() {
            self.path.parent().ok_or_else(bad_path)?
        } else {
            &self.path
        };
        Ok(walk(root, dir, create)?)
    }
    fn check(&mut self, root: &File) -> Result<()> {
        self.existing = None;
        if let Some(dir) = self.parent(root, false)?
            && self.content.is_some()
        {
            self.existing = revision(&dir, self.path.file_name().ok_or_else(bad_path)?)?;
        }
        Ok(())
    }
    // A false result asks the caller to refresh the entire conflict list.
    fn publish(&self, root: &File) -> Result<bool> {
        let dir = self.parent(root, true)?.ok_or_else(bad_path)?;
        let Some(content) = self.content else {
            return Ok(true);
        };
        let name = self.path.file_name().ok_or_else(bad_path)?;
        let scratch = format!(".flyenv-compose-{}", uuid::Uuid::new_v4());
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW;
        let mut file = File::from(
            openat(&dir, scratch.as_str(), flags, Mode::RUSR | Mode::WUSR)
                .map_err(io::Error::from)?,
        );
        let result = (|| -> Result<bool> {
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
            // Recheck after staging, using the same parent FD as the rename.
            if revision(&dir, name)? != self.existing {
                return Ok(false);
            }
            let flags = if self.existing.is_some() {
                RenameFlags::empty()
            } else {
                RenameFlags::NOREPLACE
            };
            match renameat_with(&dir, scratch.as_str(), &dir, name, flags) {
                Ok(()) => Ok(true),
                Err(rustix::io::Errno::EXIST) => Ok(false),
                Err(e) => Err(io::Error::from(e).into()),
            }
        })();
        if !matches!(result, Ok(true)) {
            let _ = unlinkat(&dir, scratch.as_str(), AtFlags::empty());
        }
        result
    }
}

// Never follow a changed link or read a FIFO/device as a configuration.
fn revision(dir: &File, name: &OsStr) -> Result<Option<[u8; 32]>> {
    let stat = match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat)
            if stat.st_nlink == 1
                && FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile =>
        {
            stat
        }
        Ok(_) => return Err(bad_path()),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(e) => return Err(io::Error::from(e).into()),
    };
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let mut file = File::from(openat(dir, name, flags, Mode::empty()).map_err(io::Error::from)?);
    let meta = file.metadata()?;
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.ino() != stat.st_ino
        || meta.dev() != stat.st_dev as u64
    {
        return Err(bad_path());
    }
    let mut hash = Sha256::new();
    hash.update(meta.dev().to_le_bytes());
    hash.update(meta.ino().to_le_bytes());
    hash.update(meta.ctime().to_le_bytes());
    hash.update(meta.ctime_nsec().to_le_bytes());
    io::copy(&mut file, &mut hash)?;
    Ok(Some(hash.finalize().into()))
}

struct Review {
    token: String,
    paths: Vec<String>,
}

impl Review {
    fn prompt(self) -> Error {
        Error::new(
            "overwrite",
            std::iter::once(self.token)
                .chain(self.paths)
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}

// Bind the confirmation to this app instance, destination, exact proposed
// bytes (including bundled templates), and the full set of file revisions.
fn review(root: &File, parent: &Path, outputs: &mut [Output<'_>]) -> Result<Review> {
    static SESSION: OnceLock<uuid::Uuid> = OnceLock::new();
    let mut hash = Sha256::new();
    hash.update(SESSION.get_or_init(uuid::Uuid::new_v4).as_bytes());
    let meta = root.metadata()?;
    hash.update(meta.dev().to_le_bytes());
    hash.update(meta.ino().to_le_bytes());
    let mut paths = Vec::new();
    for entry in outputs {
        entry.check(root)?;
        let path = parent.join(&entry.path);
        hash.update(Sha256::digest(path.as_os_str().as_encoded_bytes()));
        hash.update([
            entry.content.is_some() as u8,
            entry.existing.is_some() as u8,
        ]);
        if let Some(bytes) = entry.content {
            hash.update(Sha256::digest(bytes.as_bytes()));
        }
        if let Some(revision) = entry.existing {
            hash.update(revision);
            paths.push(path.display().to_string());
        }
    }
    Ok(Review {
        token: format!("{:x}", hash.finalize()),
        paths,
    })
}

impl Profile {
    fn compose_root(&self, path: &Path) -> Result<File> {
        if !path.is_absolute()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
            || self.fixture && !path.starts_with(&self.home)
        {
            return Err(bad_path());
        }
        Ok(File::from(
            open(path, DIRECTORY, Mode::empty()).map_err(io::Error::from)?,
        ))
    }
    pub fn subdirs(&self, root: &str) -> Result<Vec<String>> {
        if root.is_empty() {
            return Ok(vec![]);
        }
        let dir = match self.compose_root(Path::new(root)) {
            Err(e) if e.code == "missing" => return Ok(vec![]),
            other => other?,
        };
        let mut names = Vec::new();
        for item in Dir::read_from(&dir).map_err(io::Error::from)? {
            let item = item.map_err(io::Error::from)?;
            let Ok(name) = item.file_name().to_str() else {
                continue;
            };
            if !matches!(name, "." | "..") && item.file_type() == FileType::Directory {
                names.push(name.to_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn build(&self, r: &BuildRequest, token: &str) -> Result<()> {
        self.save_compose(&r.dir, &r.json, &r.files, token)
    }
    pub fn write_compose(&self, dir: &str, json: &str, token: &str) -> Result<()> {
        self.save_compose(dir, json, &[], token)
    }
    fn save_compose(&self, dir: &str, json: &str, files: &[BuildFile], token: &str) -> Result<()> {
        let yaml = encode(json, true)?;
        let path = Path::new(dir);
        let name = path.file_name().ok_or_else(bad_path)?;
        if dir.contains(['\0', '\r', '\n'])
            || path.components().collect::<PathBuf>().as_os_str() != path.as_os_str()
            || !matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("yml" | "yaml")
            )
        {
            return Err(bad_path());
        }
        let parent = path.parent().ok_or_else(bad_path)?;
        let root = self.compose_root(parent)?;
        let mut seen = HashSet::new();
        let mut outputs = Vec::new();
        for f in files {
            if !seen.insert(&f.path) {
                return Err(bad_path());
            }
            outputs.push(Output {
                path: Path::new(FOLDER).join(&f.path),
                content: f.data()?,
                existing: None,
            });
        }
        outputs.push(Output {
            path: name.into(),
            content: Some(&yaml),
            existing: None,
        });
        // Preflight every path before creating even an empty data directory.
        let approval = review(&root, parent, &mut outputs)?;
        if (!approval.paths.is_empty() || !token.is_empty()) && approval.token != token {
            return Err(approval.prompt());
        }
        for output in &outputs {
            if !output.publish(&root)? {
                return Err(review(&root, parent, &mut outputs)?.prompt());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    const JSON: &str = r#"{"services":{"nginx":{"image":"nginx:latest","ports":["8080:80"],"environment":{"PORT":"8080"}}},"networks":{"flyenv-network":{"driver":"bridge"}}}"#;
    fn request(home: &Path) -> BuildRequest {
        BuildRequest {
            name: "demo".into(),
            flag: "demo".into(),
            dir: home.join("compose.yaml").display().to_string(),
            comment: String::new(),
            mirror: String::new(),
            json: JSON.into(),
            files: vec![
                BuildFile {
                    kind: "mkdir".into(),
                    path: "nginx/conf".into(),
                    content: String::new(),
                },
                BuildFile {
                    kind: "nginx".into(),
                    path: "nginx/conf/nginx.conf".into(),
                    content: String::new(),
                },
                BuildFile {
                    kind: "write".into(),
                    path: "nginx/conf/vhost.conf".into(),
                    content: "server {}\n".into(),
                },
            ],
        }
    }

    #[test]
    fn original_order_strings_and_validation() -> Result<()> {
        let yaml = preview(JSON)?;
        assert!(yaml.starts_with("services:\n  nginx:"));
        let parsed: Value = serde_yaml_ng::from_str(&yaml).map_err(|_| malformed())?;
        assert_eq!(
            parsed["services"]["nginx"]["environment"]["PORT"].as_str(),
            Some("8080")
        );
        for json in [
            "",
            "{}",
            "{\"services\":{}}",
            r#"{"services":{"app":{"image":"image","ports":1}}}"#,
            r#"{"services":{"a":{"environment":{"PRIVATE":"sensitive"}}}}"#,
        ] {
            assert!(!preview(json).unwrap_err().message.contains("sensitive"));
        }
        assert!(preview(r#"{"services":{"":{"image":""}}}"#).is_ok());
        Ok(())
    }

    #[test]
    fn preflight_before_creation_and_confirm_only_on_overwrite() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        let p = Profile::fixture(home.clone())?;
        let r = request(&home);
        fs::write(&r.dir, "original")?;
        let prompt = p.build(&r, "").unwrap_err();
        assert_eq!(prompt.code, "overwrite");
        assert!(!home.join(FOLDER).exists());
        assert_eq!(fs::read_to_string(&r.dir)?, "original");
        p.build(&r, prompt.message.lines().next().unwrap())?;
        let conf = home.join(FOLDER).join("nginx/conf");
        assert_eq!(
            fs::read_to_string(conf.join("nginx.conf"))?,
            include_str!("docker-nginx.conf")
        );
        assert_eq!(fs::read_to_string(conf.join("vhost.conf"))?, "server {}\n");
        assert_eq!(fs::read_to_string(&r.dir)?, preview(JSON)?);
        fs::remove_file(&r.dir)?;
        assert_eq!(p.build(&r, "").unwrap_err().code, "overwrite");
        assert!(!Path::new(&r.dir).exists());
        p.write_compose(&r.dir, JSON, "")?;
        assert_eq!(
            p.write_compose(&r.dir, JSON, "").unwrap_err().code,
            "overwrite"
        );
        Ok(())
    }

    fn token(error: Error) -> String {
        assert_eq!(error.code, "overwrite");
        let token = error.message.lines().next().unwrap();
        assert!(token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()));
        token.to_owned()
    }

    #[test]
    fn changed_or_new_conflicts_need_fresh_confirmation() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        let p = Profile::fixture(home.clone())?;
        let r = request(&home);
        fs::write(&r.dir, "before")?;
        let first = token(p.build(&r, "").unwrap_err());
        fs::write(&r.dir, "edited")?;
        let second = token(p.build(&r, &first).unwrap_err());
        assert_ne!(first, second);
        assert_eq!(fs::read_to_string(&r.dir)?, "edited");
        assert!(!home.join(FOLDER).exists());

        let dir = home.join(FOLDER).join("nginx/conf");
        fs::create_dir_all(&dir)?;
        let nginx = dir.join("nginx.conf");
        fs::write(&nginx, "external")?;
        let prompt = p.build(&r, &second).unwrap_err();
        assert_eq!(
            prompt.message.lines().skip(1).collect::<Vec<_>>(),
            [nginx.to_str().unwrap(), r.dir.as_str()]
        );
        let third = token(prompt);
        assert_ne!(second, third);
        assert_eq!(fs::read_to_string(&nginx)?, "external");
        assert_eq!(fs::read_to_string(&r.dir)?, "edited");
        assert!(!dir.join("vhost.conf").exists());

        // Same bytes but a different inode, followed by a disappearing conflict.
        fs::write(dir.join("replacement"), "external")?;
        fs::rename(dir.join("replacement"), &nginx)?;
        let fourth = token(p.build(&r, &third).unwrap_err());
        assert_ne!(third, fourth);
        fs::remove_file(&nginx)?;
        let current = token(p.build(&r, &fourth).unwrap_err());
        p.build(&r, &current)?;
        assert_eq!(fs::read_to_string(&r.dir)?, preview(JSON)?);
        Ok(())
    }

    #[test]
    fn approval_binds_proposed_bytes_and_paths() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        let p = Profile::fixture(home.clone())?;
        let mut r = request(&home);
        fs::write(&r.dir, "existing")?;
        let first = token(p.build(&r, "").unwrap_err());
        r.files[2].content.push_str("# changed");
        let second = token(p.build(&r, &first).unwrap_err());
        assert_ne!(first, second);
        assert!(!home.join(FOLDER).exists());
        let single = token(p.write_compose(&r.dir, JSON, "").unwrap_err());
        let new_json = JSON.replace("latest", "stable");
        assert_ne!(
            single,
            token(p.write_compose(&r.dir, &new_json, &single).unwrap_err())
        );
        let moved = home.join("other.yml");
        fs::rename(&r.dir, &moved)?;
        assert_ne!(
            single,
            token(
                p.write_compose(moved.to_str().unwrap(), JSON, &single)
                    .unwrap_err()
            )
        );
        assert_eq!(fs::read_to_string(moved)?, "existing");
        Ok(())
    }

    #[test]
    fn revision_is_checked_again_when_publishing() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let home = tmp.path().canonicalize()?;
        let root = File::open(&home)?;
        let target = home.join("compose.yml");
        fs::write(&target, "old")?;
        let mut output = Output {
            path: "compose.yml".into(),
            content: Some("generated"),
            existing: None,
        };
        output.check(&root)?;
        fs::write(&target, "external")?;
        assert!(!output.publish(&root)?);
        assert_eq!(fs::read_to_string(&target)?, "external");
        assert_eq!(fs::read_dir(&home)?.count(), 1);
        Ok(())
    }

    #[test]
    fn no_symlink_escape_or_arbitrary_file_intent() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let home = root.join("home");
        fs::create_dir(&home)?;
        let p = Profile::fixture(home.clone())?;
        let mut r = request(&home);
        for outside in [
            root.join("outside.yml"),
            home.join("../outside.yml"),
            home.join("outside.conf"),
        ] {
            assert!(
                p.write_compose(&outside.display().to_string(), JSON, "")
                    .is_err()
            );
        }
        symlink(&root, home.join(FOLDER))?;
        assert!(p.build(&r, "").is_err());
        assert!(!root.join("nginx").exists());
        assert!(p.subdirs(&home.join(FOLDER).display().to_string()).is_err());
        fs::remove_file(home.join(FOLDER))?;
        symlink(root.join("outside.yml"), &r.dir)?;
        assert!(p.write_compose(&r.dir, JSON, "").is_err());
        assert!(!root.join("outside.yml").exists());
        fs::remove_file(&r.dir)?;
        for path in [
            "../other",
            "nginx/conf/nginx.conf",
            "/tmp/docker",
            "apache/conf/httpd.conf",
        ] {
            r.files[2].path = path.into();
            assert!(p.build(&r, "").is_err());
        }
        assert!(!home.join(FOLDER).exists());
        fs::create_dir(home.join(".hidden"))?;
        fs::create_dir(home.join("public"))?;
        fs::write(home.join("index.php"), "")?;
        symlink(root.clone(), home.join("link"))?;
        assert_eq!(
            p.subdirs(&home.display().to_string())?,
            [".hidden", "public"]
        );
        Ok(())
    }
}
