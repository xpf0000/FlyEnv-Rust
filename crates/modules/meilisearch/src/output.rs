//! Only filtered, complete output lines are written to the module log files.
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Write},
    os::{
        fd::OwnedFd,
        unix::{
            fs::{MetadataExt, OpenOptionsExt},
            net::UnixStream,
        },
    },
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

const MAX_LINE: usize = 64 * 1024;
const OMIT: &[u8] = b"[Meilisearch diagnostic omitted]\n";

pub(super) struct Capture {
    workers: Vec<JoinHandle<()>>,
    failed: Arc<AtomicBool>,
}
impl Capture {
    pub fn open(
        root: &Path,
        out: &Path,
        err: &Path,
        key: Option<&str>,
    ) -> Result<(Self, File, File)> {
        let mut capture = Self {
            workers: Vec::new(),
            failed: Default::default(),
        };
        let stdout = capture.stream(root, out, key)?;
        let stderr = capture.stream(root, err, key)?;
        Ok((capture, stdout, stderr))
    }
    fn stream(&mut self, root: &Path, path: &Path, key: Option<&str>) -> Result<File> {
        let mut file = File::options()
            .create(true)
            .append(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        files::checked_private_file(path, root)?;
        let current = path.metadata()?;
        let opened = file.metadata()?;
        if opened.dev() != current.dev() || opened.ino() != current.ino() || opened.nlink() != 1 {
            return Err(Error::new(
                "ownership",
                "Meilisearch log file identity changed",
            ));
        }
        let (input, output) = UnixStream::pair()?;
        let key = key.map(str::to_owned);
        let failed = self.failed.clone();
        let worker = thread::Builder::new()
            .name("meilisearch-log".into())
            .spawn(move || {
                if filter(&mut BufReader::new(input), &mut file, key.as_deref()).is_err() {
                    failed.store(true, Ordering::Release);
                }
            })?;
        self.workers.push(worker);
        Ok(File::from(OwnedFd::from(output)))
    }
    pub fn check(&self) -> Result<()> {
        if self.failed.load(Ordering::Acquire) {
            Err(Error::new("logWrite", "Meilisearch log capture failed"))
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

fn filter(input: &mut impl BufRead, out: &mut impl Write, key: Option<&str>) -> io::Result<()> {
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
            let sensitive = ["--master-key", "master_key", "authorization:", "bearer "]
                .iter()
                .any(|s| lower.contains(s))
                || key.is_some_and(|secret| {
                    line.windows(secret.len())
                        .any(|bytes| bytes == secret.as_bytes())
                });
            if oversized || sensitive {
                out.write_all(OMIT)?;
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
    #[test]
    fn sanitizes_split_lines_and_does_not_publish_an_unterminated_oversized_prefix() {
        let key = "short-fixture";
        let source = format!(
            "safe\nMEILI_MASTER_KEY=suggested\n{}\n{}{}",
            key,
            "z".repeat(MAX_LINE + 3),
            key
        );
        let mut result = vec![];
        filter(
            &mut BufReader::with_capacity(3, source.as_bytes()),
            &mut result,
            Some(key),
        )
        .unwrap();
        assert_eq!([b"safe\n".as_slice(), OMIT, OMIT, OMIT].concat(), result);
    }
}
