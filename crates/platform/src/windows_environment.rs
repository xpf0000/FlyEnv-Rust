//! Windows environment shared by the editor, command bindings and new shells.
//! Read immutable system/user snapshots separately from the unexpanded HKLM
//! Path used for optimistic writes. A write invalidates the cache synchronously.
#[cfg(windows)]
mod native;
#[cfg(windows)]
pub use native::{ShellUser, notify, raw_path, shell_user};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

type Values = HashMap<String, String>;
type Entry = Arc<OnceLock<(Arc<Values>, Instant)>>;
#[derive(Default)]
struct Cache(Mutex<Option<Entry>>);

impl Cache {
    fn invalidate(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn snapshot(&self, mut read: impl FnMut() -> (Values, Duration)) -> Arc<Values> {
        loop {
            let entry = {
                let mut current = self.0.lock().unwrap_or_else(|e| e.into_inner());
                if current
                    .as_ref()
                    .and_then(|e| e.get())
                    .is_some_and(|(_, until)| *until <= Instant::now())
                {
                    *current = None;
                }
                current.get_or_insert_with(Entry::default).clone()
            };
            let (values, _) = entry.get_or_init(|| {
                let (values, ttl) = read();
                (Arc::new(values), Instant::now() + ttl)
            });
            // A writer can invalidate an in-flight request. Readers on
            // the old generation join the new one, including the initiator.
            if self
                .0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, &entry))
            {
                return values.clone();
            }
        }
    }
}

#[cfg(windows)]
static CACHE: Cache = Cache(Mutex::new(None));

#[cfg(windows)]
pub fn invalidate() {
    CACHE.invalidate()
}

#[cfg(windows)]
pub fn snapshot() -> Arc<HashMap<String, String>> {
    CACHE.snapshot(native::read)
}

#[cfg(any(test, windows))]
pub fn registry_output(text: &str) -> Option<String> {
    // Match "Path    REG_EXPAND_SZ    <value>" without trimming the value.
    for line in text.lines() {
        let Some((key, rest)) = line.trim_start().split_once(char::is_whitespace) else {
            continue;
        };
        if !key.eq_ignore_ascii_case("path") {
            continue;
        }
        let metadata = rest.trim_start();
        let Some((kind, _)) = metadata.split_once(char::is_whitespace) else {
            continue;
        };
        if !kind.to_ascii_uppercase().starts_with("REG_") {
            continue;
        }
        let suffix = &metadata[kind.len()..];
        if let Some(data) = suffix.strip_prefix("    ") {
            return Some(data.into());
        }
        if suffix.starts_with('\t') {
            return Some(suffix.trim_start_matches('\t').into());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    #[test]
    fn raw_registry_fallback_preserves_whitespace() {
        assert_eq!(
            registry_output("Header\r\n    Path    REG_EXPAND_SZ      C:\\UseMe;  \r\n"),
            Some("  C:\\UseMe;  ".into())
        );
        assert_eq!(registry_output("Path\tREG_SZ\t\t"), Some(String::new()));
        assert_eq!(registry_output("Path     REG_SZ"), None);
    }
    #[test]
    fn invalidation_does_not_wait_for_old_snapshot_or_publish_it_again() {
        let cache = Arc::new(Cache::default());
        let (started, waiting) = channel();
        let (release, paused) = channel();
        let worker = cache.clone();
        let old = std::thread::spawn(move || {
            worker.snapshot(|| {
                started.send(()).unwrap();
                paused.recv().unwrap();
                (
                    Values::from([("path".into(), "old".into())]),
                    Duration::from_secs(30),
                )
            })
        });
        waiting.recv().unwrap();
        cache.invalidate();
        let current = cache.snapshot(|| {
            (
                Values::from([("path".into(), "new".into())]),
                Duration::from_secs(30),
            )
        });
        release.send(()).unwrap();
        assert!(Arc::ptr_eq(&old.join().unwrap(), &current));
        assert!(Arc::ptr_eq(
            &cache.snapshot(|| panic!("unnecessary reload")),
            &current
        ));
        cache.invalidate();
        assert!(
            cache
                .snapshot(|| (Values::new(), Duration::ZERO))
                .is_empty()
        );
        assert_eq!(
            cache.snapshot(|| (
                Values::from([("path".into(), "fresh".into())]),
                Duration::from_secs(5)
            ))["path"],
            "fresh"
        );
    }
}
