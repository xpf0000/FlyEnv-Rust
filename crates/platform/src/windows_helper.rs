//! The original account owns its helper instance. The bridge cannot select
//! a SID, root, executable, task name, script, elevation flag or pipe.
use crate::command::check_active;
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::{
    ffi::OsString,
    io::{self, Read, Seek, Write},
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::{
        SystemInformation::GetSystemDirectoryW,
        Threading::{CREATE_NO_WINDOW, GetCurrentProcess, OpenProcessToken},
    },
};

pub fn elevated() -> Result<bool> {
    let mut token = std::ptr::null_mut();
    let mut flags = TOKEN_ELEVATION::default();
    let mut size = 0;
    // SAFETY: each output points to owned stack storage. The process handle
    // is borrowed, and the query-only token is closed after its only use.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut flags).cast(),
            size_of_val(&flags) as u32,
            &mut size,
        );
        let error = io::Error::last_os_error();
        CloseHandle(token);
        if ok == 0 {
            return Err(error.into());
        }
    }
    Ok(flags.TokenIsElevated != 0)
}

pub fn system_directory() -> Result<PathBuf> {
    let mut buf = vec![0; 32768];
    // SAFETY: buf owns the specified number of writable UTF-16 code units.
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(io::Error::last_os_error().into());
    }
    Ok(PathBuf::from(OsString::from_wide(&buf[..n])))
}

pub fn hosts_path() -> Result<PathBuf> {
    Ok(system_directory()?.join(r"drivers\etc\hosts"))
}

pub fn flush_dns() -> Result<()> {
    let system = system_directory()?;
    let mut child = Command::new(system.join("ipconfig.exe"))
        .arg("/flushdns")
        .current_dir(&system)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn powershell() -> Result<Command> {
    let system = system_directory()?;
    let shell = system.join(r"WindowsPowerShell\v1.0");
    let mut cmd = Command::new(shell.join("powershell.exe"));
    cmd.current_dir(&system)
        .creation_flags(CREATE_NO_WINDOW)
        .env("PSModulePath",shell.join("Modules"))
        .args(["-NoLogo","-NoProfile","-NonInteractive","-Command",
          "$ErrorActionPreference='Stop'; $script:sourceReader=[IO.StreamReader]::new([Console]::OpenStandardInput(),[Text.UTF8Encoding]::new($false,$true)); $plan=$script:sourceReader.ReadLine() | ConvertFrom-Json; & ([ScriptBlock]::Create($plan.runner))"]);
    Ok(cmd)
}

fn binaries() -> Result<(PathBuf, PathBuf)> {
    let exe = std::env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or_else(|| Error::new("helper_binary_missing", "Missing desktop folder"))?
        .join("helper");
    let primary = dir.join("flyenv-helper.exe");
    let backup = dir.join("flyenv-helper-backup.exe");
    if cfg!(debug_assertions) && !primary.exists() && !backup.exists() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../helper-go/dist")
            .join(if cfg!(target_arch = "aarch64") {
                "flyenv-helper-windows-arm64.exe"
            } else {
                "flyenv-helper-windows-amd64-v1.exe"
            });
        return Ok((path.clone(), path));
    }
    Ok((primary, backup))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    success: bool,
    changed: Option<bool>,
    data: Option<String>,
    message: Option<String>,
}

fn failure(message: &str) -> Error {
    let (code, detail) = message.split_once(':').unwrap_or(("", message));
    let known = [
        "helper_binary_missing",
        "helper_acl_invalid",
        "helper_task_invalid",
        "helper_task_start_failed",
        "helper_key_missing",
        "helper_key_inaccessible",
        "helperUnavailable",
        "helper_key_invalid",
        "helper_version_mismatch",
        "helper_health_invalid",
        "helper_signature_invalid",
        "helper_start_timeout",
        "helper_pipe_unreachable",
        "helper_execution_failed",
        "windows_permission_denied",
        "elevation_uac_cancelled",
        "elevation_launch_failed",
        "elevation_pipe_connect_failed",
        "elevation_status_timeout",
        "helperUncertain",
    ];
    if let Some(&id) = known.iter().find(|v| **v == code) {
        Error::new(id, detail)
    } else {
        Error::new("helper_execution_failed", message)
    }
}

