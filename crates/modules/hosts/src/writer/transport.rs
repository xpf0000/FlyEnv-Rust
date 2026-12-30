//! The system writer pins the authenticated Go Helper process and socket across preview and commit.
use super::{Action, unavailable};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use socket2::{Domain, SockAddr, Socket, Type};
use std::{
    io::{Read, Write},
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::{
            fs::{FileTypeExt, MetadataExt},
            net::UnixStream,
        },
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub(super) struct Endpoint {
    pub(super) target: PathBuf,
    socket: PathBuf,
    boundary: PathBuf,
    uid: u32,
}
impl Endpoint {
    pub(super) fn system() -> Self {
        #[cfg(target_os = "macos")]
        let endpoint = "/private/var/run/flyenv-helper/helper.sock";
        #[cfg(target_os = "linux")]
        let endpoint = if Path::new("/run/flyenv-helper/hosts-v1.sock").exists()
            && !Path::new("/run/flyenv-helper/helper.sock").exists()
        {
            "/run/flyenv-helper/hosts-v1.sock"
        } else {
            "/run/flyenv-helper/helper.sock"
        };
        Self {
            target: crate::system_hosts::system_path().into(),
            socket: endpoint.into(),
            boundary: "/".into(),
            uid: 0,
        }
    }

    #[cfg(test)]
    pub(super) fn private(directory: &Path) -> Self {
        Self {
            target: directory.join("hosts-fixture"),
            socket: directory.join("helper.sock"),
            boundary: directory.into(),
            // SAFETY: geteuid has no arguments or memory preconditions.
            uid: unsafe { libc::geteuid() },
        }
    }

    fn system_helper(&self) -> bool {
        self.boundary == Path::new("/") && self.socket.ends_with("helper.sock")
    }

    fn pinned(&self, root: &Path, pid: u32) -> Result<Session> {
        let meta = self.socket.symlink_metadata()?;
        Ok(Session {
            stream: None,
            peer: (pid, meta.dev(), meta.ino()),
            root: root.into(),
        })
    }

    pub(super) fn editor_peer(&self, root: &Path) -> Result<Option<u32>> {
        if !self.system_helper() {
            return Ok(None);
        }
        crate::split_dns::editor_peer(root)
    }

    pub(super) fn open_for(&self, root: &Path, action: Action) -> Result<Session> {
        if action == Action::Replace && self.system_helper() {
            let pid = self.editor_peer(root)?.ok_or_else(unavailable)?;
            return self.pinned(root, pid);
        }
        self.open(root)
    }

    pub(super) fn open(&self, root: &Path) -> Result<Session> {
        if self.system_helper() {
            #[cfg(target_os = "macos")]
            let pid = crate::split_dns::authorized(root)?;
            #[cfg(target_os = "linux")]
            let pid = crate::split_dns::linux::authorized(root)?;
            return self.pinned(root, pid);
        }
        let metadata = self.socket.symlink_metadata().map_err(|_| unavailable())?;
        if !metadata.file_type().is_socket()
            || metadata.uid() != self.uid
            || self.socket.canonicalize()? != self.socket
        {
            return Err(unavailable());
        }
        for directory in self.socket.ancestors().skip(1) {
            let metadata = directory.symlink_metadata()?;
            if !metadata.is_dir() || metadata.uid() != self.uid || metadata.mode() & 0o022 != 0 {
                return Err(unavailable());
            }
            if directory == self.boundary {
                break;
            }
        }
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        socket.connect_timeout(&SockAddr::unix(&self.socket)?, TIMEOUT)?;
        let mut stream = UnixStream::from(OwnedFd::from(socket));
        if peer_uid(&stream)? != self.uid {
            return Err(unavailable());
        }
        let hello: Hello = Session::exchange(
            &mut stream,
            &HelloRequest {
                operation: "enrollHosts",
                protocol: 1,
                helper_version: 50,
                data_root: root,
                target: &self.target,
            },
        )?;
        if hello.protocol != 1
            || hello.helper_version != 50
            || hello.data_root != root
            || hello.target != self.target
            || !hello.authorized
        {
            return Err(unavailable());
        }
        let pid = flyenv_platform::process::local_peer_pid(&stream)?;
        Ok(Session {
            stream: Some(stream),
            root: root.into(),
            peer: (pid, metadata.dev(), metadata.ino()),
        })
    }
}

#[cfg(target_os = "macos")]
fn peer_uid(stream: &UnixStream) -> Result<u32> {
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: getpeereid writes only two uid/gid values on this live socket.
    if unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(uid)
}
#[cfg(target_os = "linux")]
fn peer_uid(stream: &UnixStream) -> Result<u32> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut size = std::mem::size_of_val(&credentials) as libc::socklen_t;
    // SAFETY: SO_PEERCRED writes at most the allocated credentials structure.
    if unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast(),
            &mut size,
        )
    } != 0
        || size as usize != std::mem::size_of_val(&credentials)
    {
        return Err(unavailable());
    }
    Ok(credentials.uid)
}

