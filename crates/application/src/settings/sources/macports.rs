//! The two configuration writes are independent. The UI can select a catalog
//! URL and an opaque snapshot, never a destination, command or sudo argument.
use super::error;
use flyenv_core::package_manager::catalog::locate;
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    sync::LazyLock,
    time::{Duration, Instant},
};

const DIR: &str = "/opt/local/etc/macports";
const FILES: [&str; 2] = ["sources.conf", "macports.conf"];
const OWNER: &str = "settings.macPortsApply";
const APPLY: &str = r#"
: > "$1" || exit 1
status=0
apply_file() {
  if /usr/bin/sudo /usr/bin/install -o root -g wheel -m 644 "$3" "$4"; then
    printf '%s:completed\n' "$2" >> "$1" || status=1
  else
    printf '%s:failed\n' "$2" >> "$1"
    status=1
  fi
}
apply_file "$1" 0 "$2" "$3"
apply_file "$1" 1 "$4" "$5"
exit "$status"
"#;

#[derive(Deserialize, Serialize)]
struct Mirror {
    key: String,
    url: String,
    #[serde(skip_serializing)]
    server: String,
    #[serde(skip_serializing)]
    directory: String,
}

fn sources() -> Result<&'static [Mirror; 14]> {
    static SOURCES: LazyLock<serde_json::Result<[Mirror; 14]>> =
        LazyLock::new(|| serde_json::from_str(include_str!("macports.json")));
    SOURCES.as_ref().map_err(error)
}

fn default_line() -> Result<&'static Regex> {
    static LINE: LazyLock<std::result::Result<Regex, regex::Error>> =
        LazyLock::new(|| Regex::new(r"(?m)^\s*rsync://.*\[default\]$"));
    LINE.as_ref().map_err(error)
}

#[derive(Serialize)]
pub(super) struct Status {
    available: bool,
    current: &'static str,
    items: &'static [Mirror],
}

// JavaScript multiline expressions treat CR and LF as separate anchors.
// Keep a character-aligned search copy so unmatched bytes retain their original
// line endings, including those between comments in a CRLF document.
fn line_markers(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['\r', '\u{2028}', '\u{2029}']) {
        return text.into();
    }
    text.replace(['\r', '\u{2028}', '\u{2029}'], "\n").into()
}

fn without_lines(pattern: &Regex, text: &str) -> String {
    let markers = line_markers(text);
    let mut output = String::with_capacity(text.len());
    let mut original = text.chars();
    let mut from = 0;
    for range in pattern.find_iter(&markers) {
        let keep = markers[from..range.start()].chars().count();
        output.extend(original.by_ref().take(keep));
        for _ in range.as_str().chars() {
            original.next();
        }
        from = range.end();
    }
    output.push_str(original.as_str());
    output
}

fn detect(text: &str) -> Result<&'static str> {
    let items = sources()?;
    let markers = line_markers(text);
    let url = default_line()?
        .find(&markers)
        .map(|line| line.as_str().trim_end_matches("[default]").trim());
    Ok(items
        .iter()
        .find(|item| Some(item.url.as_str()) == url)
        .unwrap_or(&items[0])
        .url
        .as_str())
}

pub(super) fn current() -> Result<Status> {
    let available = locate(PackageSource::Port, false)?.is_some();
    let text = fs::read_to_string(Path::new(DIR).join(FILES[0])).unwrap_or_default();
    Ok(Status {
        available,
        current: detect(&text)?,
        items: sources()?,
    })
}

