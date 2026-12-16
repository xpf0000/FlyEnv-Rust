//! Flutter tools use fixed argument vectors. The command line is display text only.
use super::InterpreterModule;
use flyenv_platform::command::{catalog_output, command_output};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

#[derive(Serialize, Default)]
struct Summary {
    total: u32,
    ok: u32,
    warning: u32,
    error: u32,
    unknown: u32,
}

#[derive(Serialize)]
struct Item {
    status: &'static str,
    title: String,
    details: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Doctor {
    ok: bool,
    message: String,
    flutter_bin: PathBuf,
    source: &'static str,
    items: Vec<Item>,
    summary: Summary,
    raw: String,
}

fn parse(text: &str) -> (Vec<Item>, Summary) {
    let mut rows: Vec<Item> = Vec::new();
    let mut summary = Summary::default();
    for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let Some((mark, title)) = line
            .strip_prefix('[')
            .and_then(|s| s.split_once(']'))
            .filter(|(mark, title)| !mark.is_empty() && title.starts_with(char::is_whitespace))
        else {
            if let Some(prev) = rows.last_mut() {
                prev.details.push(line.to_owned())
            }
            continue;
        };
        let mark = mark.to_ascii_lowercase();
        let status = if mark.contains(['√', '✓']) || mark.contains("ok") {
            "ok"
        } else if mark.contains('!') {
            "warning"
        } else if mark.contains(['x', '✗', '×']) || mark.contains("fail") {
            "error"
        } else if mark.contains('+') || mark.contains("check") {
            "ok"
        } else {
            "unknown"
        };
        match status {
            "ok" => summary.ok += 1,
            "warning" => summary.warning += 1,
            "error" => summary.error += 1,
            _ => summary.unknown += 1,
        }
        summary.total += 1;
        rows.push(Item {
            status,
            title: title.trim().to_owned(),
            details: vec![],
        });
    }
    (rows, summary)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OpenDirectory {
    path: PathBuf,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Action {
    Doctor,
    Upgrade,
    ChannelList,
    ChannelSwitch,
    PubGet,
    PubUpgrade,
    PubOutdated,
    PubDeps,
    Clean,
    Analyze,
    Test,
    Format,
    BuildApk,
    BuildApkRelease,
    BuildWeb,
    BuildWindows,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    action: Action,
    arg: String,
}
#[derive(Deserialize, Serialize, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Quick {
    Run,
    BuildApk,
    BuildAppbundle,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct QuickRequest {
    action: Quick,
    project_dir: PathBuf,
}

#[derive(Serialize, Default)]
struct Output {
    ok: bool,
    command: String,
    message: String,
    output: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Response {
    action: Action,
    source: &'static str,
    search_dirs: Vec<PathBuf>,
    cwd: PathBuf,
    #[serde(flatten)]
    result: Output,
}
#[derive(Serialize)]
pub(super) struct QuickResponse {
    action: Quick,
    #[serde(flatten)]
    result: Output,
}

fn project(dir: &Path) -> Result<PathBuf> {
    if !dir.is_absolute() || !dir.is_dir() {
        return Err(Error::new("path", "Invalid Flutter project directory"));
    }
    let cwd = dir.canonicalize()?;
    if !cwd.join("pubspec.yaml").is_file() {
        return Err(Error::new(
            "path",
            "pubspec.yaml not found in selected directory",
        ));
    }
    Ok(cwd)
}

fn args(action: Action, arg: &str) -> Result<(Vec<&str>, PathBuf)> {
    use Action::*;
    let cwd = match action {
        Doctor | Upgrade | ChannelList | ChannelSwitch => PathBuf::new(),
        _ => project(Path::new(arg.trim()))?,
    };
    let args = match action {
        Doctor => vec!["doctor", "-v"],
        Upgrade => vec!["upgrade"],
        ChannelList => vec!["channel"],
        ChannelSwitch => vec![
            "channel",
            match arg.trim() {
                "" => "stable",
                v @ ("stable" | "beta" | "master") => v,
                _ => return Err(Error::new("channel", "Invalid Flutter channel")),
            },
        ],
        PubGet => vec!["pub", "get"],
        PubUpgrade => vec!["pub", "upgrade"],
        PubOutdated => vec!["pub", "outdated"],
        PubDeps => vec!["pub", "deps"],
        Clean => vec!["clean"],
        Analyze => vec!["analyze"],
        Test => vec!["test"],
        Format => vec!["format", "."],
        BuildApk => vec!["build", "apk", "--debug"],
        BuildApkRelease => vec!["build", "apk", "--release"],
        BuildWeb => vec!["build", "web"],
        BuildWindows => vec!["build", "windows"],
    };
    Ok((args, cwd))
}

fn combined(out: std::process::Output) -> String {
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    text
}

impl InterpreterModule {
    /// Acquire before starting a command and retain until its child exits.
    /// Resolution can predate a removal, so check the selected path again
    /// after opening the lease, including the managed archive's receipt.
    pub(super) fn flutter_lease(&self, bin: &Path) -> Result<Arc<()>> {
        let archive = self
            .archive
            .as_ref()
            .ok_or_else(|| Error::new("missing", "Missing Flutter provider"))?;
        let lease = archive.lease(bin)?;
        let packages = self.projects.root().join("packages");
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || !bin.is_file()
            || (bin.starts_with(&packages) && !archive.owns(&packages, bin))
        {
            return Err(Error::new(
                "selection",
                "Flutter SDK changed. Refresh installed versions",
            ));
        }
        Ok(lease)
    }

    fn check_sdk_action(&self, bin: &Path, action: Action) -> Result<()> {
        if matches!(action, Action::Upgrade | Action::ChannelSwitch)
            && bin.starts_with(self.projects.root().join("packages"))
        {
            return Err(Error::new(
                "ownership",
                "Use Version Manager to change a managed Flutter SDK version or channel",
            ));
        }
        Ok(())
    }

    pub(super) fn doctor(&self) -> Result<Doctor> {
        let location = self.flutter_location()?;
        let mut row = Doctor {
            ok: false,
            message: String::new(),
            flutter_bin: location.bin,
            source: location.source,
            items: vec![],
            summary: Summary::default(),
            raw: String::new(),
        };
        if row.flutter_bin.as_os_str().is_empty() {
            row.message =
                "Flutter binary not found. Set Flutter Version Folder Path or add flutter to PATH."
                    .into();
            return Ok(row);
        }
        let _lease = self.flutter_lease(&row.flutter_bin)?;
        let mut cmd = Command::new(&row.flutter_bin);
        self.android.configure(&mut cmd)?;
        match catalog_output(cmd.args(["doctor", "-v"]), Duration::from_secs(120)) {
            Ok(out) => {
                row.ok = out.status.success();
                if !row.ok {
                    row.message = format!("flutter doctor: {}", out.status)
                }
                row.raw = combined(out);
                (row.items, row.summary) = parse(&row.raw);
            }
            Err(err) => row.message = err.to_string(),
        }
        Ok(row)
    }

    pub(super) fn open_flutter_directory(&self, req: OpenDirectory) -> Result<bool> {
        if !req.path.is_absolute() || !req.path.is_dir() {
            return Err(Error::new("path", "Expected a directory"));
        }
        let path = req.path.canonicalize()?;
        if self
            .android
            .sdk_dir()
            .and_then(|p| p.canonicalize().ok())
            .as_ref()
            != Some(&path)
        {
            project(&path)?;
        }
        Ok(command_output(
            Command::new("/usr/bin/open").arg(path),
            Duration::from_secs(8),
        )?
        .status
        .success())
    }

    fn invoke_flutter(&self, bin: &Path, argv: &[&str], cwd: &Path) -> Result<Output> {
        let _active = self
            .flutter_action
            .try_lock()
            .map_err(|_| Error::new("busy", "A Flutter command is already running"))?;
        let mut cmd = Command::new(bin);
        if !cwd.as_os_str().is_empty() {
            cmd.current_dir(cwd);
        }
        self.android.configure(&mut cmd)?;
        let mut result = Output {
            command: format!("\"{}\" {}", bin.display(), argv.join(" ")),
            ..Default::default()
        };
        match catalog_output(cmd.args(argv), Duration::from_secs(3600)) {
            Ok(out) => {
                result.ok = out.status.success();
                result.message = if result.ok {
                    "Command completed successfully".into()
                } else {
                    format!("Command failed ({})", out.status)
                };
                let text = combined(out);
                let start = text.char_indices().rev().nth(119_999).map_or(0, |(i, _)| i);
                result.output = text[start..].to_owned();
            }
            Err(err) => result.message = err.to_string(),
        }
        Ok(result)
    }

    pub(super) fn advanced_action(&self, request: Request) -> Result<Response> {
        let location = self.flutter_location()?;
        let action = request.action;
        let mut cwd = PathBuf::new();
        let run = (|| {
            if location.bin.as_os_str().is_empty() {
                return Err(Error::new("missing", "Flutter binary not found"));
            }
            let (argv, path) = args(action, &request.arg)?;
            cwd = path;
            self.check_sdk_action(&location.bin, action)?;
            let _lease = self.flutter_lease(&location.bin)?;
            let mut bin = location.bin;
            if matches!(action, Action::Format) {
                bin.set_file_name("dart");
                if !bin.is_file() {
                    bin = "dart".into();
                }
            }
            self.invoke_flutter(&bin, &argv, &cwd)
        })();
        let result = run.unwrap_or_else(|err| Output {
            message: err.message,
            ..Default::default()
        });
        Ok(Response {
            action,
            source: location.source,
            search_dirs: location.search_dirs,
            cwd,
            result,
        })
    }

    pub(super) fn quick_action(&self, request: QuickRequest) -> Result<QuickResponse> {
        let action = request.action;
        let run = (|| {
            let cwd = project(&request.project_dir)?;
            let bin = self.flutter_bin()?;
            let _lease = self.flutter_lease(&bin)?;
            let target = self.android.target()?;
            let argv = match action {
                Quick::Run if !target.is_empty() => vec!["run", "-d", &target],
                Quick::Run => vec!["run"],
                Quick::BuildApk => vec!["build", "apk"],
                Quick::BuildAppbundle => vec!["build", "appbundle"],
            };
            self.invoke_flutter(&bin, &argv, &cwd)
        })();
        Ok(QuickResponse {
            action,
            result: run.unwrap_or_else(|err: Error| Output {
                message: err.message,
                ..Default::default()
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flutter_sdk_commands_guard_only_the_selected_runtime() {
        use crate::Runtime;
        use flyenv_platform::version_cache::VersionCache;
        let root = tempfile::tempdir().unwrap();
        let app = InterpreterModule::new(
            Runtime::Flutter,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let archive = app.archive.as_ref().unwrap();
        let managed = app
            .projects
            .root()
            .join("packages/flutter-3.41.9-stable/bin/flutter");
        let external = root.path().canonicalize().unwrap().join("flutter-external");
        std::fs::write(&external, "fixture").unwrap();
        for action in [Action::Upgrade, Action::ChannelSwitch] {
            assert_eq!(
                app.check_sdk_action(&managed, action).unwrap_err().code,
                "ownership"
            );
            app.check_sdk_action(&external, action).unwrap();
        }
        app.check_sdk_action(&managed, Action::ChannelList).unwrap();
        let _other = app.flutter_lease(&external).unwrap();
        // Simulate a doctor and project command using the same runtime. After
        // both have exited a removal must proceed to the real receipt check.
        let doctor = archive.lease(&managed).unwrap();
        let project = archive.lease(&managed).unwrap();
        let remove = || {
            archive
                .uninstall_confirmed("3.41.9-stable", Some("invalid"))
                .unwrap_err()
                .code
        };
        assert_eq!(remove(), "running");
        drop(doctor);
        assert_eq!(remove(), "running");
        drop(project);
        assert_eq!(remove(), "ownership");
        assert_eq!(app.flutter_lease(&managed).unwrap_err().code, "selection");
    }

    #[test]
    fn doctor_matches_verbose_markers_and_keeps_details() {
        let (items, s) = parse(
            "intro\r\n[✓] Flutter\r\n • detail\n[!] Android\n[x] Device\n[?] Other\n[check] Xcode\n[×] IDE\n[ok] Dart",
        );
        assert_eq!(
            (s.total, s.ok, s.warning, s.error, s.unknown),
            (7, 3, 1, 2, 1)
        );
        assert_eq!(items[0].details, ["• detail"]);
    }
    #[test]
    fn commands_require_a_project_and_accept_only_known_channels() {
        assert!(args(Action::ChannelSwitch, "beta; echo bad").is_err());
        assert_eq!(
            args(Action::ChannelSwitch, "").unwrap().0,
            ["channel", "stable"]
        );
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().to_str().unwrap();
        assert!(args(Action::BuildApk, dir).is_err());
        std::fs::write(temp.path().join("pubspec.yaml"), "name: fixture").unwrap();
        assert_eq!(
            args(Action::BuildApk, dir).unwrap().0,
            ["build", "apk", "--debug"]
        );
        assert_eq!(args(Action::Format, dir).unwrap().0, ["format", "."]);
    }
}