pub(super) const TIMEOUT: Duration = Duration::from_secs(3);
pub(super) struct Session {
    stream: Option<UnixStream>,
    root: PathBuf,
    peer: (u32, u64, u64), // Kernel peer PID and the enrolled socket directory entry.
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HelloRequest<'a> {
    operation: &'static str,
    protocol: u8,
    helper_version: u16,
    data_root: &'a Path,
    target: &'a Path,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Hello {
    protocol: u8,
    helper_version: u16,
    data_root: PathBuf,
    target: PathBuf,
    authorized: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Apply<'a> {
    pub(super) request_id: &'a str,
    pub(super) expires_at: u64,
    pub(super) device: u64,
    pub(super) inode: u64,
    pub(super) operation: Action,
    pub(super) digest: &'a str,
    pub(super) result_digest: &'a str,
    pub(super) entries: Option<&'a str>,
    pub(super) content: Option<&'a str>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    outcome: Outcome,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Outcome {
    Changed,
    Unchanged,
    Conflict,
    Denied,
    Refreshed,
    Expired,
}

impl Session {
    pub(super) fn snapshot(
        &self,
        path: &Path,
        action: Action,
    ) -> Result<crate::system_hosts::Snapshot> {
        match crate::system_hosts::snapshot(path) {
            Err(err)
                if err.code == "permission"
                    && self.stream.is_none()
                    && action == Action::Replace =>
            {
                crate::system_hosts::signed_snapshot(self.peer.0)
            }
            result => result,
        }
    }
    pub(super) fn same_peer(&self, other: &Self) -> bool {
        self.peer == other.peer
    }

    fn exchange<T: serde::de::DeserializeOwned>(
        stream: &mut UnixStream,
        request: &impl Serialize,
    ) -> Result<T> {
        // The caller supplies at most 1 MiB of UTF-8. All replies are small acknowledgments.
        let payload = serde_json::to_vec(request).map_err(|_| unavailable())?;
        let deadline = Instant::now() + TIMEOUT;
        let remaining = || {
            deadline
                .checked_duration_since(Instant::now())
                .filter(|t| !t.is_zero())
                .ok_or_else(|| Error::new("timeout", "Helper timed out"))
        };
        let mut header = (payload.len() as u32).to_be_bytes();
        for mut bytes in [&header[..], payload.as_slice()] {
            while !bytes.is_empty() {
                stream.set_write_timeout(Some(remaining()?))?;
                let n = stream.write(bytes)?;
                if n == 0 {
                    return Err(unavailable());
                }
                bytes = &bytes[n..];
            }
        }
        let mut read = |mut buffer: &mut [u8]| -> Result<()> {
            while !buffer.is_empty() {
                stream.set_read_timeout(Some(remaining()?))?;
                let n = stream.read(buffer)?;
                if n == 0 {
                    return Err(unavailable());
                }
                buffer = &mut buffer[n..];
            }
            Ok(())
        };
        read(&mut header)?;
        let size = u32::from_be_bytes(header) as usize;
        if size > 16 * 1024 {
            return Err(unavailable());
        }
        let mut response = vec![0; size];
        read(&mut response)?;
        serde_json::from_slice(&response).map_err(|_| unavailable())
    }

    pub(super) fn apply(&mut self, request: &Apply<'_>) -> Result<bool> {
        let unknown = || {
            Error::new(
                "hostsUnknown",
                "Helper did not confirm the write. Refresh the file before preparing another change.",
            )
        };
        if self.stream.is_none() {
            let active = Endpoint::system().open_for(&self.root, request.operation)?;
            if !self.same_peer(&active) {
                return Err(unavailable());
            }
            let mut args: std::collections::BTreeMap<String, serde_json::Value> =
                serde_json::from_value(serde_json::to_value(request).map_err(|_| unavailable())?)
                    .map_err(|_| unavailable())?;
            args.insert("root".into(), serde_json::json!(self.root));
            args.insert("device".into(), request.device.to_string().into());
            args.insert("inode".into(), request.inode.to_string().into());
            return flyenv_platform::helper::Endpoint::system()
                .call("host", "commitSiteHosts", &[args], Some(self.peer.0))
                .map_err(|err| {
                    if err.code == "helperUncertain" {
                        unknown()
                    } else {
                        err
                    }
                })?
                .1
                .as_bool()
                .ok_or_else(unknown);
        }
        let reply: Reply = Self::exchange(self.stream.as_mut().ok_or_else(unavailable)?, request)
            .map_err(|_| unknown())?;
        match reply.outcome {
            Outcome::Changed => Ok(true),
            Outcome::Unchanged => Ok(false),
            Outcome::Expired => Err(super::unix::expired()),
            Outcome::Conflict => Err(super::conflict()),
            Outcome::Denied => Err(unavailable()),
            Outcome::Refreshed => Err(unknown()),
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn refresh_dns(&mut self) -> Result<()> {
        if self.stream.is_none() {
            let (_, result) = flyenv_platform::helper::Endpoint::system()
                .call::<serde_json::Value>("host", "dnsRefresh", &[], Some(self.peer.0))?;
            return (result == true).then_some(()).ok_or_else(unavailable);
        }
        let reply: Reply = Self::exchange(
            self.stream.as_mut().ok_or_else(unavailable)?,
            &serde_json::json!({"operation":"dnsRefresh"}),
        )?;
        if matches!(reply.outcome, Outcome::Refreshed) {
            Ok(())
        } else {
            Err(unavailable())
        }
    }
}
