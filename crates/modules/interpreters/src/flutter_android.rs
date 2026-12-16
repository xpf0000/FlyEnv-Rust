//! macOS Android toolchain tasks from Flutter/android.ts. Keep changes local to
//! Flutter commands until a new shell loads the explicitly updated zsh profile.
use flyenv_core::command_env::{quote_profile_path, update_zsh_profile};
use flyenv_platform::command::{Cancellation, command_output};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    env,
    ffi::OsString,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::Mutex,
    time::Duration,
};

#[derive(Default)]
pub(super) struct Android {
    root: Option<PathBuf>,
    state: Mutex<Environment>,
}

#[derive(Default, Clone)]
struct Environment {
    home: PathBuf,
    sdk_root: PathBuf,
    android_home: PathBuf,
    java_home: String,
    path: OsString,
    target: String,
    sdk_override: Option<PathBuf>,
    path_override: Option<PathBuf>,
}

impl Environment {
    fn sdk(&self) -> Option<PathBuf> {
        let default = self.home.join("Library/Android/sdk");
        [&self.sdk_root, &self.android_home, &default]
            .into_iter()
            .find(|p| p.is_absolute() && p.is_dir())
            .cloned()
    }

    fn executable(&self, name: &str) -> Option<PathBuf> {
        env::split_paths(&self.path)
            .filter(|p| p.is_absolute())
            .map(|dir| dir.join(name))
            .find(|p| {
                p.metadata()
                    .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            })
    }

    fn adb(&self) -> Option<PathBuf> {
        self.sdk()
            .map(|p| p.join("platform-tools/adb"))
            .filter(|p| p.is_file())
            .or_else(|| self.executable("adb"))
    }

    fn configure(&self, cmd: &mut Command) -> Result<()> {
        if let Some(sdk) = &self.sdk_override {
            cmd.env("ANDROID_HOME", sdk).env("ANDROID_SDK_ROOT", sdk);
        }
        if let Some(dir) = &self.path_override {
            let inherited = cmd
                .get_envs()
                .find(|(key, _)| *key == "PATH")
                .and_then(|(_, v)| v)
                .unwrap_or(&self.path);
            cmd.env("PATH", with_path(dir, inherited)?);
        }
        if !self.target.is_empty() {
            cmd.env("FLYENV_FLUTTER_TARGET_DEVICE", &self.target);
        }
        Ok(())
    }

    fn run(&self, bin: &Path, args: &[&str]) -> Result<Output> {
        let mut cmd = Command::new(bin);
        self.configure(cmd.args(args))?;
        let output = command_output(&mut cmd, Duration::from_secs(20))?;
        if !output.status.success() {
            let reason = combined(&output);
            return Err(Error::new(
                "android",
                format!("{} ({}): {reason}", bin.display(), output.status),
            ));
        }
        Ok(output)
    }

    fn probe(&self, name: &str, arg: &str) -> Option<Output> {
        self.run(&self.executable(name)?, &[arg]).ok()
    }
}

fn with_path(dir: &Path, old: &std::ffi::OsStr) -> Result<OsString> {
    if old.is_empty() || env::split_paths(old).any(|d| d == dir) {
        return Ok(if old.is_empty() {
            dir.as_os_str().to_owned()
        } else {
            old.to_owned()
        });
    }
    env::join_paths(std::iter::once(dir.to_path_buf()).chain(env::split_paths(old)))
        .map_err(|e| Error::new("path", e))
}

fn combined(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_owned()
}

#[derive(Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
struct AndroidEnvironment {
    android_home: PathBuf,
    android_sdk_root: PathBuf,
    java_home: String,
}

#[derive(Serialize)]
struct Check {
    key: &'static str,
    label: &'static str,
    ok: bool,
    value: String,
    hint: &'static str,
}

impl Check {
    fn new(
        key: &'static str,
        label: &'static str,
        value: Option<String>,
        hint: &'static str,
    ) -> Self {
        Self {
            key,
            label,
            ok: value.is_some(),
            value: value.unwrap_or_else(|| "Not found".into()),
            hint,
        }
    }
}

#[derive(Serialize)]
struct Summary {
    passed: usize,
    total: usize,
    failed: usize,
}