#[derive(Clone, Serialize)]
struct Config {
    path: String,
    content: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Selection {
    source: String,
    previous_token: Option<String>,
}

#[derive(Clone, Serialize)]
pub(super) struct Preview {
    token: String,
    files: [Config; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Apply {
    token: String,
    cols: u16,
    rows: u16,
    resume_only: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    token: String,
    interrupted: bool,
}

#[derive(Clone, Serialize)]
struct Outcome {
    path: String,
    status: &'static str,
}

#[derive(Clone, Serialize)]
pub(super) struct Report {
    completed: bool,
    outcomes: [Outcome; 2],
}

pub(super) struct Snapshot {
    preview: Preview,
    directory: tempfile::TempDir,
    session: Option<u64>,
}

fn generate(dir: &Path, source: &str) -> Result<[Config; 2]> {
    let mirror = sources()?
        .iter()
        .find(|item| item.url == source)
        .ok_or_else(|| error("Unknown MacPorts mirror"))?;
    let [sources, config] = FILES.map(|file| dir.join(file));
    let read = |path: &Path| -> Result<String> {
        if path.is_symlink() || !path.is_file() {
            return Err(error(format!("Invalid configuration: {}", path.display())));
        }
        fs::read_to_string(path).map_err(error)
    };
    let source_text = read(&sources)?;
    let config_text = read(&config)?;
    let first = format!(
        "{}\n{} [default]\n",
        without_lines(default_line()?, &source_text).trim(),
        mirror.url
    );
    let sync = Regex::new(r"(?m)^\s*rsync_(?:server|dir)\s.*$").map_err(error)?;
    let mut second = without_lines(&sync, &config_text).trim().to_owned();
    if !mirror.server.is_empty() {
        second.push_str(&format!(
            "\nrsync_server {}\nrsync_dir {}",
            mirror.server, mirror.directory
        ));
    }
    second.push('\n');
    Ok([
        Config {
            path: sources.display().to_string(),
            content: first,
        },
        Config {
            path: config.display().to_string(),
            content: second,
        },
    ])
}

fn prepare(dir: &Path, source: &str, start: Instant) -> Result<Snapshot> {
    let preview = Preview {
        token: uuid::Uuid::new_v4().to_string(),
        files: generate(dir, source)?,
    };
    materialize(preview, start)
}

fn materialize(preview: Preview, start: Instant) -> Result<Snapshot> {
    let directory = tempfile::Builder::new()
        .prefix("flyenv-macports-")
        .tempdir()
        .map_err(error)?;
    for (name, file) in FILES.iter().zip(&preview.files) {
        fs::write(directory.path().join(name), &file.content).map_err(error)?;
    }
    flyenv_platform::command::check_active()?;
    if start.elapsed() >= Duration::from_secs(30) {
        return Err(error("MacPorts source preview timed out"));
    }
    Ok(Snapshot {
        directory,
        preview,
        session: None,
    })
}

fn outcomes(preview: &Preview, text: &str, exit_code: Option<u32>) -> Report {
    let outcomes = std::array::from_fn(|i| {
        let mut status = "unknown";
        for line in text.lines() {
            if line == format!("{i}:completed") {
                status = "completed"
            }
            if line == format!("{i}:failed") {
                status = "failed"
            }
        }
        Outcome {
            path: preview.files[i].path.clone(),
            status,
        }
    });
    Report {
        completed: exit_code == Some(0) && outcomes.iter().all(|item| item.status == "completed"),
        outcomes,
    }
}

fn terminal_error(message: String) -> Error {
    Error::new("terminal", message)
}

#[derive(Default)]
pub(super) struct Controller {
    snapshot: Option<Snapshot>,
    // A timed-out bridge reply must not invalidate the preview still on
    // screen. Keep only its bytes, never another directory or a running PTY.
    previous: Option<Preview>,
    last_report: Option<(String, Report)>,
}

impl Controller {
    pub(super) fn preview(&mut self, selection: Selection) -> Result<&Preview> {
        if self.snapshot.as_ref().is_some_and(|s| s.session.is_some()) {
            return Err(error("MacPorts busy"));
        }
        let start = Instant::now();
        if locate(PackageSource::Port, false)?.is_none() {
            return Err(error("MacPorts unavailable"));
        }
        let snapshot = prepare(Path::new(DIR), &selection.source, start)?;
        Ok(self.replace(snapshot, selection.previous_token.as_deref()))
    }

    fn replace(&mut self, snapshot: Snapshot, visible: Option<&str>) -> &Preview {
        let replaced = self.snapshot.take().map(|s| s.preview);
        self.previous = replaced
            .into_iter()
            .chain(self.previous.take())
            .find(|preview| Some(preview.token.as_str()) == visible);
        self.last_report = None;
        &self.snapshot.insert(snapshot).preview
    }

    fn activate(&mut self, token: &str) -> Result<()> {
        if self.snapshot.as_ref().is_some_and(|s| s.session.is_some()) {
            return Err(error("MacPorts busy"));
        }
        if let Some(visible) = self
            .previous
            .as_ref()
            .filter(|preview| preview.token == token)
        {
            // Restore the exact reviewed bytes even if the live config changed.
            self.snapshot = Some(materialize(visible.clone(), Instant::now())?);
        }
        self.selected(token)?;
        self.previous = None;
        Ok(())
    }

    fn selected(&mut self, token: &str) -> Result<&mut Snapshot> {
        self.snapshot
            .as_mut()
            .filter(|s| s.preview.token == token)
            .ok_or_else(|| error("Unknown MacPorts preview"))
    }

    pub(super) fn apply(&mut self, manager: &TerminalManager, op: Apply) -> Result<Opened> {
        if !op.resume_only {
            self.activate(&op.token)?;
        }
        let snapshot = self.selected(&op.token)?;
        let options = SessionOptions {
            namespace: Some("settings".into()),
            key: format!("macports-source-{}", op.token),
            cols: op.cols,
            rows: op.rows,
            mode: if op.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        if let Some(opened) = manager.existing(&options, OWNER).map_err(terminal_error)? {
            if op.resume_only && snapshot.session == Some(opened.id) {
                return Ok(opened);
            }
            return Err(error("MacPorts busy"));
        }
        if op.resume_only {
            return Err(terminal_error("terminal.session_missing".into()));
        }
        if snapshot.session.is_some() {
            return Err(error("MacPorts busy"));
        }
        let root = snapshot.directory.path();
        let result = root.join("apply-results.txt");
        if result.exists() {
            fs::remove_file(&result).map_err(error)?;
        }
        let mut args = vec![
            "-c".into(),
            APPLY.into(),
            "flyenv-macports".into(),
            result.display().to_string(),
        ];
        for (name, file) in FILES.iter().zip(&snapshot.preview.files) {
            let copy = root.join(name);
            if copy.is_symlink() || fs::read_to_string(&copy).map_err(error)? != file.content {
                return Err(error("MacPorts snapshot changed"));
            }
            args.extend([copy.display().to_string(), file.path.clone()]);
        }
        let command = CommandSpec {
            program: Program::Executable {
                path: "/bin/sh".into(),
                args,
            },
            cwd: Some("/".into()),
            ..Default::default()
        };
        let opened = manager
            .reserve_interactive(options, OWNER, command)
            .map_err(terminal_error)?
            .launch(|| flyenv_platform::command::check_active().map_err(|e| e.to_string()))
            .map_err(terminal_error)?;
        snapshot.session = Some(opened.id);
        self.last_report = None;
        Ok(opened)
    }

    pub(super) fn report(&mut self, manager: &TerminalManager, request: Receipt) -> Result<Report> {
        if let Some((token, report)) = &self.last_report
            && token == &request.token
        {
            return Ok(report.clone());
        }
        let snapshot = self.selected(&request.token)?;
        let Some(id) = snapshot.session else {
            if request.interrupted {
                // The connection failed before either open was acknowledged.
                // Never reuse receipts from an earlier attempt.
                return Ok(outcomes(&snapshot.preview, "", None));
            }
            return Err(error("No MacPorts application in progress"));
        };
        let exit_code = match manager.read(id, u64::MAX) {
            Ok(batch) if !request.interrupted && !batch.finished => {
                return Err(error("MacPorts busy"));
            }
            Err(ref message) if message == "terminal.session_missing" => None,
            _ => match manager.close(id) {
                Ok(result)
                    if !request.interrupted && !result.canceled && result.error.is_none() =>
                {
                    result.code
                }
                Ok(_) => None,
                Err(message) if manager.running(id).map_err(terminal_error)?.is_some() => {
                    return Err(terminal_error(message));
                }
                Err(_) => None,
            },
        };
        snapshot.session = None;
        let text = fs::read_to_string(snapshot.directory.path().join("apply-results.txt"))
            .unwrap_or_default();
        let report = outcomes(&snapshot.preview, &text, exit_code);
        if report.completed {
            self.snapshot = None;
        }
        self.last_report = Some((request.token, report.clone()));
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn fixture(dir: &Path) {
        fs::write(
            dir.join(FILES[0]),
            format!(
                "# keep\n  {} [default]\n{} [default]\n",
                sources().unwrap()[2].url,
                sources().unwrap()[3].url
            ),
        )
        .unwrap();
        fs::write(
            dir.join(FILES[1]),
            "# keep\nrsync_server old\nrsync_dir old\n",
        )
        .unwrap();
    }

    #[test]
    fn unicode_line_separators_keep_the_surrounding_multibyte_text_intact() {
        for separator in ['\u{2028}', '\u{2029}'] {
            let url = &sources().unwrap()[3].url;
            let initial = format!("# 注释{separator}{url} [default]{separator}# 结尾");
            assert_eq!(detect(&initial).unwrap(), url.as_str());
            assert_eq!(
                without_lines(default_line().unwrap(), &initial),
                format!("# 注释{separator}{separator}# 结尾")
            );
            let sync = Regex::new(r"(?m)^\s*rsync_(?:server|dir)\s.*$").unwrap();
            assert_eq!(
                without_lines(
                    &sync,
                    &format!("rsync_server{separator}old{separator}# 保留")
                ),
                format!("{separator}# 保留")
            );
        }
    }

    #[test]
    fn windows_line_endings_preserve_comments_and_replace_every_default_once() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let sources = sources().unwrap();
        let old = format!(
            "# first\r\n{} [default]\r\n# next\r\n  {} [default]\r\n",
            sources[2].url, sources[3].url
        );
        fs::write(dir.join(FILES[0]), &old).unwrap();
        fs::write(
            dir.join(FILES[1]),
            "# kept\r\nrsync_server old\r\nrsync_dir old\r\n# last\r\n",
        )
        .unwrap();
        assert_eq!(detect(&old).unwrap(), sources[2].url);
        let [a, b] = generate(dir, &sources[4].url).unwrap();
        assert_eq!(
            a.content,
            format!("# first\r\r\n# next\n{} [default]\n", sources[4].url)
        );
        assert_eq!(
            b.content,
            format!(
                "# kept\r\r\r\n# last\nrsync_server {}\nrsync_dir {}\n",
                sources[4].server, sources[4].directory
            )
        );
        assert_eq!(fs::read_to_string(dir.join(FILES[0])).unwrap(), old);
    }

    #[test]
    fn preview_all_sources_without_modifying_targets_and_replace_only_a_complete_pair() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fixture(dir);
        let read = || FILES.map(|name| fs::read_to_string(dir.join(name)).unwrap());
        let before = read();
        assert_eq!(sources().unwrap().len(), 14);
        assert_eq!(detect(&before[0]).unwrap(), sources().unwrap()[2].url);
        assert_eq!(
            detect("rsync://unknown [default]").unwrap(),
            sources().unwrap()[0].url
        );
        let first = prepare(dir, &sources().unwrap()[0].url, Instant::now()).unwrap();
        assert!(prepare(dir, "rsync://unknown", Instant::now()).is_err());
        assert!(
            prepare(
                dir,
                &sources().unwrap()[0].url,
                Instant::now() - Duration::from_secs(31)
            )
            .is_err()
        );
        for source in sources().unwrap().iter() {
            let prepared = prepare(dir, &source.url, Instant::now()).unwrap();
            let [sources, config] = &prepared.preview.files;
            assert_eq!(
                sources.content,
                format!("# keep\n{} [default]\n", source.url)
            );
            if source.server.is_empty() {
                assert_eq!(config.content, "# keep\n");
            } else {
                assert_eq!(
                    config.content,
                    format!(
                        "# keep\nrsync_server {}\nrsync_dir {}\n",
                        source.server, source.directory
                    )
                );
            }
            for (index, file) in prepared.preview.files.iter().enumerate() {
                assert_eq!(
                    fs::read_to_string(prepared.directory.path().join(FILES[index])).unwrap(),
                    file.content
                );
            }
            assert_ne!(prepared.preview.token, first.preview.token);
        }
        assert_eq!(read(), before);
        fs::remove_file(dir.join(FILES[1])).unwrap();
        assert!(prepare(dir, &sources().unwrap()[1].url, Instant::now()).is_err());
        let prior = first.directory.path().to_owned();
        assert!(prior.join(FILES[1]).is_file());
        drop(first);
        assert!(!prior.exists());
    }

    #[test]
    fn lost_preview_replies_keep_only_the_visible_snapshot_and_release_it_on_shutdown() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fixture(dir);
        let app = crate::AppContext::open(dir.join("app")).unwrap();
        let snapshot =
            |index: usize| prepare(dir, &sources().unwrap()[index].url, Instant::now()).unwrap();
        let final_path = {
            let mut controller = app.sources.ports.lock().unwrap();
            let initial = snapshot(0);
            let mut path = initial.directory.path().to_owned();
            let visible = controller.replace(initial, None).clone();
            fs::write(dir.join(FILES[0]), "# live file changed").unwrap();
            let mut lost = vec![];
            for index in [1, 2] {
                let next = snapshot(index);
                let replacement = next.directory.path().to_owned();
                lost.push(controller.replace(next, Some(&visible.token)).token.clone());
                assert!(!path.exists());
                assert!(replacement.is_dir());
                path = replacement;
            }
            assert!(controller.activate("unknown").is_err());
            assert!(controller.activate(&lost[0]).is_err());
            controller.activate(&visible.token).unwrap();
            assert!(!path.exists());
            let restored = controller.selected(&visible.token).unwrap();
            let restored_path = restored.directory.path().to_owned();
            for (name, file) in FILES.iter().zip(&visible.files) {
                assert_eq!(
                    fs::read_to_string(restored_path.join(name)).unwrap(),
                    file.content
                );
            }
            for token in lost {
                assert!(controller.activate(&token).is_err());
            }
            let next = controller
                .replace(snapshot(3), Some(&visible.token))
                .token
                .clone();
            assert!(!restored_path.exists());
            controller.activate(&next).unwrap();
            assert!(controller.activate(&visible.token).is_err());
            controller
                .selected(&next)
                .unwrap()
                .directory
                .path()
                .to_owned()
        };
        assert!(final_path.is_dir());
        app.shutdown().unwrap();
        assert!(!final_path.exists());
        let closed = app.sources.ports.lock().unwrap();
        assert!(closed.previous.is_none() && closed.snapshot.is_none());
        assert_eq!(
            fs::read_to_string(dir.join(FILES[0])).unwrap(),
            "# live file changed"
        );
    }

    #[test]
    fn lost_terminal_and_lost_receipt_do_not_lock_or_replay_a_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        fixture(temp.path());
        let manager = TerminalManager::default();
        for lost in [true, false] {
            let mut snapshot =
                prepare(temp.path(), &sources().unwrap()[0].url, Instant::now()).unwrap();
            let token = snapshot.preview.token.clone();
            let directory = snapshot.directory.path().to_owned();
            let file = directory.join("apply-results.txt");
            let spec = CommandSpec {
                program: Program::Executable {
                    path: "/bin/sh".into(),
                    args: vec![
                        "-c".into(),
                        r#"printf '0:completed\n1:completed\n' > "$1""#.into(),
                        "unprivileged-receipt".into(),
                        file.display().to_string(),
                    ],
                },
                ..Default::default()
            };
            let opened = manager
                .reserve_interactive(SessionOptions::new(&token), OWNER, spec)
                .unwrap()
                .launch(|| Ok(()))
                .unwrap();
            snapshot.session = Some(opened.id);
            let deadline = Instant::now() + Duration::from_secs(5);
            while !manager.read(opened.id, u64::MAX).unwrap().finished {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(10));
            }
            if lost {
                manager.close(opened.id).unwrap();
            }
            let mut controller = Controller {
                snapshot: Some(snapshot),
                ..Default::default()
            };
            let receipt = || Receipt {
                token: token.clone(),
                interrupted: false,
            };
            for _ in 0..2 {
                let report = controller.report(&manager, receipt()).unwrap();
                assert_eq!(report.completed, !lost);
                assert!(
                    report
                        .outcomes
                        .iter()
                        .all(|outcome| outcome.status == "completed")
                );
            }
            assert_eq!(directory.exists(), lost);
            assert!(
                controller
                    .snapshot
                    .as_ref()
                    .is_none_or(|snapshot| snapshot.session.is_none())
            );
            assert!(manager.running(opened.id).unwrap().is_none());
        }
    }

