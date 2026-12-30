//! First-run staging and authenticated readiness. No TCP endpoint exists during bootstrap.
use super::{document::Documents, *};
use flyenv_core::files;
use flyenv_platform::{
    command::{check_active, isolated_output},
    process::{OwnedProcess, StopSignal, local_peer_pid},
};
use flyenv_shared::Error;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Write,
    os::unix::{fs::PermissionsExt, net::UnixStream},
    process::Command,
    thread,
    time::{Duration, Instant},
};
const HEALTH: &str = ".flyenv-health";

impl SqlModule {
    pub(super) fn server_args(
        &self,
        doc: &Documents,
        data: &Path,
        log: &Path,
        pid: &Path,
        defaults: Option<&Path>,
    ) -> Vec<OsString> {
        let prefix = &doc.prefix;
        let mut args: Vec<OsString> = vec![
            defaults
                .map(|p| format!("--defaults-file={}", p.display()).into())
                .unwrap_or_else(|| OsString::from("--no-defaults")),
            format!("--basedir={}", prefix.display()).into(),
            format!("--datadir={}", data.display()).into(),
            format!("--log-error={}", log.display()).into(),
            format!("--pid-file={}", pid.display()).into(),
            format!("--socket={}", doc.target.socket.display()).into(),
            "--bind-address=127.0.0.1".into(),
            "--local-infile=0".into(),
        ];
        if self.family == Family::Mysql {
            args.push("--loose-mysqlx=0".into());
            if !doc.version.starts_with("5.") {
                args.push("--persisted-globals-load=OFF".into());
            }
        }
        if prefix.parent() == Some(Path::new("/opt/local/lib")) {
            args.push(
                format!(
                    "--lc-messages-dir=/opt/local/share/{}",
                    prefix.file_name().unwrap_or_default().to_string_lossy()
                )
                .into(),
            );
        }
        args
    }
    pub(super) fn launch(
        &self,
        doc: &Documents,
        args: &[OsString],
        data: &Path,
        log: File,
        receipt: &Path,
    ) -> Result<OwnedProcess> {
        let mut isolated = vec![
            OsString::from("-i"),
            "PATH=/usr/bin:/bin".into(),
            "LC_ALL=C".into(),
            format!("HOME={}", self.sockets.path().display()).into(),
            format!("TMPDIR={}", self.sockets.path().display()).into(),
        ];
        isolated.extend(runtime::launch_args(&doc.bin));
        isolated.extend_from_slice(args);
        Ok(OwnedProcess::start_with_config(
            Path::new("/usr/bin/env"),
            &isolated,
            data,
            log,
            StopSignal::Term,
            None,
            Some(receipt),
        )?)
    }
    pub(super) fn probe(
        &self,
        doc: &Documents,
        data: &Path,
        receipt: &Path,
        server_pid: &Path,
        expected_port: u16,
    ) -> Result<Option<u32>> {
        let pid = |p: &Path| fs::read_to_string(p).ok()?.trim().parse::<u32>().ok();
        let Some(owned) = pid(receipt).filter(|p| *p > 1 && Some(*p) == pid(server_pid)) else {
            return Ok(None);
        };
        let Ok(stream) = UnixStream::connect(&doc.target.socket) else {
            return Ok(None);
        };
        if local_peer_pid(&stream)? != owned {
            return Err(Error::new(
                "ownership",
                "SQL socket belongs to another process",
            ));
        }
        drop(stream);
        let auth = data.join(HEALTH);
        files::checked_private_file(&auth, &self.owner.path)?;
        let metadata = auth.metadata()?;
        if metadata.len() != 48 || metadata.permissions().mode() & 0o077 != 0 {
            return Err(Error::new(
                "ownership",
                "Invalid private SQL health credential",
            ));
        }
        let secret = fs::read_to_string(auth)?;
        if !secret.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::new(
                "ownership",
                "Invalid private SQL health credential",
            ));
        }
        let out = self.client_query(
            doc,
            "flyenv_health",
            &secret,
            "SELECT @@version, @@datadir, @@port",
        )?;
        let answer = String::from_utf8_lossy(&out.stdout);
        let row: Vec<_> = answer.trim_end().split('\t').collect();
        if out.status.success()
            && row.len() == 3
            && row[0].split('-').next() == Some(&doc.version)
            && Path::new(row[1]) == data
            && row[2].parse::<u16>() == Ok(expected_port)
        {
            Ok(Some(owned))
        } else {
            Ok(None)
        }
    }
    fn client_query(
        &self,
        doc: &Documents,
        user: &str,
        password: &str,
        query: &str,
    ) -> Result<std::process::Output> {
        // The on-disk secret supplies no client options. Both inputs here are generated by the owner.
        let mut options = tempfile::NamedTempFile::new_in(self.sockets.path())?;
        writeln!(options, "[client]\nuser={user}\npassword={password}")?;
        Ok(isolated_output(
            runtime::command(&doc.client)
                .arg(format!("--defaults-file={}", options.path().display()))
                .arg("--protocol=SOCKET")
                .arg(format!("--socket={}", doc.target.socket.display()))
                .args(["--connect-timeout=2", "-BN", "-e", query])
                .env("HOME", self.sockets.path())
                .env("LC_ALL", "C"),
            Duration::from_secs(4),
            || Ok(()),
        )?)
    }
    fn owned_data(&self, doc: &Documents) -> Result<()> {
        let marker = doc.data.join(".flyenv-owned");
        if doc.data.is_symlink()
            || doc.data.canonicalize()? != doc.data
            || files::checked_private_file(&marker, &self.owner.path).is_err()
            || fs::read_to_string(marker)?
                != format!("{} {}\n", self.family.name(), doc.target.series)
        {
            return Err(Error::new(
                "ownership",
                "Unrecognized SQL data directory; existing files were preserved",
            ));
        }
        let mut dirs = vec![doc.data.clone()];
        while let Some(dir) = dirs.pop() {
            for item in fs::read_dir(dir)? {
                check_active()?;
                let item = item?;
                if item.file_type()?.is_dir() {
                    dirs.push(item.path());
                } else {
                    files::checked_private_file(&item.path(), &self.owner.path)?;
                }
            }
        }
        Ok(())
    }
    pub(super) fn prepare(&self, doc: &Documents) -> Result<()> {
        doc.require_managed(&self.owner.path)?;
        if doc.data.try_exists()? || doc.data.is_symlink() {
            return self.owned_data(doc);
        }
        let stage = tempfile::Builder::new()
            .prefix(".sql-init-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(&self.owner.path)?;
        let data = stage.path().join("data");
        fs::create_dir(&data)?;
        fs::set_permissions(&data, fs::Permissions::from_mode(0o700))?;
        let log = stage.path().join("bootstrap.log");
        let pid = stage.path().join("server.pid");
        let receipt = stage.path().join("owner.pid");
        let mut args = self.server_args(doc, &data, &log, &pid, None);
        // Bootstrap ignores edited tuning, log settings and all system/user option files.
        // MariaDB's normal install creates passwordless root aliases for the machine and IPs.
        // Seed a single socket-only account, then change it to password authentication below.
        let mut init = if let Some(script) = &doc.initializer {
            let base = if doc.prefix.parent() == Some(Path::new("/opt/local/lib"))
                && !doc.prefix.join("share").try_exists()?
            {
                let name = doc
                    .prefix
                    .file_name()
                    .ok_or_else(|| Error::new("path", "Missing MacPorts package name"))?;
                install_base(
                    &doc.prefix,
                    &Path::new("/opt/local/share").join(name),
                    stage.path(),
                )?
            } else {
                doc.prefix.clone()
            };
            let mut cmd = Command::new(script);
            cmd.arg("--no-defaults")
                .arg(format!("--basedir={}", base.display()))
                .arg(format!("--datadir={}", data.display()))
                .args([
                    "--auth-root-authentication-method=socket",
                    "--auth-root-socket-user=root",
                    "--skip-test-db",
                ]);
            cmd
        } else {
            let mut cmd = runtime::command(&doc.bin);
            cmd.args(&args).arg("--initialize-insecure");
            cmd
        };
        init.current_dir(stage.path())
            .env("HOME", stage.path())
            .env("TMPDIR", stage.path())
            .env("LC_ALL", "C")
            .env("PATH", "/usr/bin:/bin");
        let out = isolated_output(&mut init, Duration::from_secs(90), || Ok(()))?;
        if !out.status.success() {
            return Err(Error::new(
                "initialize",
                "The selected SQL data initializer failed",
            ));
        }
        let mut secret = [0u8; 24];
        getrandom::fill(&mut secret).map_err(|e| Error::new("random", e))?;
        let secret: String = secret.iter().map(|b| format!("{b:02x}")).collect();
        let mut sql = tempfile::NamedTempFile::new_in(stage.path())?;
        writeln!(sql, "ALTER USER 'root'@'localhost' IDENTIFIED BY 'root';")?;
        writeln!(
            sql,
            "CREATE USER 'flyenv_health'@'localhost' IDENTIFIED BY '{secret}';"
        )?;
        let mut auth = tempfile::NamedTempFile::new_in(&data)?;
        auth.write_all(secret.as_bytes())?;
        auth.persist_noclobber(data.join(HEALTH))
            .map_err(|e| e.error)?;
        args.extend([
            "--skip-networking".into(),
            "--skip-log-bin".into(),
            format!("--init-file={}", sql.path().display()).into(),
        ]);
        let log_file = File::options().append(true).create(true).open(&log)?;
        let mut child = self.launch(doc, &args, &data, log_file, &receipt)?;
        let ready = (|| {
            let until = Instant::now() + Duration::from_secs(18);
            loop {
                check_active()?;
                if child.try_wait()?.is_some() {
                    return Err(Error::new(
                        "initialize",
                        "Private SQL bootstrap exited before authentication",
                    ));
                }
                if self.probe(doc, &data, &receipt, &pid, 0)?.is_some() {
                    let grants=self.client_query(doc,"root","root","SELECT COUNT(*) FROM mysql.user WHERE User='' OR (User='root' AND Host<>'localhost')")?;
                    if !grants.status.success() || grants.stdout != b"0\n" {
                        return Err(Error::new(
                            "initialize",
                            "Private SQL administrator credentials were not established",
                        ));
                    }
                    return Ok(());
                }
                if Instant::now() >= until {
                    return Err(Error::new(
                        "initialize",
                        "Private SQL authentication did not become ready",
                    ));
                }
                thread::sleep(Duration::from_millis(80));
            }
        })();
        child.request_stop(|| Err(Error::new("platform", "Unix SQL supervision required")))?;
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = child.try_wait()? {
                ready?;
                if !status.success() {
                    return Err(Error::new(
                        "initialize",
                        "Private SQL bootstrap failed to shut down cleanly",
                    ));
                }
                break;
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "timeout",
                    "Waiting for private SQL bootstrap to stop",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
        fs::write(
            data.join(".flyenv-owned"),
            format!("{} {}\n", self.family.name(), doc.target.series),
        )?;
        if doc.data.try_exists()? || doc.data.is_symlink() {
            return Err(Error::new(
                "ownership",
                "SQL data directory appeared during initialization",
            ));
        }
        fs::rename(&data, &doc.data)?;
        Ok(())
    }
}

// Legacy MacPorts scripts resolve resources relative to --basedir. Keep the
// view inside the private bootstrap stage and never modify the installed tree.
fn install_base(prefix: &Path, share: &Path, stage: &Path) -> Result<PathBuf> {
    use std::os::unix::fs::symlink;
    if !share.is_dir() {
        return Err(Error::new(
            "installation",
            format!("Missing MacPorts database resources: {}", share.display()),
        ));
    }
    let base = stage.join("basedir");
    fs::create_dir(&base)?;
    symlink(prefix.join("bin"), base.join("bin"))?;
    symlink(share, base.join("share"))?;
    if prefix.join("lib").is_dir() {
        symlink(prefix.join("lib"), base.join("lib"))?;
    }
    Ok(base)
}

#[test]
fn macports_bootstrap_view_is_temporary() -> Result<()> {
    let root = tempfile::tempdir()?;
    let prefix = root.path().join("lib/mariadb-11.4");
    let share = root.path().join("share/mariadb-11.4");
    let stage = tempfile::tempdir_in(root.path())?;
    fs::create_dir_all(prefix.join("bin"))?;
    assert!(install_base(&prefix, &share, stage.path()).is_err());
    fs::create_dir_all(&share)?;
    fs::write(share.join("tables.sql"), "fixture")?;
    let view = install_base(&prefix, &share, stage.path())?;
    assert_eq!(
        view.join("bin").canonicalize()?,
        prefix.join("bin").canonicalize()?
    );
    assert_eq!(
        fs::read_to_string(view.join("share/tables.sql"))?,
        "fixture"
    );
    stage.close()?;
    assert!(!view.exists());
    assert!(!prefix.join("share").exists());
    assert!(share.join("tables.sql").is_file());
    Ok(())
}
