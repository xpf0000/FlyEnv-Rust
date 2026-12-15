//! The PTY may write only scratch files. Each site commits its own verified
//! pair after the terminal ends, including sites completed before cancellation.
use flyenv_core::files::{SiteCredentials, checked_private_file};
use flyenv_shared::{Error, Result};
use rustix::fs::{
    AtFlags, FileType, Mode, OFlags, RenameFlags, Stat, fstat, mkdirat, open, openat,
    renameat_with, statat, unlinkat,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Component, Path, PathBuf},
    process::Command,
    time::Duration,
};
use tempfile::TempDir;

pub(super) struct Target {
    pub id: String,
    pub domains: Vec<String>,
    pub cert: PathBuf,
    pub key: PathBuf,
}

#[derive(Serialize, Clone)]
pub(super) struct Outcome {
    pub id: String,
    pub cert: PathBuf,
    pub key: PathBuf,
    pub ok: bool,
    pub error: Option<String>,
    #[serde(skip)]
    published: Option<Box<[Stat; 2]>>,
}

impl Outcome {
    pub(super) fn failed(id: String, error: &str) -> Self {
        Self {
            id,
            cert: PathBuf::new(),
            key: PathBuf::new(),
            ok: false,
            error: Some(error.into()),
            published: None,
        }
    }

    pub(super) fn check_published(&self) -> Result<()> {
        let changed = || {
            Error::new(
                "conflict",
                "Signed certificate or key changed before confirmation",
            )
        };
        let pair = self.published.as_deref().ok_or_else(changed)?;
        for (path, original) in [&self.cert, &self.key].into_iter().zip(pair) {
            let parent = path.parent().ok_or_else(changed)?;
            let dir = File::from(open(parent, DIRECTORY, Mode::empty()).map_err(io::Error::from)?);
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(changed)?;
            let current = snapshot(&dir, name)?.ok_or_else(changed)?;
            if !same_revision(original, &current) {
                return Err(changed());
            }
        }
        Ok(())
    }
}

pub(super) struct Batch(Vec<(Target, Result<Job>)>);

struct Job {
    work: TempDir,
    command: String,
    cert: Output,
    key: Output,
}

fn argument(s: &str) -> Result<String> {
    if s.is_empty() || s.contains(['\r', '\n', '\0']) {
        return Err(Error::new("argument", "Invalid mkcert argument"));
    }
    Ok(format!("'{}'", s.replace('\'', "'\\''")))
}

fn path_text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| Error::new("path", "Expected a UTF-8 path"))
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

pub(super) fn prepare(bin: &Path, targets: Vec<Target>) -> Batch {
    let mut counts = BTreeMap::new();
    for row in &targets {
        for file in [&row.cert, &row.key] {
            *counts.entry(path_key(file)).or_insert(0usize) += 1;
        }
    }
    Batch(
        targets
            .into_iter()
            .map(|target| {
                let job = if [&target.cert, &target.key]
                    .iter()
                    .any(|p| counts[&path_key(p)] != 1)
                {
                    Err(Error::new(
                        "conflict",
                        "Multiple certificate outputs use the same path",
                    ))
                } else {
                    Job::prepare(bin, &target)
                };
                (target, job)
            })
            .collect(),
    )
}