    #[test]
    fn apply_uses_the_preview_and_requires_two_receipts_and_a_successful_exit() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fixture(dir);
        let snapshot = prepare(dir, &sources().unwrap()[4].url, Instant::now()).unwrap();
        let preview = &snapshot.preview;
        let copies = snapshot.directory.path();
        let result = copies.join("results");
        // Keep this test unprivileged. Only the original file operands and
        // the status/receipt protocol run, all under the isolated test root.
        let local = APPLY.replace(
            "/usr/bin/sudo /usr/bin/install -o root -g wheel",
            "/usr/bin/install",
        );
        assert!(!local.contains("sudo"));
        let install = || {
            Command::new("/bin/sh")
                .args(["-c", &local, "fixture"])
                .arg(&result)
                .arg(copies.join(FILES[0]))
                .arg(dir.join(FILES[0]))
                .arg(copies.join(FILES[1]))
                .arg(dir.join(FILES[1]))
                .output()
                .unwrap()
                .status
                .success()
        };
        let receipts = || fs::read_to_string(&result).unwrap();
        assert!(install());
        assert!(outcomes(preview, &receipts(), Some(0)).completed);
        assert!(!outcomes(preview, &receipts(), Some(1)).completed);
        for (i, name) in FILES.iter().enumerate() {
            assert_eq!(
                fs::read_to_string(dir.join(name)).unwrap(),
                preview.files[i].content
            );
        }
        fs::remove_file(copies.join(FILES[0])).unwrap();
        fs::write(dir.join(FILES[1]), "must be replaced").unwrap();
        assert!(!install());
        let report = outcomes(preview, &receipts(), Some(1));
        assert!(!report.completed);
        assert_eq!(
            report.outcomes.map(|row| row.status),
            ["failed", "completed"]
        );
        assert_eq!(
            fs::read_to_string(dir.join(FILES[1])).unwrap(),
            preview.files[1].content
        );
        let partial = outcomes(preview, "0:completed\nunrecognized", Some(0));
        assert!(!partial.completed);
        assert_eq!(partial.outcomes[1].status, "unknown");
        assert!(copies.is_dir());
    }
}
