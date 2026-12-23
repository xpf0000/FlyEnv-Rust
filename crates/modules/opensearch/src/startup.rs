//! macOS counterpart of plugins/opensearch/fork/OpenSearch/startup.ts.
//! Read exact argv records rather than parsing a truncated ps command line.
use super::*;
use flyenv_platform::process::process_arguments;
use std::{
    ffi::OsString,
    io::{ErrorKind, Read, Seek, SeekFrom},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    sync::LazyLock,
};

pub(super) fn server(args: &[OsString], home: &Path, config: &Path) -> bool {
    uses_config(args, config) && property(args, b"-Dopensearch.path.home=", home)
}
fn uses_config(args: &[OsString], config: &Path) -> bool {
    args.iter()
        .any(|s| s == "org.opensearch.bootstrap.OpenSearch")
        && property(args, b"-Dopensearch.path.conf=", config)
}
fn property(args: &[OsString], key: &[u8], expected: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    args.iter().any(|arg| {
        arg.as_bytes().strip_prefix(key).is_some_and(|v| {
            let path = Path::new(std::ffi::OsStr::from_bytes(v));
            path == expected
                || (path.is_absolute() && path.canonicalize().as_deref().ok() == Some(expected))
        })
    })
}

// macOS sandboxed hosts cannot execute the setuid /bin/ps. Inspect kernel
// executable paths and fetch argv only for JVMs, never the environment.
fn processes() -> Result<Vec<i32>> {
    for size in [1024, 4096, 16384, 65536] {
        let mut ids = vec![0i32; size];
        // SAFETY: proc_listallpids takes a writable byte count and returns
        // the number of pid_t entries. These bounded sizes fit in c_int.
        let count = unsafe {
            libc::proc_listallpids(ids.as_mut_ptr().cast(), (size * size_of::<i32>()) as i32)
        };
        if count <= 0 {
            return Err(Error::new("process", "Cannot enumerate macOS processes"));
        }
        if (count as usize) < size {
            ids.truncate(count as usize);
            return Ok(ids);
        }
    }
    Err(Error::new("process", "Incomplete macOS process list"))
}

fn executable(pid: i32) -> Result<Option<OsString>> {
    use std::os::unix::ffi::OsStringExt;
    let mut path = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: path is a writable buffer of the maximum size defined by libproc.
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    if length <= 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ESRCH) {
            return Ok(None);
        }
        return Err(error.into());
    }
    Ok(Some(OsString::from_vec(path[..length as usize].to_vec())))
}

#[test]
fn kernel_process_list_includes_the_running_binary() -> Result<()> {
    let pid = std::process::id() as i32;
    assert!(processes()?.contains(&pid));
    assert_eq!(
        PathBuf::from(executable(pid)?.unwrap()).canonicalize()?,
        std::env::current_exe()?.canonicalize()?
    );
    Ok(())
}

pub(super) fn ensure_stopped(config: &Path) -> Result<()> {
    for pid in processes()?.into_iter().filter(|pid| *pid > 0) {
        if !executable(pid)?.is_some_and(|path| Path::new(&path).ends_with("java")) {
            continue;
        }
        let pid = pid as u32;
        match process_arguments(pid) {
            Ok((_, args)) if uses_config(&args, config) => {
                return Err(Error::new(
                    "inUse",
                    "Stop OpenSearch before configuring TLS",
                ));
            }
            Err(e) if e.raw_os_error() != Some(libc::ESRCH) => return Err(e.into()),
            _ => (),
        }
    }
    Ok(())
}

fn started(text: &str) -> bool {
    static START: LazyLock<Option<regex::Regex>> = LazyLock::new(|| {
        regex::Regex::new(r"\[\s*(?:o\.o\.n\.Node|org\.opensearch\.node\.Node)\s*\]\s+\[[^\]\r\n]*\]\s+started(?:\s|$)").ok()
    });
    text.lines().any(|line| {
        if line.starts_with('{') {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                return false;
            };
            matches!(
                v.get("component")
                    .or_else(|| v.get("logger"))
                    .and_then(|v| v.as_str()),
                Some("o.o.n.Node" | "org.opensearch.node.Node")
            ) && v["message"] == "started"
        } else {
            START.as_ref().is_some_and(|pattern| pattern.is_match(line))
        }
    })
}

