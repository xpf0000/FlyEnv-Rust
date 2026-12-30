//! Administrative requests are scoped to a verified installation and service generation.
//! Only savedPassword discloses a credential. Neither SQL nor server diagnostics are
//! reflected in errors, since both can contain the supplied password.
use super::{document::Documents, *};
use flyenv_module_api::service::{Phase, ServiceAction};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::Error;
use serde::Serialize;
use std::{fs, io::Write, os::unix::fs::PermissionsExt, process::Command, time::Duration};
use tempfile::NamedTempFile;
mod accounts;
mod backup;
mod desktop;
mod reset;

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    passwords: BTreeMap<String, String>,
    notes: BTreeMap<String, (String, String)>,
    directory: String,
}

struct Session<'a> {
    module: &'a SqlModule,
    doc: Documents,
    settings: Settings,
    file: PathBuf,
}
fn invalid(reason: &str) -> Error {
    Error::new("argument", reason)
}
impl SqlModule {
    fn manage<T>(
        &self,
        bin: &Path,
        generation: u64,
        running: bool,
        work: impl FnOnce(&mut Session<'_>) -> Result<T>,
    ) -> Result<T> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "SQL operation in progress"))?;
        let state = self.status()?;
        if state.generation != generation
            || running && (state.state != Phase::Running || state.bin.as_deref() != Some(bin))
        {
            return Err(Error::new(
                "superseded",
                "The SQL service changed. Refresh and retry.",
            ));
        }
        let mut doc = {
            let _files = lock(&self.files)?;
            self.documents(bin)?
        };
        if running {
            let (port, socket) = lock(&self.active_endpoint)?
                .clone()
                .ok_or_else(|| Error::new("ownership", "Missing active SQL endpoint"))?;
            doc.target.socket = socket;
            if self
                .probe(
                    &doc,
                    &doc.data,
                    &self.sockets.path().join("child.pid"),
                    &doc.data.join(".flyenv-server.pid"),
                    port,
                )?
                .is_none()
            {
                return Err(Error::new(
                    "ownership",
                    "Not connected to the managed SQL server",
                ));
            }
        }
        // Same series shares its physical data and accounts across patch updates.
        let file = self
            .owner
            .path
            .join(format!("management-{}.json", doc.target.series));
        // documents() validated the executable and its companion tools.
        // A pre-existing series record has precedence. Desktop records are
        // path-specific and edits must not cross into another installation.
        let key = flyenv_core::files::config_revision(bin.as_os_str().as_encoded_bytes());
        let scoped = self.owner.path.join(format!("management-bin-{key}.json"));
        let (file, initial) = if file.is_symlink() || file.try_exists()? {
            (file, Settings::default())
        } else if doc.data.parent() == Some(&self.owner.path) && doc.data.try_exists()? {
            // The supervised Native cluster is distinct from a previous
            // Electron cluster, even if both used the same server executable.
            // Never reconcile its accounts into an older per-bin document.
            let managed = self
                .owner
                .path
                .join(format!("management-native-{}.json", doc.target.series));
            let target = if managed.try_exists()?
                || managed.is_symlink()
                || scoped.is_symlink()
                || scoped.try_exists()?
                || flyenv_core::user_config::desktop_record(
                    &self.owner.path,
                    "flyenv-mysql-manage-key",
                )?
                .is_some()
            {
                managed
            } else {
                file
            };
            (target, Settings::default())
        } else if scoped.is_symlink() || scoped.try_exists()? {
            (scoped, Settings::default())
        } else if let Some(source) =
            flyenv_core::user_config::desktop_record(&self.owner.path, "flyenv-mysql-manage-key")?
        {
            if let Some(settings) = desktop::settings(&source, bin)? {
                (scoped, settings)
            } else {
                // A new shared series must not mask a different legacy bin
                // which has not yet been selected on this machine.
                (
                    self.owner
                        .path
                        .join(format!("management-native-{}.json", doc.target.series)),
                    Settings::default(),
                )
            }
        } else {
            (file, Settings::default())
        };
        let settings = if file.try_exists()? || file.is_symlink() {
            flyenv_core::files::checked_private_file(&file, &self.owner.path)?;
            let meta = file.metadata()?;
            if meta.permissions().mode() & 0o077 != 0 || meta.len() > 4 * 1024 * 1024 {
                return Err(Error::new("ownership", "Invalid SQL management file"));
            }
            serde_json::from_slice(&fs::read(&file)?)
                .map_err(|_| Error::new("config", "Unreadable SQL management settings"))?
        } else {
            initial
        };
        check_active()?;
        work(&mut Session {
            module: self,
            doc,
            settings,
            file,
        })
    }

    pub(super) fn management_operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Target {
            bin: PathBuf,
            generation: u64,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Account {
            bin: PathBuf,
            generation: u64,
            user: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Password {
            bin: PathBuf,
            generation: u64,
            user: String,
            password: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Mark {
            bin: PathBuf,
            generation: u64,
            user: String,
            database: String,
            mark: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, rename_all = "camelCase")]
        struct Directory {
            bin: PathBuf,
            generation: u64,
            backup_dir: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, rename_all = "camelCase")]
        struct Backup {
            bin: PathBuf,
            generation: u64,
            backup_dir: String,
            databases: Vec<String>,
        }
        vec![
            ModuleOperation::new("generatePassword", |_: Empty| {
                let mut bytes = [0u8; 16];
                getrandom::fill(&mut bytes).map_err(|e| Error::new("random", e))?;
                const ALPHABET: &[u8] =
                    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
                Ok(bytes
                    .iter()
                    .map(|b| ALPHABET[(b & 63) as usize] as char)
                    .collect::<String>())
            }),
            ModuleOperation::new("bindAdminSite", |r: Target| {
                self.manage(&r.bin, r.generation, true, |s| {
                    self.bind_admin_site(&s.doc.target.socket)
                })
            }),
            ModuleOperation::new("listDatabases", |r: Target| {
                self.manage(&r.bin, r.generation, true, |s| s.list())
            }),
            ModuleOperation::new("savedPassword", |r: Account| {
                self.manage(&r.bin, r.generation, false, |s| {
                    Ok(s.password(&r.user).to_owned())
                })
            }),
            ModuleOperation::new("savePassword", |r: Password| {
                self.manage(&r.bin, r.generation, false, |s| {
                    credential(&r.user, &r.password)?;
                    s.settings.passwords.insert(r.user, r.password);
                    s.save()
                })
            }),
            ModuleOperation::new("resetPassword", |r: Password| {
                self.manage(&r.bin, r.generation, true, |s| {
                    s.reset(r.user, r.password, r.generation)
                })
            }),
            ModuleOperation::new("saveMark", |r: Mark| {
                self.manage(&r.bin, r.generation, true, |s| {
                    if r.mark.len() > 4096 {
                        return Err(invalid("Remark too long"));
                    }
                    s.settings.notes.insert(r.database, (r.user, r.mark));
                    s.save()
                })
            }),
            ModuleOperation::new("addDatabase", |r: accounts::Create| {
                self.manage(&r.bin, r.generation, true, |s| s.create(&r))
            }),
            ModuleOperation::new("saveBackupDir", |r: Directory| {
                self.manage(&r.bin, r.generation, false, |s| {
                    if !r.backup_dir.is_empty() {
                        s.directory(&r.backup_dir)?;
                    }
                    s.settings.directory = r.backup_dir;
                    s.save()
                })
            }),
            ModuleOperation::new("openBackupDir", |r: Directory| {
                self.manage(&r.bin, r.generation, true, |s| {
                    let dir = s.directory(&r.backup_dir)?;
                    if lock(&self.last_backup)?.as_ref() != Some(&dir) {
                        return Err(invalid("No completed backup in this directory"));
                    }
                    if !cfg!(target_os = "macos") {
                        return Err(Error::new("platform", "Finder unavailable"));
                    }
                    if !isolated_output(
                        Command::new("/usr/bin/open")
                            .args(["-a", "Finder"])
                            .arg(&dir),
                        Duration::from_secs(8),
                        || Ok(()),
                    )?
                    .status
                    .success()
                    {
                        return Err(Error::new("open", "Finder failed"));
                    }
                    Ok(true)
                })
            }),
            ModuleOperation::new("backupDatabases", |r: Backup| {
                self.manage(&r.bin, r.generation, true, |s| {
                    s.backup(&r.backup_dir, r.databases)
                })
            }),
        ]
    }
}

