//! macOS package PTYs own the command and its descendants, including children
//! that create another session. The ordinary shell keeps terminal job control.
use crate::session::Request;
use nix::{
    errno::Errno,
    libc,
    sys::signal::{Signal, kill},
    unistd::Pid,
};
use std::{
    collections::HashMap,
    io,
    mem::MaybeUninit,
    time::{Duration, Instant},
};

const GRACE: Duration = Duration::from_secs(5);
const SETTLE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Identity {
    pub(super) pid: i32,
    start: (u64, u64),
}

impl Identity {
    pub(super) fn of(info: &libc::proc_bsdinfo) -> Self {
        Self {
            pid: info.pbi_pid as i32,
            start: (info.pbi_start_tvsec, info.pbi_start_tvusec),
        }
    }

    pub(super) fn current(self) -> io::Result<bool> {
        Ok(info(self.pid)?.is_some_and(|p| Self::of(&p) == self))
    }
}

pub(super) fn info(pid: i32) -> io::Result<Option<libc::proc_bsdinfo>> {
    let mut data = MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let len = size_of::<libc::proc_bsdinfo>() as i32;
    Errno::clear();
    // SAFETY: the flavor and buffer size match proc_bsdinfo.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            data.as_mut_ptr().cast(),
            len,
        )
    };
    if written == len {
        // SAFETY: proc_pidinfo filled the entire record.
        let record = unsafe { data.assume_init() };
        if record.pbi_pid == pid as u32 {
            return Ok(Some(record));
        }
    } else if written <= 0 {
        let err = io::Error::last_os_error();
        if err.raw_os_error() == Some(libc::ESRCH) {
            return Ok(None);
        }
        return Err(err);
    }
    Err(io::Error::other("Cannot verify terminal process identity"))
}

pub(super) enum Members {
    Group,
    Children,
}

pub(super) fn list(pid: i32, members: Members) -> io::Result<Vec<i32>> {
    let mut pids = vec![0; 16];
    loop {
        let bytes = size_of_val(pids.as_slice()) as i32;
        let query = match members {
            Members::Group => libc::proc_listpgrppids,
            Members::Children => libc::proc_listchildpids,
        };
        // Both macOS helpers count PIDs, and take the buffer size in bytes.
        Errno::clear();
        // SAFETY: pids holds writable pid_t values for the entire byte range.
        let n = unsafe { query(pid, pids.as_mut_ptr().cast(), bytes) };
        if n < 0 || (n == 0 && Errno::last_raw() != 0) {
            return Err(io::Error::last_os_error());
        }
        if (n as usize) < pids.len() {
            pids.truncate(n as usize);
            return Ok(pids);
        }
        if pids.len() >= 131072 {
            return Err(io::Error::other("Incomplete terminal process list"));
        }
        pids.resize(pids.len() * 2, 0);
    }
}

// Like platform::command::finished, keep the leader unreaped until we have
// checked its private group. Even a very short command reserves its PID.
fn exited(root: i32) -> io::Result<bool> {
    let mut status = MaybeUninit::<libc::siginfo_t>::zeroed();
    // SAFETY: status holds siginfo_t, root is our own unreaped child.
    let rc = unsafe {
        libc::waitid(
            libc::P_PID,
            root as _,
            status.as_mut_ptr(),
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: waitid succeeded, including the zero-initialized no-change case.
    Ok(unsafe { status.assume_init().si_pid() } != 0)
}

pub(super) fn signal(pid: i32, sig: Signal) -> io::Result<()> {
    match kill(Pid::from_raw(pid), sig) {
        Ok(()) | Err(Errno::ESRCH) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

#[derive(Default)]
pub(super) struct Managed {
    known: HashMap<i32, Identity>,
    canceled: Option<Instant>,
}

impl Managed {
    pub(super) fn canceled(&self) -> bool {
        self.canceled.is_some()
    }

    // portable-pty calls setsid before exec. Group membership therefore remains
    // anchored by the unreaped child. A detached process must have been observed
    // through a verified parent. Revalidate its birth time even after reparenting.
    fn snapshot(&mut self, root: i32) -> io::Result<()> {
        let mut owned = HashMap::new();
        let mut pending = Vec::new();
        for old in self.known.values() {
            match info(old.pid)? {
                Some(row) if Identity::of(&row) == *old => {
                    pending.push(*old);
                    owned.insert(old.pid, *old);
                }
                // macOS can hide a zombie from proc_pidinfo before its PID
                // disappears. Keep waiting without signaling it.
                None if !matches!(kill(Pid::from_raw(old.pid), None), Err(Errno::ESRCH)) => {
                    owned.insert(old.pid, *old);
                }
                _ => {}
            }
        }
        for pid in list(root, Members::Group)? {
            if pid > 1
                && pid != root
                && !owned.contains_key(&pid)
                && let Some(row) = info(pid)?
                && row.pbi_pgid == root as u32
            {
                let child = Identity::of(&row);
                pending.push(child);
                owned.insert(pid, child);
            }
        }
        if let Some(row) = info(root)? {
            pending.push(Identity::of(&row));
        }
        while let Some(parent) = pending.pop() {
            for pid in list(parent.pid, Members::Children)? {
                if pid > 1
                    && pid != root
                    && !owned.contains_key(&pid)
                    && let Some(row) = info(pid)?
                    && row.pbi_ppid == parent.pid as u32
                    && parent.current()?
                {
                    let child = Identity::of(&row);
                    pending.push(child);
                    owned.insert(pid, child);
                }
            }
        }
        self.known = owned;
        Ok(())
    }

    pub(super) fn settled(&mut self, pid: Option<u32>, request: Request) -> io::Result<bool> {
        let root = pid
            .and_then(|v| i32::try_from(v).ok())
            .filter(|v| *v > 1)
            .ok_or_else(|| io::Error::other("Missing terminal process identity"))?;
        let done = exited(root)?;
        self.snapshot(root)?;
        if done
            && self.known.is_empty()
            && list(root, Members::Group)?.iter().all(|pid| *pid == root)
        {
            return Ok(true);
        }
        if matches!(request, Request::Cancel) && !self.canceled() {
            self.canceled = Some(Instant::now());
            if !done {
                signal(root, Signal::SIGTERM)?;
            }
        }
        if let Some(start) = self.canceled {
            if !done && start.elapsed() >= GRACE {
                signal(root, Signal::SIGKILL)?;
            }
            for child in self.known.values() {
                if child.current()? {
                    signal(child.pid, Signal::SIGKILL)?;
                }
            }
            if start.elapsed() >= SETTLE {
                return Err(io::Error::other(
                    "Could not confirm terminal process tree exit",
                ));
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_pid_does_not_match_and_unverified_leader_cannot_settle() {
        let pid = std::process::id();
        let mut original = Identity::of(&info(pid as i32).unwrap().unwrap());
        assert!(original.current().unwrap());
        original.start.1 += 1;
        assert!(!original.current().unwrap());
        let mut tree = Managed::default();
        for root in [None, Some(0), Some(pid)] {
            assert!(tree.settled(root, Request::Cancel).is_err());
            assert!(!tree.canceled());
        }
    }
}
