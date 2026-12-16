use super::{Client, Error, Paths, Record, Result, Session, clip, invalid, safe_id};
use cap_std::fs::{Dir, MetadataExt as _};
use flyenv_platform::command::{Cancellation, check_active};
use serde_json::Value;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read},
    os::unix::fs::{MetadataExt as _, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

const MAX_RECORD: usize = 8 * 1024 * 1024;

fn directory(path: &Path) -> io::Result<Dir> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NONBLOCK | libc::O_NOFOLLOW_ANY)
        .open(path)
        .map(Dir::from_std_file)
}

pub(super) fn files_in(path: &Path, dirs: bool) -> Result<Vec<PathBuf>> {
    let dir = match directory(path) {
        Ok(dir) => dir,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut files = Vec::new();
    for entry in dir.entries()? {
        check_active()?;
        let Ok(entry) = entry else { continue };
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if (dirs && kind.is_dir()) || (!dirs && kind.is_file()) {
            files.push(path.join(entry.file_name()));
        }
    }
    files.sort();
    Ok(files)
}

fn open(path: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW_ANY)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(invalid());
    }
    Ok(file)
}

// Reopen the actual parent with no symlink traversal. Refuse a replaced object,
// including a linked child, before performing a descriptor-relative removal.
#[derive(Clone)]
pub(super) struct Target {
    path: PathBuf,
    dev: u64,
    ino: u64,
    directory: bool,
}
impl Target {
    fn from_meta(path: PathBuf, meta: &std::fs::Metadata) -> Self {
        Self {
            path,
            dev: meta.dev(),
            ino: meta.ino(),
            directory: meta.is_dir(),
        }
    }
    pub(super) fn database(path: &Path) -> Result<Self> {
        Ok(Self::from_meta(path.to_owned(), &open(path)?.metadata()?))
    }
    pub(super) fn folder(path: PathBuf) -> Result<Option<Self>> {
        let file = match directory(&path) {
            Ok(dir) => dir.into_std_file(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        // On a case-insensitive volume, opening an alias does not prove that
        // this exact session ID owns the directory.
        let parent = directory(path.parent().ok_or_else(invalid)?)?;
        let name = path.file_name().ok_or_else(invalid)?;
        let mut exact = false;
        for entry in parent.entries()? {
            if entry?.file_name() == name {
                exact = true;
                break;
            }
        }
        if !exact {
            return Err(invalid());
        }
        Ok(Some(Self::from_meta(path, &file.metadata()?)))
    }
    pub(super) fn matches(&self) -> Result<()> {
        let file = open(&self.path)?;
        let m = file.metadata()?;
        if (m.dev(), m.ino()) != (self.dev, self.ino) {
            return Err(invalid());
        }
        Ok(())
    }
    pub(super) fn remove(self, client: Client) -> Result<()> {
        let dir = directory(self.path.parent().ok_or_else(invalid)?)?;
        let name = self.path.file_name().ok_or_else(invalid)?;
        if client == Client::Kimi
            && !dir
                .entries()?
                .any(|entry| entry.is_ok_and(|e| e.file_name() == name))
        {
            return Err(invalid());
        }
        let meta = dir.symlink_metadata(name)?;
        if (meta.dev(), meta.ino()) != (self.dev, self.ino)
            || meta.is_symlink()
            || self.directory != meta.is_dir()
        {
            return Err(invalid());
        }
        if self.directory {
            dir.remove_dir_all(name)?;
        } else {
            if !meta.is_file() || meta.nlink() != 1 {
                return Err(invalid());
            }
            if client == Client::ClaudeCode {
                let id = self.path.file_stem().ok_or_else(invalid)?;
                if let Some(side) = Self::folder(self.path.with_file_name(id))? {
                    side.remove(client)?;
                }
            }
            dir.remove_file(name)?;
        }
        Ok(())
    }
}

// Dynamic queue, one output slot per input. Inherit host cancellation across
// scoped workers, including when all four workers are reading large transcripts.
fn ordered<T: Sync, U: Send>(
    jobs: &[T],
    run: impl Fn(&T) -> Result<U> + Sync,
) -> Result<Vec<Option<U>>> {
    let index = AtomicUsize::new(0);
    let token = Cancellation::current().unwrap_or_default();
    let mut output: Vec<Option<U>> = (0..jobs.len()).map(|_| None).collect();
    thread::scope(|scope| -> Result<()> {
        let mut workers = Vec::new();
        for _ in 0..jobs.len().min(4) {
            workers.push(thread::Builder::new().spawn_scoped(scope, || {
                token.run(|| {
                    let mut batch = Vec::new();
                    while check_active().is_ok() {
                        let i = index.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else { break };
                        if let Ok(item) = run(job) {
                            batch.push((i, item));
                        }
                    }
                    batch
                })
            })?);
        }
        for worker in workers {
            for (i, item) in worker
                .join()
                .map_err(|_| Error::new("session", "Session parser stopped"))?
            {
                output[i] = Some(item);
            }
        }
        Ok(())
    })?;
    check_active()?;
    Ok(output)
}

fn json_lines(file: File, mut consume: impl FnMut(Value)) -> Result<()> {
    let mut reader = BufReader::new(file);
    let mut line = Vec::new();
    loop {
        check_active()?;
        line.clear();
        let n = reader
            .by_ref()
            .take((MAX_RECORD + 1) as u64)
            .read_until(b'\n', &mut line)?;
        if n == 0 {
            break;
        }
        if n > MAX_RECORD {
            if !line.ends_with(b"\n") {
                reader.skip_until(b'\n')?;
            }
            continue;
        }
        if let Ok(value) = serde_json::from_slice(&line) {
            consume(value);
        }
    }
    Ok(())
}

fn update(dst: &mut String, value: &Value) {
    if let Some(s) = value.as_str().filter(|v| !v.is_empty()) {
        s.clone_into(dst);
    }
}

fn injected(s: &str) -> bool {
    let s = s.trim_start();
    s.starts_with(['#', '<'])
        || s.starts_with("AGENTS.md")
        || s.contains("<environment_context>")
        || s.contains("<permissions instructions>")
}

fn transcript(client: Client, path: &Path) -> Result<Record> {
    let file = open(path)?;
    let source = Target::from_meta(path.to_owned(), &file.metadata()?);
    let mut row = Session::default();
    let mut first = String::new();
    if client == Client::ClaudeCode {
        row.id = path
            .file_stem()
            .and_then(|v| v.to_str())
            .ok_or_else(invalid)?
            .into();
    }
    json_lines(file, |v| {
        update(&mut row.updated_at, &v["timestamp"]);
        let kind = v["type"].as_str().unwrap_or_default();
        if client == Client::ClaudeCode {
            update(&mut row.work_dir, &v["cwd"]);
            match kind {
                "ai-title" => update(&mut row.title, &v["aiTitle"]),
                "last-prompt" => update(&mut row.last_prompt, &v["lastPrompt"]),
                "user" if first.is_empty() => {
                    let msg = &v["message"]["content"];
                    if let Some(text) = msg.as_str() {
                        first = clip(text, 120);
                    } else if let Some(part) = msg
                        .as_array()
                        .and_then(|parts| parts.iter().find(|p| p["type"] == "text"))
                    {
                        first = clip(part["text"].as_str().unwrap_or_default(), 120);
                    }
                }
                _ => (),
            }
        } else {
            let p = &v["payload"];
            if kind == "session_meta" {
                update(&mut row.id, &p["id"]);
                update(&mut row.work_dir, &p["cwd"]);
            } else if kind == "response_item"
                && p["type"] == "message"
                && p["role"] == "user"
                && let Some(content) = p["content"].as_array()
            {
                for c in content {
                    if matches!(c["type"].as_str(), Some("input_text" | "text"))
                        && let Some(s) =
                            c["text"].as_str().filter(|s| !s.is_empty() && !injected(s))
                    {
                        if first.is_empty() {
                            first = clip(s, 80);
                        }
                        row.last_prompt = clip(s, 120);
                    }
                }
            }
        }
    })?;
    if row.title.is_empty() {
        row.title = if first.is_empty() {
            row.id.clone()
        } else {
            clip(&first, 80)
        };
    }
    if row.last_prompt.is_empty() {
        row.last_prompt = first;
    }
    Ok(Record {
        row,
        source: Some(source),
    })
}

fn kimi_index(paths: &Paths) -> HashMap<String, String> {
    let mut dirs = HashMap::new();
    if let Ok(file) = open(&paths.data.join("session_index.jsonl")) {
        let _ = json_lines(file, |v| {
            if let Some(id) = v["sessionId"].as_str() {
                dirs.insert(id.into(), v["workDir"].as_str().unwrap_or_default().into());
            }
        });
    }
    dirs
}

fn kimi(path: &Path, dirs: &HashMap<String, String>) -> Result<Record> {
    let id = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|id| safe_id(id) && *id != ".DS_Store")
        .ok_or_else(invalid)?;
    // files_in already enumerated this exact name. Reopening the parent for
    // every row would turn a bucket scan into a quadratic directory walk.
    let source = Target::from_meta(
        path.to_owned(),
        &directory(path)?.into_std_file().metadata()?,
    );
    let mut row = Session {
        id: id.into(),
        title: id.into(),
        work_dir: dirs.get(id).cloned().unwrap_or_default(),
        ..Default::default()
    };
    if let Ok(file) = open(&path.join("state.json"))
        && file.metadata()?.len() <= MAX_RECORD as u64
        && let Ok(state) = serde_json::from_reader::<_, Value>(file.take(MAX_RECORD as u64 + 1))
    {
        update(&mut row.title, &state["title"]);
        update(&mut row.last_prompt, &state["lastPrompt"]);
        update(&mut row.updated_at, &state["lastActive"]);
        update(&mut row.updated_at, &state["updatedAt"]);
    }
    Ok(Record {
        row,
        source: Some(source),
    })
}

fn transcripts(path: &Path) -> Result<Vec<PathBuf>> {
    Ok(files_in(path, false)?
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
        .collect())
}

pub(super) fn scan(client: Client, paths: &Paths) -> Result<Vec<Record>> {
    let mut jobs = Vec::new();
    match client {
        Client::Kimi => {
            let dirs = kimi_index(paths);
            for bucket in files_in(&paths.data.join("sessions"), true)? {
                jobs.extend(files_in(&bucket, true).unwrap_or_default());
            }
            let rows = ordered(&jobs, |path| kimi(path, &dirs))?;
            return Ok(rows.into_iter().flatten().collect());
        }
        Client::ClaudeCode => {
            for project in files_in(&paths.data.join("projects"), true)? {
                jobs.extend(transcripts(&project).unwrap_or_default());
            }
        }
        Client::Codex => {
            let mut stack = vec![paths.data.join("sessions")];
            while let Some(path) = stack.pop() {
                check_active()?;
                jobs.extend(transcripts(&path).unwrap_or_default());
                stack.extend(files_in(&path, true).unwrap_or_default().into_iter().rev());
            }
        }
        _ => return Err(invalid()),
    }
    Ok(ordered(&jobs, |path| transcript(client, path))?
        .into_iter()
        .flatten()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    #[test]
    fn ordered_workers_peak_at_four_and_keep_failed_slots() -> Result<()> {
        let barrier = Barrier::new(4);
        let current = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let jobs = (0..9).collect::<Vec<_>>();
        let rows = ordered(&jobs, |&i| {
            let active = current.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(active, Ordering::SeqCst);
            if i < 4 {
                barrier.wait();
            }
            current.fetch_sub(1, Ordering::SeqCst);
            if i == 2 { Err(invalid()) } else { Ok(i) }
        })?;
        assert_eq!(peak.load(Ordering::SeqCst), 4);
        assert_eq!(
            rows,
            vec![
                Some(0),
                Some(1),
                None,
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                Some(7),
                Some(8)
            ]
        );
        Ok(())
    }

    #[test]
    fn scoped_worker_inherits_admission_cancellation() {
        let token = Cancellation::default();
        token.run(|| {
            let result = ordered(&[()], |_| {
                let inherited = Cancellation::current().ok_or_else(invalid)?;
                inherited.cancel();
                check_active().map_err(Error::from)
            });
            assert!(result.is_err());
            assert!(check_active().is_err());
        });
        assert!(check_active().is_ok());
    }
}
