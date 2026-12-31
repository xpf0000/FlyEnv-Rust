//! Direct foreground children. No lookup or termination by image name or PID.
use super::*;
use std::io::Write;
use std::os::windows::{
    io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::{ChildExt, CommandExt},
};
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, WAIT_TIMEOUT},
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_CLASS,
        TCP_TABLE_OWNER_PID_CONNECTIONS, TCP_TABLE_OWNER_PID_LISTENER,
    },
    Networking::WinSock::AF_INET,
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
        },
        Threading::{
            CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            ResumeThread, WaitForSingleObject,
        },
    },
};

fn new_job() -> io::Result<OwnedHandle> {
    // SAFETY: the job has neither an externally addressable name nor inheritable handles.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: take sole ownership of the handle just created.
    let job = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: the job stays open and the typed structure lives through the call.
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}

impl OwnedProcess {
    /// A foreground EXE must be inside its own kill-on-close job before its
    /// main thread runs. Keep the exact command, environment and log handles.
    pub fn start_foreground_group(mut cmd: Command, out: File, err: File) -> io::Result<Self> {
        check_active()?;
        let job = new_job()?;
        let mut child = cmd
            .creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED)
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err)
            .spawn()?;
        // SAFETY: both handles are live and the new child is still suspended.
        if unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) } == 0 {
            let error = io::Error::last_os_error();
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        // SAFETY: this is the suspended primary thread of the child we just
        // assigned. A count other than one is not a confirmed first resume.
        let count = unsafe { ResumeThread(child.main_thread_handle().as_raw_handle()) };
        if count != 1 {
            let error = if count == u32::MAX {
                io::Error::last_os_error()
            } else {
                io::Error::other("Unexpected foreground thread state")
            };
            drop(job);
            let _ = child.wait();
            return Err(error);
        }
        Ok(Self {
            child: ChildHandle::Local(child),
            private_group: false,
            job: Some(job),
        })
    }

    pub fn start_group(
        command: Command,
        stdout: File,
        stderr: File,
        receipt: &Path,
    ) -> io::Result<Self> {
        let child = Self::start_foreground_group(command, stdout, stderr)?;
        let pid = child
            .group_id()
            .ok_or_else(|| io::Error::other("No foreground job"))?;
        writeln!(File::create_new(receipt)?, "{pid}")?;
        Ok(child)
    }

    pub fn group_id(&self) -> Option<u32> {
        let ChildHandle::Local(child) = &self.child;
        self.job.as_ref().map(|_| child.id())
    }

    pub fn owns_group_member(&self, pid: u32) -> bool {
        // Only the direct child can publish a foreground service PID. A recycled
        // PID or another program in the same directory is never authoritative.
        let ChildHandle::Local(child) = &self.child;
        self.group_id() == Some(pid)
            // SAFETY: the child's process handle stays alive for this query.
            && unsafe { WaitForSingleObject(child.as_raw_handle(), 0) == WAIT_TIMEOUT }
    }

    /// The module supplies a fixed batch invocation that waits for a line
    /// on stdin before starting any child. Release it only after assignment.
    pub fn start_waiting_batch(mut cmd: Command, out: File, err: File) -> io::Result<Self> {
        let job = new_job()?;
        let mut child = cmd
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(out)
            .stderr(err)
            .spawn()?;
        // SAFETY: both handles are live. Only this direct child is assigned.
        if unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) } == 0 {
            let reason = io::Error::last_os_error();
            let _ = child.kill();
            let _ = child.wait();
            return Err(reason);
        }
        let release = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("Missing service startup pipe"))
            .and_then(|mut pipe| pipe.write_all(b"1\r\n"));
        if let Err(error) = release {
            drop(job);
            let _ = child.wait();
            return Err(error);
        }
        Ok(Self {
            child: ChildHandle::Local(child),
            private_group: false,
            job: Some(job),
        })
    }

    pub fn windows_listener(&self, port: u16) -> io::Result<Option<u32>> {
        let Some(job) = self.job.as_ref() else {
            return Ok(None);
        };
        let Some(pid) = listener(port)? else {
            return Ok(None);
        };
        // SAFETY: the temporary process handle has query rights only. No
        // operation is ever performed on a PID reported by the socket table.
        let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: OpenProcess returned a new owned handle.
        let process = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut member = 0;
        // SAFETY: the two handles and output BOOL remain valid for the call.
        if unsafe { IsProcessInJob(process.as_raw_handle(), job.as_raw_handle(), &mut member) } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok((member != 0).then_some(pid))
    }

    pub fn terminate_job(&mut self) -> io::Result<()> {
        let Some(job) = self.job.as_ref() else {
            return Err(io::Error::other("No managed process job"));
        };
        // SAFETY: the handle belongs to this child and cannot denote a different PID.
        if unsafe { TerminateJobObject(job.as_raw_handle(), 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Query only the IPv4 rows needed to bind a listener or an established
/// connection to its actual owner. Never use the result as a stop target.
fn tcp_table<T>(
    kind: TCP_TABLE_CLASS,
    visit: impl FnOnce(&[MIB_TCPROW_OWNER_PID]) -> T,
) -> io::Result<T> {
    let mut bytes = 0u32;
    let mut data = Vec::<u32>::new();
    loop {
        let ptr = if data.is_empty() {
            std::ptr::null_mut()
        } else {
            data.as_mut_ptr().cast()
        };
        // SAFETY: ptr is null for the size query or a u32-aligned buffer of at least bytes.
        let result =
            unsafe { GetExtendedTcpTable(ptr, &mut bytes, 0, u32::from(AF_INET), kind, 0) };
        if result == ERROR_INSUFFICIENT_BUFFER
            && bytes as usize > data.len() * 4
            && bytes <= 16 * 1024 * 1024
        {
            data.resize((bytes as usize).div_ceil(4), 0);
            continue;
        }
        if result != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
        break;
    }
    let Some((&count, rows)) = data.split_first() else {
        return Ok(visit(&[]));
    };
    let length = count as usize;
    if length > std::mem::size_of_val(rows) / size_of::<MIB_TCPROW_OWNER_PID>() {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    // The first DWORD is the count. Each repr(C) row contains six DWORDs.
    // SAFETY: rows has DWORD alignment and the live slice bounds length above.
    let table =
        unsafe { std::slice::from_raw_parts(rows.as_ptr().cast::<MIB_TCPROW_OWNER_PID>(), length) };
    Ok(visit(table))
}

use std::net::{Ipv4Addr, SocketAddr};

pub fn windows_listeners(pid: u32) -> io::Result<Vec<(Ipv4Addr, u16)>> {
    tcp_table(TCP_TABLE_OWNER_PID_LISTENER, |rows| {
        rows.iter()
            .filter(|r| r.dwOwningPid == pid)
            .map(|r| {
                (
                    Ipv4Addr::from(r.dwLocalAddr.to_ne_bytes()),
                    u16::from_be(r.dwLocalPort as u16),
                )
            })
            .collect()
    })
}

pub fn owns_tcp_connection(pid: u32, server: SocketAddr, client: SocketAddr) -> io::Result<bool> {
    tcp_table(TCP_TABLE_OWNER_PID_CONNECTIONS, |rows| {
        rows.iter().any(|row| {
            let endpoint = |addr: u32, port: u32| {
                SocketAddr::from((addr.to_ne_bytes(), u16::from_be(port as u16)))
            };
            row.dwOwningPid == pid
                && endpoint(row.dwLocalAddr, row.dwLocalPort) == server
                && endpoint(row.dwRemoteAddr, row.dwRemotePort) == client
        })
    })
}

fn listener(port: u16) -> io::Result<Option<u32>> {
    tcp_table(TCP_TABLE_OWNER_PID_LISTENER, |table| {
        table
            .iter()
            .find(|row| {
                row.dwLocalAddr.to_ne_bytes() == [127, 0, 0, 1]
                    && u16::from_be(row.dwLocalPort as u16) == port
            })
            .map(|row| row.dwOwningPid)
    })
}

#[test]
fn only_the_listening_process_owns_the_loopback_port() -> io::Result<()> {
    let server = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let port = server.local_addr()?.port();
    let pid = std::process::id();
    assert_eq!(listener(port)?, Some(pid));
    assert!(windows_listeners(pid)?.contains(&(Ipv4Addr::LOCALHOST, port)));
    let client = std::net::TcpStream::connect(server.local_addr()?)?;
    let (accepted, addr) = server.accept()?;
    assert!(owns_tcp_connection(pid, accepted.local_addr()?, addr)?);
    assert!(!owns_tcp_connection(0, client.peer_addr()?, addr)?);
    Ok(())
}

#[test]
fn foreground_job_receipt_and_stop_bind_only_the_direct_child() -> io::Result<()> {
    use std::time::{Duration, Instant};
    let role = "FLYENV_TEST_FOREGROUND_CHILD";
    if std::env::var_os(role).is_some() {
        File::create_new("ready")?;
        std::thread::sleep(Duration::from_secs(30));
        return Ok(());
    }
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let receipt = root.join("child.pid");
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("foreground_job_receipt_and_stop_bind_only_the_direct_child")
        .current_dir(&root)
        .env(role, "1");
    let mut child = OwnedProcess::start_group(
        command,
        File::create_new(root.join("out"))?,
        File::create_new(root.join("err"))?,
        &receipt,
    )?;
    let pid = child.group_id().unwrap();
    assert_eq!(std::fs::read_to_string(&receipt)?.trim(), pid.to_string());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !root.join("ready").exists() {
        assert!(Instant::now() < deadline && child.try_wait()?.is_none());
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(child.owns_group_member(pid));
    assert!(!child.owns_group_member(std::process::id()));
    child.terminate_job()?;
    while child.try_wait()?.is_none() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(!child.owns_group_member(pid));
    Ok(())
}