impl Batch {
    pub(super) fn script(&self) -> String {
        self.0
            .iter()
            .filter_map(|(_, job)| job.as_ref().ok().map(|j| j.command.as_str()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(super) fn finish(self, terminal_error: Option<&str>) -> Vec<Outcome> {
        self.0
            .into_iter()
            .map(|(row, job)| {
                let result = job.and_then(|job| job.finish(terminal_error));
                Outcome {
                    id: row.id,
                    cert: row.cert,
                    key: row.key,
                    ok: result.is_ok(),
                    published: result.as_ref().ok().map(|identity| Box::new(*identity)),
                    error: result.err().map(|e| e.to_string()),
                }
            })
            .collect()
    }
}

impl Job {
    fn prepare(bin: &Path, row: &Target) -> Result<Self> {
        if !bin.is_absolute() || row.domains.is_empty() {
            return Err(Error::new("argument", "Missing mkcert path or domain"));
        }
        let work = tempfile::Builder::new()
            .prefix("flyenv-mkcert-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()?;
        let root = work.path().canonicalize()?;
        let command = format!(
            "if {} -cert-file {} -key-file {} -- {}; then printf ok > {}; fi",
            argument(path_text(bin)?)?,
            argument(path_text(&root.join("cert"))?)?,
            argument(path_text(&root.join("key"))?)?,
            row.domains
                .iter()
                .map(|s| argument(s))
                .collect::<Result<Vec<_>>>()?
                .join(" "),
            argument(path_text(&root.join("ready"))?)?,
        );
        let cert = Output::prepare(&row.cert)?;
        let key = Output::prepare(&row.key)?;
        cert.validate_existing(&root, Credential::Certificate)?;
        key.validate_existing(&root, Credential::Key)?;
        Ok(Self {
            work,
            command,
            cert,
            key,
        })
    }

    fn finish(self, terminal_error: Option<&str>) -> Result<[Stat; 2]> {
        let root = self.work.path().canonicalize()?;
        let ready = root.join("ready");
        if !checked_private_file(&ready, &root).is_ok_and(|file| {
            file.metadata().is_ok_and(|m| m.len() == 2) && fs::read(file).is_ok_and(|v| v == b"ok")
        }) {
            return Err(Error::new(
                "terminal",
                terminal_error
                    .filter(|e| !e.is_empty())
                    .unwrap_or("mkcert did not finish successfully"),
            ));
        }
        let cert = checked_private_file(&root.join("cert"), &root)?;
        let key = checked_private_file(&root.join("key"), &root)?;
        let data = SiteCredentials::read(&root, &cert, &key, "mkcert")?;
        self.commit(&data)
    }

    fn commit(&self, data: &SiteCredentials) -> Result<[Stat; 2]> {
        let token = path_text(self.work.path())?
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let first = self.cert.publish(&format!(".{token}.crt"), &data.chain)?;
        let second = match self.key.publish(&format!(".{token}.key"), &data.key) {
            Ok(installed) => installed,
            Err(error) => return Err(first.rollback(error)),
        };
        let identity = first
            .identity()
            .and_then(|a| second.identity().map(|b| [a, b]));
        match identity {
            Ok(pair) => {
                first.discard_backup();
                second.discard_backup();
                Ok(pair)
            }
            Err(error) => Err(first.rollback(second.rollback(error))),
        }
    }
}

const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOFOLLOW_ANY);

// Walk from / so a missing parent cannot be created through an intermediate link.
fn directory(path: &Path) -> io::Result<File> {
    let mut dir = open("/", DIRECTORY, Mode::empty())?;
    for part in path.components() {
        let name = match part {
            Component::RootDir => continue,
            Component::Normal(name) => name,
            _ => return Err(io::Error::other("Choose an absolute certificate path")),
        };
        dir = match openat(&dir, name, DIRECTORY, Mode::empty()) {
            Err(rustix::io::Errno::NOENT) => {
                mkdirat(&dir, name, Mode::RWXU)?;
                openat(&dir, name, DIRECTORY, Mode::empty())?
            }
            other => other?,
        };
    }
    Ok(File::from(dir))
}

fn snapshot(dir: &File, name: &str) -> Result<Option<Stat>> {
    match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat)
            if stat.st_nlink == 1
                && FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile =>
        {
            Ok(Some(stat))
        }
        Ok(_) => Err(Error::new(
            "ownership",
            "Expected a single-link regular certificate file",
        )),
        Err(rustix::io::Errno::NOENT) => Ok(None),
        Err(e) => Err(io::Error::from(e).into()),
    }
}

fn same_file(a: &Stat, b: &Stat) -> bool {
    a.st_dev == b.st_dev
        && a.st_ino == b.st_ino
        && a.st_size == b.st_size
        && a.st_mtime == b.st_mtime
        && a.st_mtime_nsec == b.st_mtime_nsec
}

fn same_revision(a: &Stat, b: &Stat) -> bool {
    same_file(a, b) && (a.st_ctime, a.st_ctime_nsec) == (b.st_ctime, b.st_ctime_nsec)
}

fn reserved(path: &Path, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let stem = lower
        .split('.')
        .next()
        .unwrap_or_default()
        .replace(['-', '_'], "");
    lower.starts_with('.')
        || lower.contains(".old-")
        || lower.contains(".new-")
        || lower.contains(".ready-")
        || matches!(
            stem.as_str(),
            "ca" | "cakey"
                | "rootca"
                | "rootcakey"
                | "flyenvrootca"
                | "flyenvrootcakey"
                | "id_rsa"
                | "idrsa"
                | "ided25519"
                | "idecdsa"
                | "authorizedkeys"
                | "knownhosts"
        )
        || path.components().any(|part| {
            matches!(
                part.as_os_str()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .as_str(),
                ".ssh" | ".gnupg" | ".git"
            )
        })
}

enum Credential {
    Certificate,
    Key,
}

struct Output {
    parent: PathBuf,
    name: String,
    dir: File,
    previous: Option<Stat>,
}

impl Output {
    fn prepare(path: &Path) -> Result<Self> {
        let _ = argument(path_text(path)?)?;
        if !path.is_absolute()
            || path.as_os_str() != path.components().collect::<PathBuf>().as_os_str()
        {
            return Err(Error::new(
                "path",
                "Choose a normalized absolute output path",
            ));
        }
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing output directory"))?;
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or_else(|| Error::new("path", "Missing filename"))?;
        if reserved(path, name) {
            return Err(Error::new("ownership", "Protected certificate destination"));
        }
        let dir = directory(parent)?;
        let previous = snapshot(&dir, name)?;
        Ok(Self {
            parent: parent.to_owned(),
            name: name.to_owned(),
            dir,
            previous,
        })
    }

