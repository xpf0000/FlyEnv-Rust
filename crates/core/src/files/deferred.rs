//! The desktop can postpone default creation for individual documents
//! while an older source is unavailable. A module can be reached through
//! several APIs, so only its common missing-file initializer consults this.
use super::*;
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

struct Reservation {
    files: BTreeSet<PathBuf>,
    reason: Error,
}

static PENDING: Mutex<Vec<Arc<Reservation>>> = Mutex::new(Vec::new());

/// Lives exactly as long as the owning application. No marker files are
/// left behind on crashes. An unrelated profile keeps its normal defaults.
#[must_use]
pub struct DeferredDefaults(Arc<Reservation>);

impl DeferredDefaults {
    pub fn reserve(files: BTreeSet<PathBuf>, reason: Error) -> Self {
        let reservation = Arc::new(Reservation { files, reason });
        PENDING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(reservation.clone());
        Self(reservation)
    }

    pub fn check(path: &Path) -> Result<()> {
        let pending = flyenv_shared::lock(&PENDING)?;
        if let Some(item) = pending.iter().find(|r| r.files.contains(path)) {
            return Err(item.reason.clone());
        }
        Ok(())
    }
}

impl Drop for DeferredDefaults {
    fn drop(&mut self) {
        PENDING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|r| !Arc::ptr_eq(&self.0, r));
    }
}

#[test]
fn reservations_are_path_and_lifetime_scoped() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("pending");
    let reserve =
        || DeferredDefaults::reserve(BTreeSet::from([file.clone()]), Error::new("busy", "busy"));
    let first = reserve();
    let second = reserve();
    assert!(DeferredDefaults::check(&file).is_err());
    assert!(DeferredDefaults::check(&root.path().join("another")).is_ok());
    drop(first);
    assert!(DeferredDefaults::check(&file).is_err());
    drop(second);
    assert!(DeferredDefaults::check(&file).is_ok());
}