fn credential(user: &str, password: &str) -> Result<()> {
    if user.is_empty()
        || user == "flyenv_health"
        || user.len() > 128
        || user.chars().any(char::is_control)
        || password.len() > 1024
        || password.chars().any(char::is_control)
    {
        return Err(invalid("Invalid SQL account or password"));
    }
    Ok(())
}
fn alter(user: &str, password: &str) -> Result<String> {
    credential(user, password)?;
    if !user.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || password.is_empty()
        || password.chars().any(|c| {
            "'\"，。？！；：“”‘’（）【】《》￥&".contains(c)
                || ('\u{4e00}'..='\u{9fa5}').contains(&c)
        })
    {
        return Err(invalid("Invalid SQL account or password"));
    }
    Ok(format!(
        "ALTER USER '{user}'@'localhost' IDENTIFIED BY '{}';",
        password.replace('\\', "\\\\")
    ))
}

impl Session<'_> {
    fn password(&self, user: &str) -> &str {
        self.settings
            .passwords
            .get(user)
            .map(String::as_str)
            .unwrap_or(if user == "root" { "root" } else { "" })
    }
    fn save(&self) -> Result<bool> {
        let mut tmp = NamedTempFile::new_in(&self.module.owner.path)?;
        serde_json::to_writer(&mut tmp, &self.settings).map_err(|e| Error::new("save", e))?;
        if tmp.as_file().metadata()?.len() > 4 * 1024 * 1024 {
            return Err(invalid("SQL management settings exceed 4 MiB"));
        }
        tmp.persist(&self.file).map_err(|e| e.error)?;
        Ok(true)
    }
    fn options(&self, user: &str, password: &str) -> Result<NamedTempFile> {
        credential(user, password)?;
        let mut tmp = NamedTempFile::new_in(self.module.sockets.path())?;
        let quote = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        writeln!(
            tmp,
            "[client]\nuser=\"{}\"\npassword=\"{}\"",
            quote(user),
            quote(password)
        )?;
        Ok(tmp)
    }
    fn query(&self, user: &str, password: &str, sql: &str) -> Result<String> {
        let options = self.options(user, password)?;
        let mut script = NamedTempFile::new_in(self.module.sockets.path())?;
        writeln!(script, "{sql}")?;
        // The supervisor owns stdin. Redirect the private input file without placing
        // any part of a query or authentication material in argv or the environment.
        let result = isolated_output(
            Command::new("/bin/sh")
                .args([
                    "-c",
                    r#"input=$1; shift; exec "$@" < "$input""#,
                    "mysql-query",
                ])
                .arg(script.path())
                .arg("/usr/bin/env")
                .args(runtime::launch_args(&self.doc.client))
                .arg(format!("--defaults-file={}", options.path().display()))
                .args([
                    "--protocol=SOCKET",
                    "--default-character-set=utf8mb4",
                    "--binary-mode",
                    "--connect-timeout=3",
                    "-BN",
                ])
                .arg(format!("--socket={}", self.doc.target.socket.display()))
                .env("HOME", self.module.sockets.path())
                .env("LC_ALL", "C"),
            Duration::from_secs(20),
            || Ok(()),
        )?;
        if !result.status.success() {
            let code = String::from_utf8_lossy(&result.stderr)
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u32>().ok());
            return Err(match code {
                Some(1045) => Error::new(
                    "authentication",
                    "SQL authentication failed. Check the saved password.",
                ),
                Some(n) => Error::new("sql", format!("SQL error {n}")),
                None => Error::new("sql", "SQL client failed"),
            });
        }
        String::from_utf8(result.stdout).map_err(|_| Error::new("sql", "Unexpected SQL output"))
    }
    fn admin(&self, sql: &str) -> Result<String> {
        self.query("root", self.password("root"), sql)
    }
}
