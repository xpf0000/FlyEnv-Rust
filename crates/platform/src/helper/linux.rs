use super::Endpoint;
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    os::unix::{io::AsRawFd, net::UnixStream},
    path::Path,
    process::Command,
};

pub(super) fn verify_peer(stream: &UnixStream, owner: u32) -> Result<()> {
    let mut peer = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut len = size_of_val(&peer) as libc::socklen_t;
    // SAFETY: the connected stream is borrowed for the call and peer has the supplied length.
    let status = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut peer).cast(),
            &mut len,
        )
    };
    if status != 0 || len as usize != size_of_val(&peer) || peer.uid != owner || peer.pid <= 0 {
        return Err(super::unavailable());
    }
    Ok(())
}

pub(super) fn key_mode(file: &File, endpoint: &Endpoint) -> Result<u32> {
    if endpoint.key.file_name().is_some_and(|n| n == "fixture.key") {
        return Ok(0o600);
    }
    // The POSIX ACL mask appears as group-read in stat. Check the actual
    // ACL on this descriptor against linux_policy.go, including the owner.
    let mut acl = [0u8; 44];
    // SAFETY: the name is NUL terminated and the borrowed buffer is writable.
    let n = unsafe {
        libc::fgetxattr(
            file.as_raw_fd(),
            c"system.posix_acl_access".as_ptr(),
            acl.as_mut_ptr().cast(),
            acl.len(),
        )
    };
    let mut expected = 2u32.to_le_bytes().to_vec();
    for (tag, perm, id) in [
        (1u16, 6u16, u32::MAX),
        (2, 4, endpoint.account),
        (4, 0, u32::MAX),
        (16, 4, u32::MAX),
        (32, 0, u32::MAX),
    ] {
        expected.extend(tag.to_le_bytes());
        expected.extend(perm.to_le_bytes());
        expected.extend(id.to_le_bytes());
    }
    if n != 44 || expected != acl || endpoint.key.canonicalize()? != endpoint.key {
        return Err(Error::new(
            "helper_key_invalid",
            "Invalid Linux Helper key ACL",
        ));
    }
    Ok(0o640)
}

pub(super) struct Installer(Vec<String>);
impl Installer {
    pub(super) fn prepare(root: &Path) -> Result<Self> {
        let exe = std::env::current_exe()?;
        let app = exe.parent().ok_or_else(super::invalid)?;
        let mut binary = app.join("helper/flyenv-helper");
        if cfg!(debug_assertions) && !binary.exists() {
            binary = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../helper-go/dist")
                .join(if cfg!(target_arch = "aarch64") {
                    "flyenv-helper-linux-arm64"
                } else {
                    "flyenv-helper-linux-amd64-v1"
                });
        }
        if !binary.is_file() || binary.is_symlink() {
            return Err(Error::new(
                "helper_binary_missing",
                "Linux Helper binary missing",
            ));
        }
        // SAFETY: getuid/getgid have no preconditions.
        let role = unsafe { format!("{}:{}", libc::getuid(), libc::getgid()) };
        let path = |p: &Path| p.to_str().map(String::from).ok_or_else(super::invalid);
        Ok(Self(vec![
            "/bin/bash".into(),
            "-c".into(),
            include_str!("linux-install.sh").into(),
            "flyenv".into(),
            path(&binary)?,
            role,
            path(&root.canonicalize()?)?,
            path(app)?,
        ]))
    }
    pub(super) fn arguments(&self) -> Vec<String> {
        self.0.clone()
    }
    pub(super) fn authorize(&self) -> Result<()> {
        let frontend = if Path::new("/usr/bin/kdesudo").is_file() {
            Frontend::Kde
        } else if Path::new("/usr/bin/pkexec").is_file() {
            Frontend::Polkit
        } else {
            return Err(Error::new(
                "authorization",
                "Unable to find pkexec or kdesudo.",
            ));
        };
        let result =
            crate::command::helper_authorization(frontend.command(&self.0).current_dir("/"))?;
        frontend.confirm(result.status.code(), &result.stdout, &result.stderr)
    }
}

