//! Only filtered, complete output lines are written to the module log files.
use crate::files;
use flyenv_shared::{Error, Result};
#[cfg(unix)]
use std::os::{
    fd::OwnedFd,
    unix::{fs::OpenOptionsExt, net::UnixStream},
};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

const MAX_LINE: usize = 64 * 1024;
#[derive(Clone)]
pub struct Filter {
    pub secrets: Vec<String>,
    pub fields: &'static [&'static str],
    pub omission: &'static [u8],
}

pub struct Capture {
    workers: Vec<JoinHandle<()>>,
    failed: Arc<AtomicBool>,
}
impl Capture {
    pub fn preflight(root: &Path, paths: &[&Path]) -> Result<()> {
        for path in paths {
            let parent = path
                .parent()
                .ok_or_else(|| Error::new("ownership", "Missing service log directory"))?;
            if !parent.starts_with(root) || parent.canonicalize()? != parent {
                return Err(Error::new("ownership", "Invalid service log directory"));
            }
            if path.try_exists()? || path.is_symlink() {
                files::open_private_log(path, root, File::options().append(true))?;
            } else {
                tempfile::NamedTempFile::new_in(parent)?;
            }
        }
        Ok(())
    }
    pub fn open(root: &Path, out: &Path, err: &Path, filter: Filter) -> Result<(Self, File, File)> {
        let mut capture = Self {
            workers: Vec::new(),
            failed: Default::default(),
        };
        let stdout = capture.stream(root, out, filter.clone())?;
        let stderr = capture.stream(root, err, filter)?;
        Ok((capture, stdout, stderr))
    }
    fn stream(&mut self, root: &Path, path: &Path, policy: Filter) -> Result<File> {
        Self::preflight(root, &[path])?;
        if !path.try_exists()? {
            let mut create = File::options();
            create.write(true).create_new(true);
            #[cfg(unix)]
            create
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            match create.open(path) {
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
        files::open_private_log(path, root, File::options().append(true))?;
        let mut file = CurrentLog {
            path: path.to_owned(),
            root: root.to_owned(),
        };
        #[cfg(unix)]
        let (input, output) = UnixStream::pair()?;
        #[cfg(windows)]
        let (input, output) = std::io::pipe()?;
        let failed = self.failed.clone();
        let worker = thread::Builder::new()
            .name("flyenv-service-log".into())
            .spawn(move || {
                if filter(&mut BufReader::new(input), &mut file, &policy).is_err() {
                    failed.store(true, Ordering::Release);
                }
            })?;
        self.workers.push(worker);
        #[cfg(unix)]
        return Ok(File::from(OwnedFd::from(output)));
        #[cfg(windows)]
        Ok(File::from(std::os::windows::io::OwnedHandle::from(output)))
    }
    pub fn check(&self) -> Result<()> {
        if self.failed.load(Ordering::Acquire) {
            Err(Error::new("logWrite", "Service log capture failed"))
        } else {
            Ok(())
        }
    }
    pub fn finish(mut self) -> Result<()> {
        for worker in self.workers.drain(..) {
            if worker.join().is_err() {
                self.failed.store(true, Ordering::Release);
            }
        }
        self.check()
    }
}

struct CurrentLog {
    path: PathBuf,
    root: PathBuf,
}
impl Write for CurrentLog {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if !buf.is_empty() {
            files::append_service_output(&self.path, &self.root, buf).map_err(io::Error::other)?;
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn filter(input: &mut impl BufRead, out: &mut impl Write, policy: &Filter) -> io::Result<()> {
    let mut line = Vec::new();
    let mut oversized = false;
    loop {
        let bytes = input.fill_buf()?;
        let end = bytes.is_empty();
        let newline = bytes.iter().position(|c| *c == b'\n');
        let consumed = newline.map_or(bytes.len(), |i| i + 1);
        if line.len() + consumed > MAX_LINE {
            oversized = true;
        }
        if !oversized {
            line.extend_from_slice(&bytes[..consumed]);
        }
        input.consume(consumed);
        if end || newline.is_some() {
            let lower = String::from_utf8_lossy(&line).to_ascii_lowercase();
            let sensitive = policy.fields.iter().any(|s| lower.contains(s))
                || policy
                    .secrets
                    .iter()
                    .filter(|s| !s.is_empty())
                    .any(|secret| {
                        line.windows(secret.len())
                            .any(|bytes| bytes == secret.as_bytes())
                    });
            if oversized || sensitive {
                out.write_all(policy.omission)?;
            } else {
                out.write_all(&line)?;
            }
            line.clear();
            oversized = false;
        }
        if end {
            return out.flush();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn later_lines_follow_current_log_and_refuse_a_linked_replacement() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path().canonicalize().unwrap();
        let path = root.join("stderr.log");
        let archive = root.join("archive.log");
        let other = root.join("independent.log");
        let mut writer = CurrentLog {
            root,
            path: path.clone(),
        };
        writer.write_all(b"old\n").unwrap();
        std::fs::rename(&path, &archive).unwrap();
        writer.write_all(b"new\n").unwrap();
        assert_eq!(std::fs::read(&archive).unwrap(), b"old\n");
        assert_eq!(std::fs::read(&path).unwrap(), b"new\n");
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&other, b"other\n").unwrap();
        std::os::unix::fs::symlink(&other, &path).unwrap();
        assert!(writer.write_all(b"incorrect\n").is_err());
        assert_eq!(std::fs::read(other).unwrap(), b"other\n");
    }
    #[test]
    fn sanitizes_split_lines_and_does_not_publish_an_unterminated_oversized_prefix() {
        let key = "short-fixture";
        let source = format!(
            "safe\nMASTER_KEY=suggested\n{}\n{}{}",
            key,
            "z".repeat(MAX_LINE + 3),
            key
        );
        let mut result = vec![];
        filter(
            &mut BufReader::with_capacity(3, source.as_bytes()),
            &mut result,
            &Filter {
                secrets: vec![key.to_owned()],
                fields: &["master_key"],
                omission: b"[omitted]\n",
            },
        )
        .unwrap();
        assert_eq!(
            [
                b"safe\n".as_slice(),
                b"[omitted]\n",
                b"[omitted]\n",
                b"[omitted]\n"
            ]
            .concat(),
            result
        );
    }
}