    // Validate a private snapshot, never give OpenSSL a mutable destination path.
    fn validate_existing(&self, work: &Path, kind: Credential) -> Result<()> {
        let private = matches!(kind, Credential::Key);
        let Some(expected) = &self.previous else {
            return Ok(());
        };
        let invalid = || {
            Error::new(
                "ownership",
                format!(
                    "Refusing to replace unrelated credentials or data at {}",
                    self.parent.join(&self.name).display()
                ),
            )
        };
        let file = File::from(
            openat(
                &self.dir,
                &self.name,
                OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .map_err(io::Error::from)?,
        );
        if !same_revision(expected, &fstat(&file).map_err(io::Error::from)?) {
            return Err(invalid());
        }
        let mut data = Vec::new();
        file.take(1024 * 1024 + 1).read_to_end(&mut data)?;
        if data.len() > 1024 * 1024 {
            return Err(invalid());
        }
        let text = std::str::from_utf8(&data).map_err(|_| invalid())?.trim();
        let types: &[&str] = if private {
            &["PRIVATE KEY", "RSA PRIVATE KEY", "EC PRIVATE KEY"]
        } else {
            &["CERTIFICATE"]
        };
        if !types.iter().any(|label| {
            text.starts_with(&format!("-----BEGIN {label}-----"))
                && text.ends_with(&format!("-----END {label}-----"))
        }) || text.matches("-----BEGIN ").count() != 1
            || text.matches("-----END ").count() != 1
        {
            return Err(invalid());
        }
        let mut temp = tempfile::NamedTempFile::new_in(work)?;
        temp.write_all(&data)?;
        let mut command = Command::new("/usr/bin/openssl");
        command.env_clear().env("LC_ALL", "C");
        if private {
            command.args(["pkey", "-passin", "pass:", "-pubout"]);
        } else {
            command.args(["x509", "-text", "-noout"]);
        }
        command.arg("-in").arg(temp.path());
        let result = flyenv_platform::command::isolated_output(
            &mut command,
            Duration::from_secs(4),
            || Ok(()),
        )?;
        if !result.status.success()
            || (!private && String::from_utf8_lossy(&result.stdout).contains("CA:TRUE"))
        {
            return Err(invalid());
        }
        self.check()
    }

    fn check(&self) -> Result<()> {
        let current = open(&self.parent, DIRECTORY, Mode::empty()).map_err(io::Error::from)?;
        let a = fstat(current).map_err(io::Error::from)?;
        let b = fstat(&self.dir).map_err(io::Error::from)?;
        let unchanged = match (&self.previous, snapshot(&self.dir, &self.name)?) {
            (None, None) => true,
            (Some(old), Some(now)) => same_revision(old, &now),
            _ => false,
        };
        if !unchanged || (a.st_dev, a.st_ino) != (b.st_dev, b.st_ino) {
            return Err(Error::new(
                "conflict",
                self.parent.join(&self.name).display(),
            ));
        }
        Ok(())
    }

    fn publish(&self, scratch: &str, bytes: &[u8]) -> Result<Installed<'_>> {
        self.check()?;
        let dir = &self.dir;
        let mut file = File::from(
            openat(
                dir,
                scratch,
                OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::RUSR | Mode::WUSR,
            )
            .map_err(io::Error::from)?,
        );
        let mut write = || -> Result<Stat> {
            file.write_all(bytes)?;
            file.sync_all()?;
            self.check()?;
            let new = fstat(&file).map_err(io::Error::from)?;
            if !matches!(snapshot(dir, scratch)?, Some(entry) if same_file(&entry, &new)) {
                return Err(Error::new("conflict", "Certificate staging file changed"));
            }
            let flags = if self.previous.is_some() {
                RenameFlags::EXCHANGE
            } else {
                RenameFlags::NOREPLACE
            };
            renameat_with(dir, scratch, dir, &self.name, flags).map_err(io::Error::from)?;
            Ok(new)
        };
        let installed = match write() {
            Ok(new) => Installed {
                output: self,
                new,
                scratch: scratch.to_owned(),
            },
            Err(error) => {
                if let Ok(expected) = fstat(&file)
                    && matches!(snapshot(dir, scratch), Ok(Some(file)) if same_file(&file, &expected))
                {
                    let _ = unlinkat(dir, scratch, AtFlags::empty());
                }
                return Err(error);
            }
        };
        // EXCHANGE leaves the original under the temporary name. Confirm that
        // the entry actually displaced was the one inspected before the PTY ran.
        if let Some(old) = &self.previous
            && !matches!(snapshot(dir, scratch), Ok(Some(moved)) if same_file(old, &moved))
        {
            return Err(installed.rollback(Error::new(
                "conflict",
                "Certificate changed during publication",
            )));
        }
        Ok(installed)
    }
}

struct Installed<'a> {
    output: &'a Output,
    new: Stat,
    scratch: String,
}