const MAX: u64 = 65536;
pub(super) struct Cursor {
    path: PathBuf,
    id: Option<(u64, u64)>,
    offset: u64,
    bytes: Vec<u8>,
}
impl Cursor {
    pub fn new(path: PathBuf) -> Result<Self> {
        let mut cursor = Self {
            path,
            id: None,
            offset: 0,
            bytes: Vec::new(),
        };
        cursor.read(true)?;
        Ok(cursor)
    }

    fn read(&mut self, initial: bool) -> Result<()> {
        let mut file = match fs::File::options()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&self.path)
        {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        let meta = file.metadata()?;
        if !meta.is_file() || meta.nlink() != 1 {
            return Err(Error::new("ownership", "Unexpected OpenSearch log file"));
        }
        let id = Some((meta.dev(), meta.ino()));
        if self.id != id || meta.len() < self.offset {
            self.id = id;
            self.offset = 0;
            self.bytes.clear();
        }
        if initial {
            self.offset = meta.len();
            return Ok(());
        }
        let start = self.offset.max(meta.len().saturating_sub(MAX));
        if start > self.offset {
            self.bytes.clear();
        }
        if start < meta.len() {
            file.seek(SeekFrom::Start(start))?;
            self.offset =
                start + file.take(meta.len() - start).read_to_end(&mut self.bytes)? as u64;
            self.bytes
                .drain(..self.bytes.len().saturating_sub(MAX as usize));
        }
        Ok(())
    }

    pub fn ready(&mut self) -> Result<bool> {
        self.read(false)?;
        Ok(started(&String::from_utf8_lossy(&self.bytes)))
    }
    pub fn diagnostic(&mut self) -> String {
        if let Err(err) = self.read(false) {
            return err.message;
        }
        String::from_utf8_lossy(&self.bytes)
            .lines()
            .filter(|line| {
                let lower = line.to_ascii_lowercase();
                ![
                    "password",
                    "token",
                    "secret",
                    "authorization",
                    "private key",
                    "credential",
                    "key=",
                ]
                .iter()
                .any(|s| lower.contains(s))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[test]
fn requires_correct_jvm_and_current_node_message() -> Result<()> {
    use std::io::Write;
    let args = [
        "java",
        "-Dopensearch.path.home=/private/tmp/engine 甲/",
        "-Dopensearch.path.conf=/private/tmp/cfg",
        "org.opensearch.bootstrap.OpenSearch",
    ]
    .map(OsString::from);
    assert!(uses_config(&args, Path::new("/private/tmp/cfg")));
    assert!(server(
        &args,
        Path::new("/private/tmp/engine 甲"),
        Path::new("/private/tmp/cfg")
    ));
    assert!(!server(
        &args,
        Path::new("/private/tmp/engine"),
        Path::new("/private/tmp/cfg")
    ));
    assert!(!server(
        &args[..3],
        Path::new("/private/tmp/engine 甲"),
        Path::new("/private/tmp/cfg")
    ));
    let temp = tempfile::tempdir()?;
    let p = temp.path().join("cluster.log");
    fs::write(&p, "[o.o.n.Node  ] [old] started\n")?;
    let mut log = Cursor::new(p.clone())?;
    assert!(!log.ready()?);
    let mut file = fs::File::options().append(true).open(&p)?;
    file.write_all(b"[o.o.n.NodeX] [x] started\n[o.o.n.Node] [x] startedLater\n[org.opensearch.node.Node] [new] sta")?;
    assert!(!log.ready()?);
    file.write_all(b"rted\n")?;
    assert!(log.ready()?);
    fs::write(&p, "token=example\nSSL failed")?;
    assert!(!log.ready()?);
    assert_eq!(log.diagnostic(), "SSL failed");
    fs::rename(&p, temp.path().join("rotated"))?;
    fs::write(&p, r#"{"logger":"o.o.n.Node","message":"started"}"#)?;
    assert!(log.ready()?);
    Ok(())
}
