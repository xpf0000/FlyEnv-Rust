//! Direct foreground children. No lookup or termination by image name or PID.
use super::*;
use std::io::Write;
use std::os::windows::{
    io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::CommandExt,
};
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS},
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    },
    Networking::WinSock::AF_INET,
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
        },
        Threading::{CREATE_NO_WINDOW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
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

/// A socket that responds on the same port is insufficient for readiness.
fn listener(port: u16) -> io::Result<Option<u32>> {
    let mut bytes = 0u32;
    let mut data = Vec::<u32>::new();
    loop {
        let ptr = if data.is_empty() {
            std::ptr::null_mut()
        } else {
            data.as_mut_ptr().cast()
        };
        // SAFETY: GetExtendedTcpTable returns the required byte count on
        // insufficient capacity. The buffer is u32-aligned, as are all row fields.
        let result = unsafe {
            GetExtendedTcpTable(
                ptr,
                &mut bytes,
                0,
                u32::from(AF_INET),
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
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
        return Ok(None);
    };
    let length = count as usize;
    if length > std::mem::size_of_val(rows) / size_of::<MIB_TCPROW_OWNER_PID>() {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    // The first DWORD is the count. Each repr(C) row contains six DWORDs.
    // SAFETY: rows has DWORD alignment and the live slice bounds length above.
    let table =
        unsafe { std::slice::from_raw_parts(rows.as_ptr().cast::<MIB_TCPROW_OWNER_PID>(), length) };
    Ok(table
        .iter()
        .find(|row| {
            row.dwLocalAddr.to_ne_bytes() == [127, 0, 0, 1]
                && u16::from_be(row.dwLocalPort as u16) == port
        })
        .map(|row| row.dwOwningPid))
}

#[test]
fn only_the_listening_process_owns_the_loopback_port() -> io::Result<()> {
    let server = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let port = server.local_addr()?.port();
    assert_eq!(listener(port)?, Some(std::process::id()));
    Ok(())
}