fn run(root: &Path, operation: &'static str) -> Result<bool> {
    execute(root, operation, None)?
        .changed
        .ok_or_else(unconfirmed)
}

fn unconfirmed() -> Error {
    Error::new(
        "elevation_status_timeout",
        "No authenticated Helper result was received",
    )
}

/// Only the Windows hosts file is selected. Its identity and digest come
/// from the Host module's verified snapshot. No front-end path enters here.
pub fn hosts(
    root: &Path,
    via_helper: bool,
    closing: bool,
    expected: &str,
    data: Option<&str>,
) -> Result<String> {
    let operation = match (via_helper, closing) {
        (true, true) => "hostsExit",
        (true, false) => "hostsHelper",
        (false, _) => "hostsUac",
    };
    let method = if data.is_some() {
        "writeFileByRoot"
    } else {
        "readFileByRoot"
    };
    let payload = serde_json::json!({"method":method,"expected":expected,"data":data});
    execute(root, operation, Some(payload))?
        .data
        .ok_or_else(unconfirmed)
}

/// Share the authenticated bounded file transport with the hosts editor.
/// The elevated actor derives the fixed user root and independently checks
/// the role, final path, parent installation and opened handle.
pub fn managed_document(
    root: &Path,
    via_helper: bool,
    path: &Path,
    role: &str,
    launcher: &Path,
    expected: &str,
    data: Option<&str>,
) -> Result<String> {
    let operation = if via_helper {
        "hostsHelper"
    } else {
        "hostsUac"
    };
    let method = if data.is_some() {
        "writeFileByRoot"
    } else {
        "readFileByRoot"
    };
    let request = serde_json::json!({"role":role,"path":path,"method":method,"expected":expected,"data":data,"launcher":launcher});
    execute(root, operation, Some(request))?
        .data
        .ok_or_else(unconfirmed)
}

/// Only the native picker owner supplies these values. No renderer path or
/// binary payload is forwarded by the resume command.
pub fn selected_document(
    root: &Path,
    via_helper: bool,
    path: &Path,
    expected: &str,
    image: Option<&str>,
) -> Result<String> {
    let operation = if via_helper {
        "hostsHelper"
    } else {
        "hostsUac"
    };
    let (role, method) = if image.is_some() {
        ("selected-image", "writeBufferBase64ByRoot")
    } else {
        ("selected-text", "readFileByRoot")
    };
    let payload = serde_json::json!({"role":role,"path":path,"method":method,"expected":expected,"data":image});
    execute(root, operation, Some(payload))?
        .data
        .ok_or_else(unconfirmed)
}

#[derive(Clone, Copy)]
pub enum ActionMode {
    Local,
    Uac,
    Helper,
}

