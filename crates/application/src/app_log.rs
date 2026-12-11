//! The private application journal is independent of any open renderer or service log.
use chrono::Local;
use flyenv_core::files;
use flyenv_module_api::{
    files::{LogChunk, LogCursor},
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_shared::{Error, Result};
use std::path::{Path, PathBuf};

fn assigned_root(root: &Path) -> PathBuf {
    for parent in root.ancestors() {
        if let Ok(base) = parent.canonicalize() {
            return base.join(
                root.strip_prefix(parent)
                    .expect("ancestor of the data root"),
            );
        }
    }
    root.to_owned()
}

pub(crate) struct AppLog {
    root: PathBuf,
}
impl AppLog {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            root: assigned_root(root),
        }
    }
    fn location(&self) -> Result<(PathBuf, PathBuf)> {
        let root = self.root.canonicalize()?;
        if root != self.root {
            return Err(Error::new(
                "ownership",
                "Application data directory changed",
            ));
        }
        Ok((root.join("app.log"), root))
    }
    pub(crate) fn read(&self, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        if !self.root.try_exists()? {
            return Ok(LogChunk {
                path: self.root.join("app.log"),
                exists: false,
                reset: true,
                cursor: None,
                text: String::new(),
            });
        }
        let (path, root) = self.location()?;
        files::read_log_history(&path, &root, "application", cursor)
    }
    pub(crate) fn clear(&self, id: &str) -> Result<LogChunk> {
        let (path, root) = self.location()?;
        files::clear_log_if_current(&path, &root, "application", Some(id))
    }
    pub(crate) fn reveal(&self) -> Result<PathBuf> {
        let (path, root) = self.location()?;
        files::checked_private_file(&path, &root)
    }
    fn append(&self, level: &str, message: &str) -> Result<()> {
        if assigned_root(&self.root) != self.root {
            return Err(Error::new(
                "ownership",
                "Application data directory changed",
            ));
        }
        std::fs::create_dir_all(&self.root)?;
        let (path, root) = self.location()?;
        let time = Local::now().format("%Y/%m/%d %H:%M:%S");
        files::append_log_line(&path, &root, &format!("[{time}] [{level}] : {message}"))
    }
    fn record(&self, level: &str, message: &str) {
        if let Err(error) = self.append(level, message) {
            tracing::warn!(code = error.code, "Unable to write the application log");
        }
    }

    pub(crate) fn service(
        &self,
        module: &str,
        action: ServiceAction,
        control: impl FnOnce() -> Result<ServiceStatus>,
    ) -> Result<ServiceStatus> {
        let chinese = crate::settings::get(&self.root).is_ok_and(|s| s.is_chinese());
        let localized = |english, zh| if chinese { zh } else { english };
        let name = match action {
            ServiceAction::Start | ServiceAction::StartVersion => localized("start", "启动"),
            ServiceAction::Stop => localized("stop", "停止"),
            ServiceAction::Restart | ServiceAction::RestartSaved { .. } => {
                localized("restart", "重启")
            }
        };
        self.record(
            "info",
            &format!("{module} {name}: {}", localized("requested", "已请求")),
        );
        let result = control();
        // Service error descriptions can contain configuration, environment or command text.
        // Journal only the registered module, action, typed state, PID and stable result code.
        let (level, detail) = match &result {
            Err(Error { code, .. }) => {
                ("error", format!("{} ({code})", localized("failed", "失败")))
            }
            Ok(status) => match status.state {
                Phase::Error => (
                    "error",
                    localized("failed (service)", "失败 (service)").to_owned(),
                ),
                Phase::Running => {
                    let running = localized("running", "运行中");
                    (
                        "info",
                        status.pid.map_or_else(
                            || running.to_owned(),
                            |pid| format!("{running} (PID {pid})"),
                        ),
                    )
                }
                Phase::Stopped => ("info", localized("stopped", "已停止").to_owned()),
                Phase::Starting => ("info", localized("starting", "启动中").to_owned()),
                Phase::Stopping => ("info", localized("stopping", "停止中").to_owned()),
            },
        };
        self.record(level, &format!("{module} {name}: {detail}"));
        result
    }
}