#[derive(Serialize)]
pub(super) struct AndroidReadiness {
    ok: bool,
    message: &'static str,
    env: AndroidEnvironment,
    checks: Vec<Check>,
    summary: Summary,
}

#[derive(Serialize)]
struct Device {
    id: String,
    status: String,
    meta: String,
}

#[derive(Serialize, Default)]
struct DeviceSummary {
    total: usize,
    online: usize,
    offline: usize,
    unauthorized: usize,
    other: usize,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct AndroidDevices {
    ok: bool,
    message: String,
    adb_path: PathBuf,
    devices: Vec<Device>,
    target_device: String,
    summary: DeviceSummary,
}

impl AndroidDevices {
    fn parse(&mut self, stdout: &str) {
        for line in stdout.lines().map(str::trim).filter(|s| {
            !s.to_ascii_lowercase()
                .starts_with("list of devices attached")
        }) {
            let mut parts = line.split_whitespace();
            let Some(id) = parts.next() else { continue };
            let status = parts.next().unwrap_or("unknown");
            match status {
                "device" => self.summary.online += 1,
                "offline" => self.summary.offline += 1,
                "unauthorized" => self.summary.unauthorized += 1,
                _ => self.summary.other += 1,
            }
            self.devices.push(Device {
                id: id.into(),
                status: status.into(),
                meta: parts.collect::<Vec<_>>().join(" "),
            });
        }
        self.summary.total = self.devices.len();
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum DeviceAction {
    SetTarget,
    Disconnect,
    Info,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DeviceRequest {
    action: DeviceAction,
    device_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DeviceResponse {
    ok: bool,
    action: DeviceAction,
    adb_path: PathBuf,
    target_device: String,
    message: String,
    state: String,
    details: String,
}

impl Android {
    pub(super) fn new(root: &Path) -> Self {
        let path = |name| PathBuf::from(env::var_os(name).unwrap_or_default());
        Self {
            root: Some(root.to_owned()),
            state: Mutex::new(Environment {
                home: path("HOME"),
                sdk_root: path("ANDROID_SDK_ROOT"),
                android_home: path("ANDROID_HOME"),
                java_home: env::var("JAVA_HOME").unwrap_or_default(),
                path: env::var_os("PATH").unwrap_or_default(),
                target: env::var("FLYENV_FLUTTER_TARGET_DEVICE").unwrap_or_default(),
                ..Default::default()
            }),
        }
    }

    pub(super) fn target(&self) -> Result<String> {
        Ok(lock(&self.state)?.target.clone())
    }

    pub(super) fn configure(&self, cmd: &mut Command) -> Result<()> {
        lock(&self.state)?.configure(cmd)
    }

    pub(super) fn readiness(&self) -> Result<AndroidReadiness> {
        let state = lock(&self.state)?.clone();
        let sdk = state.sdk();
        let folder = |name: &str| sdk.as_ref().map(|root| root.join(name));
        let display = |p: PathBuf| p.display().to_string();
        let dir = |key, label, hint| {
            let path = folder(key);
            let mut check = Check::new(
                key,
                label,
                path.as_ref().map(|p| p.display().to_string()),
                hint,
            );
            check.ok = path.is_some_and(|p| p.is_dir());
            check
        };
        let build_tools = folder("build-tools")
            .and_then(|p| p.read_dir().ok())
            .map(|rows| rows.flatten().filter(|r| r.path().is_dir()).count())
            .filter(|n| *n != 0);
        let java = state.probe("java", "-version").and_then(|out| {
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stderr),
                String::from_utf8_lossy(&out.stdout)
            )
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(|line| line.replace('"', ""))
        });
        let gradle = state.probe("gradle", "-v").and_then(|out| {
            combined(&out)
                .lines()
                .map(str::trim)
                .find(|line| line.to_ascii_lowercase().starts_with("gradle "))
                .map(str::to_owned)
        });
        let checks = vec![
            Check::new(
                "sdk",
                "Android SDK",
                sdk.as_ref().map(|p| p.display().to_string()),
                "Set ANDROID_HOME or ANDROID_SDK_ROOT to your SDK path",
            ),
            dir(
                "platform-tools",
                "platform-tools",
                "Install Android platform-tools from SDK Manager",
            ),
            Check::new(
                "adb",
                "ADB",
                state.adb().map(display),
                "Ensure adb is installed and available in PATH",
            ),
            dir(
                "cmdline-tools",
                "cmdline-tools",
                "Install Android cmdline-tools (latest) from SDK Manager",
            ),
            Check::new(
                "build-tools",
                "build-tools",
                build_tools.map(|n| format!("{n} installed")),
                "Install at least one Android build-tools version",
            ),
            Check::new("java", "JDK (java)", java, "Install JDK and set JAVA_HOME"),
            Check::new(
                "gradle",
                "Gradle",
                gradle,
                "Optional globally, but useful for local Android workflows",
            ),
        ];
        let passed = checks.iter().filter(|c| c.ok).count();
        let total = checks.len();
        Ok(AndroidReadiness {
            ok: true,
            message: "",
            env: AndroidEnvironment {
                android_home: state.android_home,
                android_sdk_root: state.sdk_root,
                java_home: state.java_home,
            },
            checks,
            summary: Summary {
                passed,
                total,
                failed: total - passed,
            },
        })
    }

    pub(super) fn devices(&self) -> Result<AndroidDevices> {
        let state = lock(&self.state)?.clone();
        let mut rows = AndroidDevices {
            target_device: state.target.clone(),
            ..Default::default()
        };
        if let Some(adb) = state.adb() {
            rows.adb_path = adb;
            match state.run(&rows.adb_path, &["devices", "-l"]) {
                Ok(out) => {
                    rows.parse(&String::from_utf8_lossy(&out.stdout));
                    rows.ok = true
                }
                Err(e) => rows.message = e.message,
            }
        } else {
            rows.message = "ADB not found".into()
        }
        Ok(rows)
    }

    pub(super) fn device_action(&self, request: DeviceRequest) -> Result<DeviceResponse> {
        let state = lock(&self.state)?.clone();
        let id = request.device_id.trim();
        let mut reply = DeviceResponse {
            ok: false,
            action: request.action,
            adb_path: PathBuf::new(),
            target_device: state.target.clone(),
            message: String::new(),
            state: String::new(),
            details: String::new(),
        };
        if id.is_empty() || id.starts_with('-') || id.chars().any(char::is_control) {
            reply.message = "Device ID is required".into();
            return Ok(reply);
        }
        let Some(adb) = state.adb() else {
            reply.message = "ADB not found".into();
            return Ok(reply);
        };
        let run = |args: &[&str]| state.run(&adb, args).map(|out| combined(&out));
        let result = match request.action {
            DeviceAction::SetTarget => {
                lock(&self.state)?.target = id.into();
                reply.target_device = id.into();
                Ok(format!("Target device set to {id}"))
            }
            DeviceAction::Disconnect => run(&["disconnect", id]).map(|msg| {
                if msg.is_empty() {
                    format!("Disconnected {id}")
                } else {
                    msg
                }
            }),
            DeviceAction::Info => {
                let cancellation = Cancellation::current().unwrap_or_default();
                std::thread::scope(|scope| {
                    let status = scope.spawn(|| cancellation.run(|| run(&["-s", id, "get-state"])));
                    let details = run(&["-s", id, "shell", "getprop"]);
                    reply.state = status
                        .join()
                        .map_err(|_| Error::new("android", "Device status query failed"))??;
                    reply.details = details?;
                    Ok(format!("Fetched info for {id}"))
                })
            }
        };
        reply.adb_path = adb;
        reply.ok = result.is_ok();
        reply.message = result.unwrap_or_else(|e| e.message);
        Ok(reply)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum FixAction {
    SetSdkEnv,
    AddPlatformToolsPath,
    All,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FixRequest {
    action: FixAction,
    confirmed: bool,
}

#[derive(Serialize)]
struct FixItem {
    key: &'static str,
    ok: bool,
    message: String,
}

impl FixItem {
    fn new(key: &'static str, success: &str, result: Result<()>) -> Self {
        Self {
            key,
            ok: result.is_ok(),
            message: match result {
                Ok(()) => success.to_owned(),
                Err(error) => error.message,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FixResponse {
    ok: bool,
    message: &'static str,
    sdk_dir: PathBuf,
    platform_tools_dir: PathBuf,
    results: Vec<FixItem>,
}

fn append(content: &mut String, marker: &str, line: &str) {
    if content.contains(marker) {
        return;
    }
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n')
    }
    content.push_str(line);
    content.push('\n');
}

impl Android {
    pub(super) fn sdk_dir(&self) -> Option<PathBuf> {
        lock(&self.state).ok()?.sdk()
    }

    pub(super) fn fix(&self, request: FixRequest) -> Result<FixResponse> {
        if !request.confirmed {
            return Err(Error::new("shellPermission", "Update .zshrc"));
        }
        let root = self
            .root
            .as_deref()
            .ok_or_else(|| Error::new("ownership", "Missing application directory"))?;
        let mut state = lock(&self.state)?;
        let mut results = Vec::new();
        let Some(sdk_dir) = state.sdk() else {
            return Ok(FixResponse {
                ok: false,
                message: "Android SDK not found. Install Android SDK first.",
                sdk_dir: PathBuf::new(),
                platform_tools_dir: PathBuf::new(),
                results,
            });
        };
        let platform_tools_dir = sdk_dir.join("platform-tools");
        if matches!(request.action, FixAction::SetSdkEnv | FixAction::All) {
            let result = update_zsh_profile(root, request.confirmed, |text| {
                let path = quote_profile_path(&sdk_dir)?;
                let mut next = text.to_owned();
                for name in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
                    append(
                        &mut next,
                        &format!("{name}="),
                        &format!("export {name}={path}"),
                    );
                }
                Ok(next)
            });
            if result.is_ok() {
                state.sdk_override = Some(sdk_dir.clone());
                state.sdk_root = sdk_dir.clone();
                state.android_home = sdk_dir.clone();
            }
            results.push(FixItem::new(
                "set-sdk-env",
                "ANDROID_HOME and ANDROID_SDK_ROOT updated",
                result,
            ));
        }
        if matches!(
            request.action,
            FixAction::AddPlatformToolsPath | FixAction::All
        ) {
            let result = (|| {
                if !platform_tools_dir.is_dir() {
                    return Err(Error::new(
                        "missing",
                        "platform-tools not found in Android SDK",
                    ));
                }
                let path = with_path(&platform_tools_dir, &state.path)?;
                update_zsh_profile(root, request.confirmed, |text| {
                    let quoted = quote_profile_path(&platform_tools_dir)?;
                    let marker = quoted
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .ok_or_else(|| {
                            Error::new("path", "Expected a quoted platform-tools path")
                        })?;
                    let mut next = text.to_owned();
                    append(
                        &mut next,
                        marker,
                        &format!("export PATH=\"{marker}:$PATH\""),
                    );
                    Ok(next)
                })?;
                state.path = path;
                state.path_override = Some(platform_tools_dir.clone());
                Ok(())
            })();
            results.push(FixItem::new(
                "add-platform-tools-path",
                "platform-tools added to PATH",
                result,
            ));
        }
        let ok = results.iter().all(|item| item.ok);
        let message = if ok {
            "Android auto-fix completed"
        } else {
            "Android auto-fix completed with partial failures"
        };
        Ok(FixResponse {
            ok,
            message,
            sdk_dir,
            platform_tools_dir,
            results,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(root: &Path) -> Android {
        Android {
            root: Some(root.to_owned()),
            state: Mutex::new(Environment {
                home: root.join("home"),
                path: root.join("bin").into_os_string(),
                ..Environment::default()
            }),
        }
    }

    fn executable(path: &Path, script: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn android_readiness_and_device_actions_use_private_fixtures() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let android = fixture(&root);
        let absent = android.readiness().unwrap();
        assert_eq!(absent.summary.failed, 7);
        assert!(!android.devices().unwrap().ok);
        let sdk = root.join("home/Library/Android/sdk");
        for dir in ["cmdline-tools", "build-tools/35.0.1", "build-tools/36.0.0"] {
            fs::create_dir_all(sdk.join(dir)).unwrap();
        }
        executable(&root.join("bin/java"), r#"echo 'openjdk version "21"' >&2"#);
        executable(&root.join("bin/gradle"), "echo news; echo Gradle 8.6");
        executable(&root.join("bin/adb"), "exit 9");
        assert!(!android.devices().unwrap().ok);
        executable(
            &sdk.join("platform-tools/adb"),
            r#"
case "$*" in
  "devices -l") printf 'List of devices attached\nfixture device product:test   model:phone\nb offline\nc unauthorized\nd recovery\n' ;;
  "-s fixture get-state") echo device ;;
  "-s fixture shell getprop") echo model ;;
  "disconnect fixture") echo disconnected ;;
  *) exit 1 ;;
esac"#,
        );
        let ready = android.readiness().unwrap();
        assert_eq!(ready.summary.passed, 7);
        assert_eq!(ready.checks[4].value, "2 installed");
        assert_eq!(ready.checks[5].value, "openjdk version 21");
        assert_eq!(ready.checks[6].value, "Gradle 8.6");
        assert_eq!(
            serde_json::to_value(ready).unwrap()["env"]["ANDROID_SDK_ROOT"],
            ""
        );
        let devices = android.devices().unwrap();
        assert_eq!(devices.devices[0].meta, "product:test model:phone");
        let summary = devices.summary;
        assert_eq!(
            [
                summary.total,
                summary.online,
                summary.offline,
                summary.unauthorized,
                summary.other
            ],
            [4, 1, 1, 1, 1]
        );
        let invoke = |action| {
            android
                .device_action(DeviceRequest {
                    action,
                    device_id: " fixture ".into(),
                })
                .unwrap()
        };
        assert!(invoke(DeviceAction::SetTarget).ok);
        assert_eq!(android.target().unwrap(), "fixture");
        let info = invoke(DeviceAction::Info);
        assert_eq!(info.state, "device");
        assert_eq!(info.details, "model");
        assert_eq!(invoke(DeviceAction::Disconnect).message, "disconnected");
        assert_eq!(android.devices().unwrap().target_device, "fixture");
        assert!(
            !android
                .device_action(DeviceRequest {
                    action: DeviceAction::Disconnect,
                    device_id: "".into()
                })
                .unwrap()
                .ok
        );
    }

    #[test]
    fn android_fix_preserves_success_and_updates_only_isolated_zsh_once() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let android = fixture(&root);
        let sdk = root.join("SDK with $spaces");
        let tools = sdk.join("platform-tools");
        let profile = root.join("command-env/profiles/.zshrc");
        let fix = || {
            android
                .fix(FixRequest {
                    action: FixAction::All,
                    confirmed: true,
                })
                .unwrap()
        };
        assert!(!fix().ok);
        fs::create_dir(&sdk).unwrap();
        lock(&android.state).unwrap().android_home = sdk.clone();
        assert!(
            android
                .fix(FixRequest {
                    action: FixAction::All,
                    confirmed: false
                })
                .is_err()
        );
        assert!(!profile.exists());
        let mut untouched = Command::new("fixture");
        android.configure(&mut untouched).unwrap();
        assert_eq!(untouched.get_envs().count(), 0);
        let partial = fix();
        assert!(!partial.ok && partial.results[0].ok && !partial.results[1].ok);
        fs::create_dir(&tools).unwrap();
        fs::write(&profile, "# original").unwrap();
        assert!(fix().ok);
        let first = fs::read_to_string(&profile).unwrap();
        assert!(first.starts_with("# original\nexport ANDROID_HOME="));
        assert!(first.contains(r#"SDK with \$spaces/platform-tools:$PATH""#));
        assert!(fix().ok);
        assert_eq!(fs::read_to_string(&profile).unwrap(), first);
        assert!(!profile.with_file_name(".bashrc").exists());
        let mut cmd = Command::new("fixture");
        cmd.env("PATH", "/sample");
        android.configure(&mut cmd).unwrap();
        let env: std::collections::HashMap<_, _> = cmd
            .get_envs()
            .map(|(k, v)| (k.to_str().unwrap(), v.unwrap()))
            .collect();
        assert_eq!(env["ANDROID_SDK_ROOT"], sdk);
        assert_eq!(env["ANDROID_HOME"], sdk);
        assert_eq!(
            env::split_paths(env["PATH"]).collect::<Vec<_>>(),
            [tools, PathBuf::from("/sample")]
        );
        fs::remove_file(&profile).unwrap();
        let outside = root.join("unchanged");
        fs::write(&outside, "untouched").unwrap();
        std::os::unix::fs::symlink(&outside, &profile).unwrap();
        assert!(fix().results.iter().all(|item| !item.ok));
        assert_eq!(fs::read_to_string(outside).unwrap(), "untouched");
    }
}