#[derive(Clone, Copy)]
enum Frontend {
    Kde,
    Polkit,
}

impl Frontend {
    fn command(self, args: &[String]) -> Command {
        let mut command = match self {
            Self::Kde => {
                let mut command = Command::new("/usr/bin/kdesudo");
                command.args([
                    "--comment",
                    "FlyEnv wants to make changes. Enter your password to allow this.",
                    "-d",
                    "--",
                ]);
                command
            }
            Self::Polkit => {
                let mut command = Command::new("/usr/bin/pkexec");
                command.arg("--disable-internal-agent");
                command
            }
        };
        // The isolated supervisor keeps only these explicit desktop variables.
        // Never interpolate the user, executable or data path into shell text.
        for key in [
            "DISPLAY",
            "WAYLAND_DISPLAY",
            "XAUTHORITY",
            "DBUS_SESSION_BUS_ADDRESS",
            "XDG_RUNTIME_DIR",
            "XDG_SESSION_TYPE",
            "HOME",
            "USER",
            "LANG",
            "LANGUAGE",
            "LC_ALL",
        ] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
        command
            .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
            .args([
                "/bin/bash",
                "-c",
                r#"printf 'SUDOPROMPT\n'; exec "$@""#,
                "flyenv",
            ])
            .args(args);
        command
    }

    fn confirm(self, code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> Result<()> {
        let ran = stdout.starts_with(b"SUDOPROMPT\n");
        if ran && code == Some(0) {
            return Ok(());
        }
        if matches!(self, Self::Polkit) && !ran && code == Some(126) {
            return Err(Error::new("elevation_cancelled", "Authorization cancelled"));
        }
        let diagnostic = String::from_utf8_lossy(stderr);
        let message = if diagnostic.contains("No authentication agent found") {
            "No polkit authentication agent found."
        } else if diagnostic.trim().is_empty() || code == Some(0) {
            "User did not grant permission."
        } else {
            diagnostic.trim()
        };
        Err(Error::new("authorization", message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_polkit_before_the_marker_can_report_a_dismissed_dialog() {
        for frontend in [Frontend::Polkit, Frontend::Kde] {
            let command =
                frontend.command(&["/bin/bash".into(), "-c".into(), r#"exit 126"#.into()]);
            let args = command
                .get_args()
                .map(|s| s.to_str().unwrap())
                .collect::<Vec<_>>();
            let pos = args.iter().position(|s| *s == "/bin/bash").unwrap();
            match frontend {
                Frontend::Polkit => assert_eq!(&args[..pos], ["--disable-internal-agent"]),
                Frontend::Kde => assert_eq!(
                    &args[..pos],
                    [
                        "--comment",
                        "FlyEnv wants to make changes. Enter your password to allow this.",
                        "-d",
                        "--"
                    ]
                ),
            }
            let output = Command::new(args[pos])
                .args(&args[pos + 1..])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(126));
            assert_eq!(&output.stdout, b"SUDOPROMPT\n");
            assert_eq!(
                frontend
                    .confirm(output.status.code(), &output.stdout, &output.stderr)
                    .unwrap_err()
                    .code,
                "authorization"
            );
            assert_eq!(
                frontend.confirm(Some(126), b"", b"").unwrap_err().code,
                if matches!(frontend, Frontend::Polkit) {
                    "elevation_cancelled"
                } else {
                    "authorization"
                }
            );
            assert!(frontend.confirm(Some(0), b"", b"").is_err());
            assert!(frontend.confirm(Some(0), b"SUDOPROMPT\nready", b"").is_ok());
            assert_eq!(
                frontend
                    .confirm(Some(0), b"", b"No authentication agent found")
                    .unwrap_err()
                    .message,
                "No polkit authentication agent found."
            );
        }
    }
}
