use super::*;

#[derive(PartialEq)]
enum Stage {
    Started,
    Database,
    Metadata,
    Listening,
    Closed,
}

// A glog prefix has an info date, time, thread ID and a source location.
// Free-form diagnostics and log messages quoting an earlier boot are not evidence.
fn record(line: &str) -> Option<(u64, &str, &str)> {
    let (header, message) = line.trim_end().split_once("] ")?;
    let mut fields = header.split_ascii_whitespace();
    let (level, date) = fields.next()?.split_at_checked(1)?;
    let time = fields.next()?;
    let thread = fields.next()?.parse::<u64>().ok()?;
    let (source, number) = fields.next()?.split_once(':')?;
    if level != (if source == "storage.h" { "W" } else { "I" })
        || fields.next().is_some()
        || thread == 0
        || number.parse::<u32>().is_err()
        || date.len() != 8
        || !date.bytes().all(|b| b.is_ascii_digit())
        || time.len() != 15
        || !time.bytes().enumerate().all(|(i, b)| match i {
            2 | 5 => b == b':',
            8 => b == b'.',
            _ => b.is_ascii_digit(),
        })
    {
        return None;
    }
    Some((thread, source, message))
}

pub(super) fn last_writer(mut log: impl BufRead, data: &Path) -> Result<Option<String>> {
    let mut line = Vec::new();
    let mut writer = None;
    let mut split = SplitEvidence::new(data)?;
    let db = data.join("db");
    let meta = data.join("meta");
    loop {
        line.clear();
        // Cap the allocation even for an unbounded file. Do not trust a
        // previous success after an incomplete or unreadable boot record.
        if log.by_ref().take(8192).read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if !line.ends_with(b"\n") {
            if log.skip_until(b'\n')? == 0 {
                return Ok(None);
            }
            writer = None;
            continue;
        }
        let Ok(text) = std::str::from_utf8(&line) else {
            writer = None;
            continue;
        };
        let Some((id, source, message)) = record(text) else {
            continue;
        };
        if source == "typesense_server_utils.cpp"
            && let Some(release) = message.strip_prefix("Starting Typesense ")
        {
            split = SplitEvidence::new(data)?;
            writer = Some((id, release.to_owned(), Stage::Started));
            continue;
        }
        let Some((thread, _, stage)) = writer.as_mut() else {
            continue;
        };
        if *stage == Stage::Closed {
            // A later partial session must not inherit an older release,
            // even when the new engine started on a different thread.
            if (source == "storage.h" && message.starts_with("Removed "))
                || (source == "raft_meta.cpp"
                    && message.starts_with("Loaded single stable meta, path "))
                || (source == "store.cpp"
                    && message.starts_with("Initializing DB by opening state dir: "))
                || (source == "http_server.cpp"
                    && message.starts_with("Typesense has started listening on port "))
                || (source == "typesense_server_utils.cpp" && message == "Bye.")
            {
                writer = None;
            }
            continue;
        }
        if *stage == Stage::Listening
            && let Some(proof) = split.as_mut()
        {
            if id != *thread
                && source == "store.cpp"
                && message
                    .strip_prefix("Initializing DB by opening state dir: ")
                    .map(Path::new)
                    == Some(&db)
                && proof.worker.is_none()
            {
                proof.worker = Some(id);
            }
            if !proof.accept(id, source, message) {
                writer = None;
                continue;
            }
        }
        if id != *thread {
            // Background compaction can reopen db on a separate thread.
            continue;
        }
        if source == "store.cpp"
            && let Some(path) = message.strip_prefix("Initializing DB by opening state dir: ")
        {
            match stage {
                Stage::Started if Path::new(path) == db => *stage = Stage::Database,
                Stage::Database if Path::new(path) == meta => *stage = Stage::Metadata,
                _ => writer = None,
            }
        } else if source == "http_server.cpp"
            && *stage == Stage::Metadata
            && message
                .strip_prefix("Typesense has started listening on port ")
                .is_some_and(|s| s.parse::<u16>().is_ok_and(|p| p != 0))
        {
            *stage = Stage::Listening;
        } else if source == "typesense_server_utils.cpp" && message == "Bye." {
            if *stage == Stage::Listening && split.as_ref().is_none_or(|proof| proof.loaded) {
                *stage = Stage::Closed;
            } else {
                writer = None;
            }
        }
    }
    Ok(match writer {
        Some((_, release, Stage::Closed)) => Some(release),
        _ => None,
    })
}

// The Raft worker reports all three stripped paths, then the directory
// it really loaded. Bind those lines to its db open in this boot only.
struct SplitEvidence {
    worker: Option<u64>,
    warnings: std::vec::IntoIter<String>,
    target: String,
    loaded: bool,
}

impl SplitEvidence {
    fn new(data: &Path) -> Result<Option<Self>> {
        let Some(side) = sibling(data)? else {
            return Ok(None);
        };
        let spaces = data
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .filter(|&&byte| byte == b' ')
            .count();
        let warnings = ["log", "snapshot", "meta"].map(|name| {
            format!(
                "Removed {spaces} spaces from \x60{}'",
                data.join("state").join(name).display()
            )
        });
        Ok(Some(Self {
            worker: None,
            warnings: Vec::from(warnings).into_iter(),
            target: format!(
                "Loaded single stable meta, path {} term ",
                side.join("state/meta").display()
            ),
            loaded: false,
        }))
    }

    fn accept(&mut self, id: u64, source: &str, message: &str) -> bool {
        if source == "storage.h" && message.starts_with("Removed ") {
            return Some(id) == self.worker && self.warnings.next().as_deref() == Some(message);
        }
        if source == "raft_meta.cpp" && message.starts_with("Loaded single stable meta, path ") {
            if self.loaded
                || self.worker != Some(id)
                || self.warnings.len() != 0
                || !message
                    .strip_prefix(&self.target)
                    .and_then(|v| v.split_ascii_whitespace().next())
                    .is_some_and(|n| n.parse::<u64>().is_ok())
            {
                return false;
            }
            self.loaded = true;
        }
        true
    }
}
