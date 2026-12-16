//! c39c72d MemoryWorkspace.ts. The coordinator drains admitted requests
//! before entering maintenance. One worker owns the bounded receipt history.
mod backup;
mod directory;
mod journal;
#[cfg(test)]
mod tests;

use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use uuid::Uuid;

type Checked<T> = Result<T, &'static str>;
const INVALID: &str = "backup_invalid";
const FAILED: &str = "maintenance_failed";
const REQUIRED: &str = "restore_recovery_required";
const OWNER: &str = ".flyenv-owner.lock";
const MAX_ENTRIES: usize = 100_000;
const MAX_MANIFEST: usize = 16 * 1024 * 1024;

pub(super) fn recover(root: &Path) -> Checked<()> {
    journal::recover(root).map(|_| ()).map_err(|_| REQUIRED)
}

struct Receipt {
    id: String,
    method: String,
    path: String,
    result: Value,
}

#[derive(Default)]
pub(super) struct Maintenance {
    receipts: Mutex<VecDeque<Receipt>>,
    unavailable: AtomicBool,
    generation: AtomicU64,
}

fn failure(code: &str) -> Value {
    json!({"outcome":"failed","error_code":code})
}

fn operation_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

impl Maintenance {
    // The engine resets its scope state only for an admitted operation.
    // Receipt lookups and replays must not clear any unknown write barriers.
    pub(super) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }
    pub(super) fn unavailable(&self) -> bool {
        self.unavailable.load(Ordering::Acquire)
    }
    pub(super) fn call(&self, root: &Path, method: &str, args: &[Value]) -> Value {
        let Ok(mut receipts) = self.receipts.lock() else {
            return failure(FAILED);
        };
        if method == "maintenanceResult" {
            return receipts
                .iter()
                .find(|r| Some(r.id.as_str()) == args.first().and_then(Value::as_str))
                .map(|r| r.result.clone())
                .unwrap_or_else(
                    || json!({"outcome":"unknown","error_code":"maintenance_result_unavailable"}),
                );
        }
        if !matches!(method, "backup" | "restoreBackup") {
            return failure("invalid_method");
        }
        let Some(path) = args.first().and_then(Value::as_str) else {
            return failure("invalid_input");
        };
        let id = match args.get(1) {
            None => Uuid::new_v4().to_string(),
            Some(Value::String(id)) if operation_id(id) => id.clone(),
            _ => return failure("invalid_input"),
        };
        if let Some(entry) = receipts.iter().find(|r| r.id == id) {
            if entry.path == path && entry.method == method {
                return entry.result.clone();
            }
            return json!({"outcome":"conflict","error_code":"invalid_input"});
        }
        if self.unavailable() {
            return failure(REQUIRED);
        }
        self.generation.fetch_add(1, Ordering::AcqRel);
        let result = if method == "backup" {
            match backup::create(root, Path::new(path)) {
                Ok(data) => json!({"outcome":"success","data":data}),
                Err(code) => failure(code),
            }
        } else {
            journal::restore(root, Path::new(path))
        };
        if recover(root).is_err() {
            self.unavailable.store(true, Ordering::Release);
        }
        receipts.push_back(Receipt {
            id,
            method: method.into(),
            path: path.into(),
            result: result.clone(),
        });
        if receipts.len() > 100 {
            receipts.pop_front();
        }
        result
    }
}