impl Installed<'_> {
    fn identity(&self) -> Result<Stat> {
        snapshot(&self.output.dir, &self.output.name)?
            .filter(|v| same_file(&self.new, v))
            .ok_or_else(|| Error::new("conflict", "Published credentials changed"))
    }

    fn rollback(self, error: Error) -> Error {
        let out = self.output;
        let restore = || -> Result<()> {
            if !matches!(snapshot(&out.dir, &out.name)?, Some(file) if same_file(&self.new, &file))
            {
                return Err(Error::new(
                    "conflict",
                    "Published file changed before rollback",
                ));
            }
            if out.previous.is_some() {
                renameat_with(
                    &out.dir,
                    &self.scratch,
                    &out.dir,
                    &out.name,
                    RenameFlags::EXCHANGE,
                )
                .map_err(io::Error::from)?;
                unlinkat(&out.dir, &self.scratch, AtFlags::empty()).map_err(io::Error::from)?;
            } else {
                unlinkat(&out.dir, &out.name, AtFlags::empty()).map_err(io::Error::from)?;
            }
            Ok(())
        };
        match restore() {
            Ok(()) => error,
            Err(e) => Error::new(
                "rollback",
                format!(
                    "{error}; {e}; check {}",
                    out.parent.join(&self.scratch).display()
                ),
            ),
        }
    }

    fn discard_backup(self) {
        let out = self.output;
        if let Some(old) = &out.previous
            && matches!(snapshot(&out.dir, &self.scratch), Ok(Some(file)) if same_file(old, &file))
            && let Err(error) = unlinkat(&out.dir, &self.scratch, AtFlags::empty())
        {
            eprintln!("mkcert backup cleanup: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn target(root: &Path, name: &str) -> Target {
        Target {
            id: name.into(),
            domains: vec![name.into()],
            cert: root.join(name).join("site.crt"),
            key: root.join(name).join("site.key"),
        }
    }

    const BIN: &str = "/example/mkcert's test";

    #[test]
    fn duplicates_invalid_inputs_and_cancel_are_per_site() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let mut same = target(&root, "identical");
        same.key = same.cert.clone();
        let mut bad = target(&root, "invalid");
        bad.domains.push("test\nexit".into());
        let items = vec![
            target(&root, "First"),
            target(&root, "first"),
            same,
            bad,
            target(&root, "*.test"),
        ];
        let batch = prepare(Path::new(BIN), items);
        let script = batch.script();
        assert!(script.starts_with("if '/example/mkcert'\\''s test' -cert-file "));
        assert!(script.contains(" -- '*.test'; then printf ok > "));
        assert_eq!(script.lines().count(), 1);
        let scratch = batch.0[4].1.as_ref().unwrap().work.path().to_owned();
        let results = batch.finish(Some("cancelled"));
        assert!(results.iter().all(|o| !o.ok));
        assert!(
            results
                .iter()
                .take(3)
                .all(|o| o.error.as_ref().unwrap().contains("same path"))
        );
        assert!(results[3].error.as_ref().unwrap().contains("argument"));
        assert!(results[4].error.as_ref().unwrap().contains("cancelled"));
        assert!(!scratch.exists());
    }

    #[test]
    fn key_changed_during_signing_restores_old_cert_or_removes_new_one() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let pair = SiteCredentials {
            chain: b"new cert".to_vec(),
            key: b"new key".to_vec(),
        };
        for existing in [false, true] {
            let row = target(&root, if existing { "previous" } else { "empty" });
            if existing {
                fs::create_dir(row.cert.parent().unwrap()).unwrap();
                fs::write(&row.cert, "old cert").unwrap();
                fs::write(&row.key, "old key").unwrap();
            }
            // Test the publication transaction independently of the PEM parser.
            let transaction = || Job {
                work: tempfile::tempdir().unwrap(),
                command: String::new(),
                cert: Output::prepare(&row.cert).unwrap(),
                key: Output::prepare(&row.key).unwrap(),
            };
            let job = transaction();
            fs::write(&row.key, "other writer").unwrap();
            assert!(job.commit(&pair).is_err());
            assert_eq!(fs::read_to_string(&row.key).unwrap(), "other writer");
            if existing {
                assert_eq!(fs::read_to_string(&row.cert).unwrap(), "old cert");
            } else {
                assert!(!row.cert.exists());
            }
            transaction().commit(&pair).unwrap();
            assert_eq!(fs::read(&row.key).unwrap(), pair.key);
            assert_eq!(fs::read(&row.cert).unwrap(), pair.chain);
            assert_eq!(fs::read_dir(row.cert.parent().unwrap()).unwrap().count(), 2);
        }
    }

    #[test]
    fn reserved_names_and_non_credentials_are_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for name in [
            "rootCA.pem",
            "ROOTCA-key.pem",
            "FlyEnv-Root-CA.crt",
            ".zshrc",
            "id_rsa",
            "cert.old-x",
        ] {
            assert!(Output::prepare(&root.join(name)).is_err());
        }
        let row = target(&root, "site");
        fs::create_dir(root.join("site")).unwrap();
        for path in [&row.cert, &row.key] {
            fs::write(path, "keep me").unwrap();
            assert!(Job::prepare(Path::new(BIN), &row).is_err());
            assert_eq!(fs::read(path).unwrap(), b"keep me");
            fs::remove_file(path).unwrap();
        }
        let missing = Outcome::failed("gone".into(), "missing");
        assert!(missing.check_published().is_err());
        assert!(missing.cert.as_os_str().is_empty());
        assert!(
            !serde_json::to_value(missing)
                .unwrap()
                .as_object()
                .unwrap()
                .contains_key("published")
        );
    }

    #[test]
    fn signing_never_follows_output_links_or_parent_replacements() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let row = target(&root, "site");
        let job = Job::prepare(Path::new(BIN), &row).unwrap();
        let parent = row.cert.parent().unwrap();
        fs::rename(parent, root.join("moved")).unwrap();
        symlink(root.join("moved"), parent).unwrap();
        assert!(job.cert.publish(".scratch", b"cert").is_err());
        assert!(!row.cert.exists());
        assert!(Job::prepare(Path::new(BIN), &row).is_err());
        let second = target(&root, "moved");
        symlink(root.join("other"), &second.cert).unwrap();
        assert!(Job::prepare(Path::new(BIN), &second).is_err());
    }

    #[test]
    #[ignore = "requires MKCERT_TEST_BIN pointing at an official macOS binary"]
    fn isolated_batch_keeps_successful_sites_without_touching_system_trust() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let bin = PathBuf::from(std::env::var_os("MKCERT_TEST_BIN").unwrap());
        let rows = ["first.test", "bad name", "*.third.test"].map(|name| target(&root, name));
        let batch = prepare(&bin, rows.into());
        assert_eq!(batch.script().lines().count(), 3);
        let shell = std::process::Command::new("/bin/sh")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &root)
            .env("CAROOT", root.join("ca"))
            .current_dir(&root)
            .arg("-c")
            .arg(batch.script())
            .output()
            .unwrap();
        assert!(shell.status.success());
        let results = batch.finish(Some("cancelled"));
        assert_eq!(
            results.iter().map(|r| r.ok).collect::<Vec<_>>(),
            [true, false, true]
        );
        assert!(!results[1].cert.exists());
        assert!(!results[1].key.exists());
        for i in [0, 2] {
            results[i].check_published().unwrap();
            SiteCredentials::read(&root, &results[i].cert, &results[i].key, "mkcert").unwrap();
        }
        let mut row = target(&root, "first.test");
        Job::prepare(Path::new(BIN), &row).unwrap();
        std::mem::swap(&mut row.cert, &mut row.key);
        assert!(Job::prepare(Path::new(BIN), &row).is_err());
        let changed = &results[0].key;
        let replacement = root.join("replacement");
        fs::copy(changed, &replacement).unwrap();
        fs::rename(replacement, changed).unwrap();
        assert!(results[0].check_published().is_err());
        results[2].check_published().unwrap();
        let ca = root.join("ca/rootCA.pem");
        fs::copy(ca, &results[2].cert).unwrap();
        assert!(Job::prepare(Path::new(BIN), &target(&root, "*.third.test")).is_err());
        assert!(results[2].check_published().is_err());
    }
}
