//! A Terminal.app launch has an authenticated peer, but no waitable child.
//! Do not extend ownership to a terminal session, login shell or foreground group.
use crate::managed::{Identity, Members, info, list, signal};
use nix::sys::signal::Signal;
use std::{
    collections::HashMap,
    io, thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct TerminalJob {
    root: Identity,
    members: HashMap<i32, Identity>,
}

impl TerminalJob {
    /// Capture the peer while it is blocked awaiting permission to exec.
    pub fn launcher(pid: u32) -> io::Result<Self> {
        let pid = i32::try_from(pid)
            .ok()
            .filter(|p| *p > 1)
            .ok_or_else(|| io::Error::other("Invalid Terminal launcher"))?;
        let root = info(pid)?
            .map(|p| Identity::of(&p))
            .ok_or_else(|| io::Error::other("Terminal launcher exited"))?;
        Ok(Self {
            root,
            members: HashMap::from([(pid, root)]),
        })
    }

    pub fn owns(&self, pid: u32) -> bool {
        self.root.pid as u32 == pid && self.root.current().unwrap_or(false)
    }

    /// Take a fresh snapshot before stop. Keep birth identities of children
    /// across reparenting so a retry cannot admit a replacement PID.
    fn snapshot(&mut self) -> io::Result<()> {
        let mut pending = Vec::new();
        for member in self.members.values() {
            if member.current()? {
                pending.push(*member);
            }
        }
        while let Some(parent) = pending.pop() {
            for pid in list(parent.pid, Members::Children)? {
                if pid > 1
                    && !self.members.contains_key(&pid)
                    && let Some(row) = info(pid)?
                    && row.pbi_ppid == parent.pid as u32
                    && parent.current()?
                {
                    let child = Identity::of(&row);
                    self.members.insert(pid, child);
                    pending.push(child);
                }
            }
        }
        Ok(())
    }

    /// The project file may narrow the launch tree to a worker. It never
    /// grants authority over a process solely because its number was written.
    pub fn register(&mut self, pid: u32) -> io::Result<Self> {
        self.snapshot()?;
        let root = self
            .members
            .get(&(pid as i32))
            .copied()
            .ok_or_else(|| io::Error::other("PID does not belong to this Terminal launch"))?;
        if !root.current()? {
            return Err(io::Error::other(
                "Terminal service exited during registration",
            ));
        }
        Ok(Self {
            root,
            members: HashMap::from([(root.pid, root)]),
        })
    }

    pub fn running(&self) -> io::Result<bool> {
        for member in self.members.values() {
            if member.current()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn stop(&mut self) -> io::Result<()> {
        self.snapshot()?;
        let mut failure = None;
        for sig in [Signal::SIGTERM, Signal::SIGINT] {
            for member in self.members.values() {
                if member.current()?
                    && let Err(err) = signal(member.pid, sig)
                {
                    failure.get_or_insert(err);
                }
            }
            if !self.running()? {
                return Ok(());
            }
            if sig == Signal::SIGTERM {
                thread::sleep(Duration::from_millis(500));
            }
        }
        let until = Instant::now() + Duration::from_secs(10);
        while self.running()? {
            if Instant::now() >= until {
                return Err(failure
                    .unwrap_or_else(|| io::Error::other("Terminal service is still running")));
            }
            thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }
}
