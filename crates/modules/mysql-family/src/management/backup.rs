use super::*;
#[derive(Serialize, Default)]
pub(super) struct Report {
    files: Vec<PathBuf>,
    errors: Vec<String>,
}
// Map only server error codes or known diagnostic classes. The original
// stderr can echo private paths, credentials, and application data.
fn diagnostic(stderr: &[u8]) -> &'static str {
    let text = String::from_utf8_lossy(stderr);
    for (code, message) in [
        ("1049", "1049 unknown database"),
        ("1045", "1045 authentication failed"),
        ("1044", "1044 database access denied"),
        ("1142", "1142 command denied"),
        ("2002", "2002 server socket unavailable"),
        ("2013", "2013 connection lost"),
        ("1227", "1227 insufficient privileges"),
        ("1146", "1146 missing table"),
    ] {
        if text.contains(&format!("error: {code}:"))
            || text.contains(&format!("Error: '{code}"))
            || text.contains(&format!("({code})"))
            || text.contains(&format!("error: {code} "))
        {
            return message;
        }
    }
    if text.contains("Unknown database") {
        "1049 unknown database"
    } else if text.contains("No space left on device") {
        "disk full"
    } else if text.contains("Permission denied") {
        "permission denied"
    } else if text.contains("unknown option") || text.contains("unknown variable") {
        "unsupported dump option"
    } else {
        "dump did not complete"
    }
}
impl Session<'_> {
    pub(super) fn directory(&self, dir: &str) -> Result<PathBuf> {
        let path = Path::new(dir);
        if !path.is_absolute() || !path.is_dir() {
            return Err(invalid("Choose an existing backup directory"));
        }
        let real = path.canonicalize()?;
        if real.starts_with(&self.module.owner.path) {
            return Err(invalid("Select a directory outside managed data"));
        }
        Ok(real)
    }
    pub(super) fn backup(&self, dir: &str, databases: Vec<String>) -> Result<Report> {
        if databases.is_empty() {
            return Err(invalid("Select databases to export"));
        }
        let directory = self.directory(dir)?;
        let stage = tempfile::Builder::new()
            .prefix(".flyenv-backup-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(&directory)?;
        let options = self.options("root", self.password("root"))?;
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| Error::new("time", e))?
            .as_secs();
        let mut report = Report::default();
        for db in databases {
            check_active()?;
            let dump = || -> Result<PathBuf> {
                if db.is_empty() || db.contains(['/', '\\']) || db.chars().any(char::is_control) {
                    return Err(invalid("Invalid SQL database name"));
                }
                let bin = lock(&self.module.verified)?
                    .get(&self.doc.bin)
                    .ok_or_else(|| Error::new("selection", "SQL installation changed"))?
                    .dump()?;
                let tmp = NamedTempFile::new_in(stage.path())?;
                let mut command = runtime::command(&bin);
                command
                    .arg(format!("--defaults-file={}", options.path().display()))
                    .args([
                        "--protocol=SOCKET",
                        "--default-character-set=utf8mb4",
                        "--single-transaction",
                        "--no-tablespaces",
                    ])
                    .arg(format!("--socket={}", self.doc.target.socket.display()))
                    .env("HOME", self.module.sockets.path())
                    .env("LC_ALL", "C");
                if self.module.family == Family::Mariadb {
                    command.arg("--skip-add-locks");
                }
                if self.module.family == Family::Mysql && !self.doc.version.starts_with("5.") {
                    command.arg("--column-statistics=0");
                }
                command
                    .arg(format!("--result-file={}", tmp.path().display()))
                    .arg("--")
                    .arg(&db);
                let output = isolated_output(&mut command, Duration::from_secs(900), || Ok(()))?;
                if !output.status.success() || tmp.as_file().metadata()?.len() == 0 {
                    return Err(Error::new(
                        "backup",
                        format!(
                            "Database dump failed ({}): {}",
                            output.status,
                            diagnostic(&output.stderr)
                        ),
                    ));
                }
                check_active()?;
                let path = directory.join(format!("{db}-backup-{time}.sql"));
                tmp.persist_noclobber(&path).map_err(|e| e.error)?;
                Ok(path)
            };
            match dump() {
                Ok(file) => report.files.push(file),
                Err(e) => report.errors.push(format!("{db}: {e}")),
            }
        }
        if let Err(e) = stage.close() {
            report.errors.push(e.to_string())
        }
        if !report.files.is_empty() {
            *lock(&self.module.last_backup)? = Some(directory);
        }
        Ok(report)
    }
}
