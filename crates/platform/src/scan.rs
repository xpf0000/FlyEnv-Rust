use std::{
    io,
    sync::{
        Condvar, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

const SCAN_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_SCANS: usize = 2;

struct Slots {
    active: Mutex<usize>,
    changed: Condvar,
}

static SLOTS: Slots = Slots {
    active: Mutex::new(0),
    changed: Condvar::new(),
};

#[derive(Default)]
pub struct ScanControl(AtomicU64);

pub struct ScanPermit<'a> {
    control: &'a ScanControl,
    revision: u64,
    slots: &'a Slots,
    deadline: Instant,
}

fn timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "version scan deadline exceeded")
}

impl Slots {
    fn acquire<'a>(
        &'a self,
        control: &'a ScanControl,
        revision: u64,
        deadline: Instant,
    ) -> io::Result<ScanPermit<'a>> {
        let mut count = self
            .active
            .lock()
            .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        loop {
            control.check(revision)?;
            let left = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(timeout)?;
            if *count < MAX_SCANS {
                *count += 1;
                return Ok(ScanPermit {
                    slots: self,
                    control,
                    revision,
                    deadline,
                });
            }
            (count, _) = self
                .changed
                .wait_timeout(count, left.min(Duration::from_millis(100)))
                .map_err(|_| io::Error::other("version scan lock poisoned"))?;
        }
    }
}

impl ScanControl {
    pub fn start(&self) -> io::Result<ScanPermit<'_>> {
        let revision = self.0.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        SLOTS.changed.notify_all();
        SLOTS.acquire(self, revision, Instant::now() + SCAN_TIMEOUT)
    }

    fn check(&self, revision: u64) -> io::Result<()> {
        crate::command::check_active()?;
        if self.0.load(Ordering::Acquire) == revision {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "version scan superseded",
            ))
        }
    }
}

impl ScanPermit<'_> {
    pub fn check(&self) -> io::Result<()> {
        self.control.check(self.revision)?;
        self.deadline
            .checked_duration_since(Instant::now())
            .map(|_| ())
            .ok_or_else(timeout)
    }
}

impl Drop for ScanPermit<'_> {
    fn drop(&mut self) {
        let mut count = self.slots.active.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        self.slots.changed.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permits_limit_work_and_reject_expired_or_superseded_scans() {
        let slots = Slots {
            active: Mutex::new(0),
            changed: Condvar::new(),
        };
        let controls: [ScanControl; 3] = Default::default();
        let deadline = Instant::now() + Duration::from_secs(30);
        let first = slots.acquire(&controls[0], 0, deadline).unwrap();
        let second = slots.acquire(&controls[1], 0, deadline).unwrap();
        assert_eq!(*slots.active.lock().unwrap(), MAX_SCANS);
        assert!(slots.acquire(&controls[2], 0, Instant::now()).is_err());
        controls[0].0.fetch_add(1, Ordering::Release);
        assert_eq!(
            first.check().unwrap_err().kind(),
            io::ErrorKind::Interrupted
        );
        drop(first);
        let third = slots.acquire(&controls[2], 0, deadline).unwrap();
        drop((second, third));
        assert_eq!(*slots.active.lock().unwrap(), 0);
    }
}