pub fn login_executable(root: &Path) -> Result<PathBuf> {
    let executable = std::env::current_exe()?;
    let path = executable
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid desktop path"))?;
    let path = if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else {
        PathBuf::from(path.strip_prefix(r"\\?\").unwrap_or(path))
    };
    // Match ValidateAutoStartTask. A packaged native desktop is FlyEnv.exe.
    if !path.is_absolute()
        || !crate::windows_paths::login_allowed(
            &path.to_string_lossy(),
            &root.to_string_lossy(),
            &system_directory()?.to_string_lossy(),
        )
    {
        return Err(Error::new("path", "Invalid FlyEnv startup executable"));
    }
    Ok(path)
}

/// The registered-site owner supplies a fingerprint. The user data root,
/// certificate name and machine store are fixed for every access mode.
pub fn site_certificate(
    root: &Path,
    fingerprint: Option<&str>,
    install: bool,
    mode: ActionMode,
) -> Result<bool> {
    if (install && fingerprint.is_none())
        || fingerprint.is_some_and(|v| {
            v.len() != 64
                || !v
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        })
    {
        return Err(Error::new(
            "certificate",
            "Invalid FlyEnv authority fingerprint",
        ));
    }
    let operation = match mode {
        ActionMode::Local => "certificateLocal",
        ActionMode::Uac => "certificateUac",
        ActionMode::Helper => "certificateHelper",
    };
    let directory = root.join("hosts").join("certificates").join("authority");
    let item =
        serde_json::json!({"fingerprint":fingerprint,"install":install,"directory":directory});
    execute(root, operation, Some(item))?
        .changed
        .ok_or_else(unconfirmed)
}

/// Only the application composition root can prepare an installation. The
/// UI supplies neither documents paths nor runtime bytes to this operation.
pub struct ShellProfiles {
    root: PathBuf,
    documents: PathBuf,
    pub script: PathBuf,
    pub windows: PathBuf,
    pub pwsh: PathBuf,
}

impl ShellProfiles {
    pub fn for_user(root: &Path, user: &crate::windows_environment::ShellUser) -> Result<Self> {
        let documents = user.documents.clone();
        for dir in [root, &documents] {
            if !dir.is_absolute()
                || dir.to_str().is_none_or(|s| s.chars().any(char::is_control))
                || dir
                    .components()
                    .any(|part| matches!(part, std::path::Component::ParentDir))
            {
                return Err(Error::new(
                    "shell",
                    "No supported PowerShell profile could be discovered",
                ));
            }
        }
        Ok(Self {
            root: root.to_owned(),
            script: root.join("bin").join("flyenv.ps1"),
            windows: documents
                .join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1"),
            pwsh: documents.join("PowerShell").join("Profile.ps1"),
            documents,
        })
    }

    pub fn install(&self, mode: ActionMode) -> Result<()> {
        let operation = match mode {
            ActionMode::Local => "shellLocal",
            ActionMode::Uac => "shellUac",
            ActionMode::Helper => "shellHelper",
        };
        let request = serde_json::json!({
            "script": self.script, "documents":self.documents, "windows":self.windows, "pwsh":self.pwsh,
        });
        execute(&self.root, operation, Some(request)).map(drop)
    }
}

pub fn set_login_item(root: &Path, enabled: bool, mode: ActionMode) -> Result<()> {
    let operation = match mode {
        ActionMode::Local => "loginLocal",
        ActionMode::Uac => "loginUac",
        ActionMode::Helper => "loginHelper",
    };
    let args = serde_json::json!({"enabled":enabled,"executable":login_executable(root)?});
    execute(root, operation, Some(args)).map(drop)
}

pub fn set_machine_path(
    root: &Path,
    paths: &[String],
    expected: &str,
    mode: ActionMode,
) -> Result<()> {
    write_path(root, paths, expected, None, mode)
}

/// Companion variables can only be selected by the installation provider,
/// never by the free-form PATH editor or a renderer-supplied variable map.
#[derive(Clone, Copy)]
pub enum HomeVariable<'a> {
    Java(&'a str),
    Gradle(&'a str),
    Erlang(&'a str),
}

impl<'a> HomeVariable<'a> {
    pub fn pair(self) -> (&'static str, &'a str) {
        match self {
            Self::Java(path) => ("JAVA_HOME", path),
            Self::Gradle(path) => ("GRADLE_HOME", path),
            Self::Erlang(path) => ("ERLANG_HOME", path),
        }
    }
}

fn checked_value(value: &str) -> Result<&str> {
    if value.encode_utf16().count() > 4096 || crate::windows_paths::normalized(value).is_none() {
        return Err(Error::new("argument", "Invalid environment directory"));
    }
    Ok(value)
}

pub fn set_alias_directory(root: &Path, mode: ActionMode) -> Result<()> {
    let directory = root.join("alias");
    let value = directory
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid alias directory"))?;
    commit_environment(
        root,
        serde_json::json!({"aliasDir":checked_value(value)?}),
        mode,
    )
}

pub fn write_path(
    root: &Path,
    paths: &[String],
    expected: &str,
    home: Option<HomeVariable<'_>>,
    mode: ActionMode,
) -> Result<()> {
    if paths.iter().any(|p| p.contains('\0')) || expected.contains('\0') {
        return Err(Error::new("argument", "Invalid PATH snapshot"));
    }
    let mut other = serde_json::Map::new();
    if let Some(home) = home {
        let (key, value) = home.pair();
        other.insert(key.into(), checked_value(value)?.into());
    }
    let args = serde_json::json!({"paths":paths, "expectedPath":expected,"otherVars":other});
    commit_environment(root, args, mode)
}

fn commit_environment(root: &Path, args: serde_json::Value, mode: ActionMode) -> Result<()> {
    let operation = match mode {
        ActionMode::Local => "pathLocal",
        ActionMode::Uac => "pathUac",
        ActionMode::Helper => "pathHelper",
    };
    execute(root, operation, Some(args)).map(drop)
}

fn execute(
    root: &Path,
    operation: &'static str,
    payload: Option<serde_json::Value>,
) -> Result<Reply> {
    check_active()?;
    let has_hosts = operation.starts_with("hosts");

    let hosts = payload.as_ref().filter(|_| has_hosts);
    let shell = payload.as_ref().filter(|_| operation.starts_with("shell"));
    let machine_path = payload.as_ref().filter(|_| operation.starts_with("path"));
    let site = payload
        .as_ref()
        .filter(|_| operation.starts_with("certificate"));
    let login = payload.as_ref().filter(|_| operation.starts_with("login"));
    let (primary, backup) = binaries()?;
    let plan = serde_json::json!({
        "version":52, "operation":operation, "root":root, "primary":primary, "backup":backup,
        "shellItem":shell,
        "shell":shell.map(|_| include_str!("windows_helper/shell.ps1")),
        "shellSource":shell.map(|_| include_str!("windows_helper/fly-env.ps1")),
        "systemPath":machine_path, "pathWrite":include_str!("windows_helper/path.ps1"),
        "certificateItem":site,"certificate":include_str!("windows_helper/certificate.ps1"),
        "loginItem":login, "login":include_str!("windows_helper/login.ps1"),
        "hosts":hosts, "hostsSource":include_str!("windows_helper/HostsFile.cs"),
        "runner":include_str!("windows_helper/runner.ps1"),
        "health":include_str!("windows_helper/health.ps1"),
        "task":include_str!("windows_helper/task.ps1"),
        "broker":include_str!("windows_helper/broker.ps1"),
        "child":include_str!("windows_helper/child.ps1"),
        "native":include_str!("windows_helper/ActionPipe.cs"),
        "install":include_str!("windows_helper/install.ps1"),
        "stop":include_str!("windows_helper/stop.ps1"),
        "disable":include_str!("windows_helper/disable.ps1"),
        "recover":include_str!("windows_helper/recover.ps1"),
    });
    let key = crate::windows_outcome::stamp(root, operation, payload.as_ref());
    let wait = Duration::from_secs(if operation == "check" { 30 } else { 181 });
    crate::windows_outcome::run(operation, key, wait, move |limit| {
        let reply = receive(plan, operation, limit)?;
        crate::windows_outcome::verify(
            operation,
            payload.as_ref(),
            reply.changed,
            reply.data.as_deref(),
        )?;
        Ok(reply)
    })
}

fn receive(plan: serde_json::Value, operation: &str, limit: Instant) -> Result<Reply> {
    let has_hosts = operation.starts_with("hosts");
    let missing = || {
        crate::windows_outcome::timeout(operation, "No authenticated Helper result was received")
    };
    // Keeping the original pipe open lets the broker observe application death.
    // A stuck stdin writer must not outlive a timed-out child.
    let stdout = tempfile::tempfile()?;
    let stderr = tempfile::tempfile()?;
    let mut child = powershell()?
        .stdin(Stdio::piped())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let stop = |child: &mut std::process::Child| {
        let _ = child.kill();
        let _ = child.wait();
    };
    let Some(mut input) = child.stdin.take() else {
        stop(&mut child);
        return Err(missing());
    };
    let selected_text = has_hosts && plan["hosts"]["role"] == "selected-text";
    let writer = thread::Builder::new()
        .name("windows-helper-input".into())
        .spawn(move || -> io::Result<_> {
            serde_json::to_writer(&mut input, &plan)?;
            input.write_all(b"\n")?;
            Ok(input)
        })
        .map_err(|error| {
            stop(&mut child);
            Error::new("elevation_launch_failed", error)
        })?;
    let output_limit = if selected_text {
        7_100_000
    } else if has_hosts {
        1_600_000
    } else {
        131_072
    };
    let done = (|| -> Result<_> {
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= limit
                || stdout.metadata()?.len().max(stderr.metadata()?.len()) > output_limit
            {
                return Err(missing());
            }
            thread::sleep(Duration::from_millis(30))
        }
    })();
    if done.is_err() {
        stop(&mut child);
    }
    let sent = writer.join();
    let status = done.map_err(|_| missing())?;
    sent.map_err(|_| missing())?.map_err(|_| missing())?;
    let read = |mut file: std::fs::File| -> io::Result<String> {
        file.rewind()?;
        let mut bytes = vec![];
        file.take(output_limit + 1).read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .trim()
            .to_owned())
    };
    if !status.success() {
        return Err(missing());
    }
    let reply: Reply = serde_json::from_str(&read(stdout).map_err(|_| missing())?)
        .map_err(|_| crate::windows_outcome::timeout(operation, "Invalid Helper result"))?;
    match (
        reply.success,
        reply.changed,
        reply.data.as_ref(),
        reply.message.as_ref(),
    ) {
        (true, Some(_), None, None) if !has_hosts => Ok(reply),
        (true, None, Some(_), None) if has_hosts => Ok(reply),
        (false, None, None, Some(message)) => Err(failure(message)),
        _ => Err(missing()),
    }
}

pub fn check(root: &Path) -> Result<()> {
    run(root, "check").map(drop)
}
pub fn repair(root: &Path) -> Result<bool> {
    run(root, "repair")
}
pub fn disable(root: &Path) -> Result<()> {
    run(root, "disable").map(drop)
}
pub fn restore_data_directory(root: &Path, helper: bool) -> Result<()> {
    run(
        root,
        if helper {
            "recoverHelper"
        } else {
            "recoverUac"
        },
    )
    .map(drop)
}

/// The ordinary Windows token is always tried first. Keep the same file
/// handle across validation and write, denying shared writes and replacement.
pub fn open_hosts(write: bool) -> io::Result<(std::fs::File, String)> {
    use std::os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_SHARE_READ, GetFileInformationByHandle, GetFinalPathNameByHandleW,
    };
    let path = hosts_path().map_err(|_| io::Error::other("Missing Windows system directory"))?;
    for parent in path.ancestors() {
        if std::fs::symlink_metadata(parent)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        {
            return Err(io::Error::other("Redirected hosts path"));
        }
    }
    let file = std::fs::File::options()
        .read(true)
        .write(write)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&path)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let mut target = vec![0u16; 32768];
    // SAFETY: borrowed handle remains live, both output buffers have the
    // documented sizes and the initialized length is checked below.
    let n = unsafe {
        if GetFileInformationByHandle(file.as_raw_handle(), &raw mut info) == 0 {
            return Err(io::Error::last_os_error());
        }
        GetFinalPathNameByHandleW(
            file.as_raw_handle(),
            target.as_mut_ptr(),
            target.len() as u32,
            0,
        )
    } as usize;
    if n == 0
        || n >= target.len()
        || !file.metadata()?.is_file()
        || info.nNumberOfLinks != 1
        || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || !OsString::from_wide(&target[..n])
            .eq_ignore_ascii_case(std::ffi::OsStr::new(&format!(r"\\?\{}", path.display())))
    {
        return Err(io::Error::other("Invalid Windows hosts identity"));
    }
    Ok((
        file,
        format!(
            "{:08x}{:08x}{:08x}",
            info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow
        ),
    ))
}
