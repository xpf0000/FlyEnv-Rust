//! First contact only. Correlate one complete original process invocation with
//! the default member next to its executable. Log rotation after binding is safe.
use super::*;
use serde_json::{Value, json};
use std::{
    io::{Read, Seek, SeekFrom},
    time::SystemTime,
};

pub(super) struct Proof {
    log: PathBuf,
    identity: Fingerprint,
    last_write: SystemTime,
}

impl Proof {
    pub(super) fn read(
        bin: &Path,
        config: &Path,
        version: &str,
        data: &Path,
        settings: &settings::Settings,
        profile: &Path,
    ) -> Result<Self> {
        let root = config.parent().ok_or_else(|| unverified(data))?;
        let (log, last_write) = latest(root, version, profile)?.ok_or_else(|| unverified(data))?;
        let identity = Fingerprint::read(&log)?;
        let file = open_read(&log)?;
        let name = data
            .file_stem()
            .and_then(|n| n.to_str())
            .ok_or_else(|| unverified(data))?;
        let launch = Launch {
            args: json!([bin, "--config-file", config]),
            #[cfg(windows)]
            desktop_args: {
                use flyenv_platform::discovery::windows::external_path;
                json!([
                    external_path(&bin.to_string_lossy()),
                    "--config-file",
                    external_path(&config.to_string_lossy())
                ])
            },
            version,
            name,
            api: settings.api,
            peer: settings.peer,
        };
        if !launch.matches(file)? {
            return Err(unverified(data));
        }
        let proof = Self {
            log,
            identity,
            last_write,
        };
        proof.unchanged(data)?;
        Ok(proof)
    }

    pub(super) fn unchanged(&self, data: &Path) -> Result<()> {
        let member = data.join("member");
        if Fingerprint::read(&self.log)? != self.identity {
            return Err(unverified(data));
        }
        let current = |path: &Path| -> Result<()> {
            let meta = path.symlink_metadata()?;
            if meta.modified()? > self.last_write
                || meta.created().is_ok_and(|at| at > self.last_write)
            {
                return Err(unverified(data));
            }
            Ok(())
        };
        for item in [
            data,
            &member,
            &member.join("snap"),
            &member.join("snap/db"),
            &member.join("wal"),
        ] {
            current(item)?;
        }
        for entry in fs::read_dir(member.join("wal"))? {
            current(&entry?.path())?;
        }
        Ok(())
    }
}

fn latest(root: &Path, version: &str, profile: &Path) -> Result<Option<(PathBuf, SystemTime)>> {
    let mut latest = None;
    for channel in ["out", "error"] {
        let path = document::log_path(root, version, channel);
        if !path.is_symlink() && !path.try_exists()? {
            continue;
        }
        trusted(profile, &path)?;
        let meta = files::checked_private_file(&path, root)?.metadata()?;
        let modified = meta.modified()?;
        if meta.len() != 0 && latest.as_ref().is_none_or(|(_, time)| modified > *time) {
            latest = Some((path, modified));
        }
    }
    Ok(latest)
}

struct Launch<'a> {
    args: Value,
    #[cfg(windows)]
    desktop_args: Value,
    version: &'a str,
    name: &'a str,
    api: u16,
    peer: u16,
}

impl Launch<'_> {
    // Scan the last invocation backwards. Its startup may be older than
    // the log viewer's 64 KiB tail. Keep at most one incomplete line.
    fn matches(&self, mut file: fs::File) -> Result<bool> {
        const CHUNK: usize = 64 * 1024;
        let mut offset = file.metadata()?.len();
        let mut pending = Vec::new();
        let mut wanted = "closed etcd server";
        while offset > 0 {
            check_active()?;
            let size = offset.min(CHUNK as u64) as usize;
            offset -= size as u64;
            file.seek(SeekFrom::Start(offset))?;
            let mut bytes = vec![0; size];
            file.read_exact(&mut bytes)?;
            bytes.append(&mut pending);
            let mut lines = bytes.split(|b| *b == b'\n');
            if offset > 0
                && let Some(part) = lines.next()
            {
                if part.len() > CHUNK {
                    return Ok(false);
                }
                pending.extend_from_slice(part);
            }
            for line in lines.rev().filter(|line| !line.trim_ascii().is_empty()) {
                let Ok(event) = serde_json::from_slice::<Value>(line) else {
                    return Ok(false);
                };
                let msg = event["msg"].as_str().unwrap_or_default().trim();
                if wanted == "closed etcd server" && msg != wanted
                    || matches!(event["level"].as_str(), Some("fatal" | "panic"))
                {
                    return Ok(false);
                }
                match msg {
                    "closed etcd server"
                        if wanted == msg && self.same_member(&event, "advertise-peer-urls") =>
                    {
                        wanted = "ready to serve client requests"
                    }
                    "ready to serve client requests" if wanted == msg => {
                        wanted = "starting an etcd server"
                    }
                    "starting an etcd server" if wanted == msg && self.start(&event) => {
                        wanted = "Running:"
                    }
                    "Running:" => return Ok(wanted == msg && self.same_args(&event["args"])),
                    "starting an etcd server"
                    | "closed etcd server"
                    | "ready to serve client requests" => return Ok(false),
                    _ => {}
                }
            }
        }
        Ok(false)
    }

    fn same_args(&self, args: &Value) -> bool {
        // Node used ordinary drive/UNC paths, Rust's canonical selection
        // also admits its verbatim spelling. Never resolve paths from a log.
        #[cfg(windows)]
        if *args == self.desktop_args {
            return true;
        }
        *args == self.args
    }

    fn same_member(&self, event: &Value, peer: &str) -> bool {
        event["name"] == self.name
            && event["data-dir"] == format!("{}.etcd", self.name)
            && event["advertise-client-urls"] == json!([format!("http://127.0.0.1:{}", self.api)])
            && event[peer] == json!([format!("http://127.0.0.1:{}", self.peer)])
    }

    fn start(&self, event: &Value) -> bool {
        let listener = |key: &str, port: u16| {
            ["127.0.0.1", "0.0.0.0"]
                .into_iter()
                .any(|ip| event[key] == json!([format!("http://{ip}:{port}")]))
        };
        self.same_member(event, "initial-advertise-peer-urls")
            && event["etcd-version"] == self.version
            && event["member-dir"]
                == Path::new(&format!("{}.etcd", self.name))
                    .join("member")
                    .to_string_lossy()
                    .as_ref()
            && event["wal-dir"] == ""
            && (event["initial-cluster"] == ""
                || event["initial-cluster"]
                    == format!("{}=http://127.0.0.1:{}", self.name, self.peer))
            && listener("listen-client-urls", self.api)
            && listener("listen-peer-urls", self.peer)
    }
}
