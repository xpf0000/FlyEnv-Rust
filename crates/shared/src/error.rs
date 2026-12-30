use serde::Serialize;
use std::{
    fmt, io,
    sync::{Mutex, MutexGuard},
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, Serialize)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
    /// Retain a classification when an owner translates a lower-level error.
    /// Only static codes cross this boundary, never request bodies or secrets.
    #[serde(rename = "causeCode", skip_serializing_if = "Option::is_none")]
    pub cause_code: Option<&'static str>,
}

impl Error {
    pub fn new(code: &'static str, message: impl ToString) -> Self {
        Self {
            code,
            message: message.to_string(),
            cause_code: None,
        }
    }

    pub fn with_cause_code(mut self, code: &'static str) -> Self {
        self.cause_code = Some(code);
        self
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for Error {}
impl From<fmt::Error> for Error {
    fn from(error: fmt::Error) -> Self {
        Self::new("format", error)
    }
}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        let code = match e.kind() {
            io::ErrorKind::NotFound => "missing",
            io::ErrorKind::PermissionDenied => "permission",
            io::ErrorKind::AddrInUse => "portInUse",
            _ => "io",
        };
        Self::new(code, e)
    }
}
pub fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| Error::new("internal", "worker lock poisoned"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_io_error_codes_and_details() {
        for (kind, code) in [
            (io::ErrorKind::NotFound, "missing"),
            (io::ErrorKind::PermissionDenied, "permission"),
            (io::ErrorKind::AddrInUse, "portInUse"),
            (io::ErrorKind::Interrupted, "io"),
        ] {
            let error = Error::from(io::Error::new(kind, "fixture"));
            assert_eq!(error.code, code);
            assert_eq!(error.message, "fixture");
            assert_eq!(error.to_string(), format!("{code}: fixture"));
        }
    }

    #[test]
    fn lock_surfaces_poisoning_in_the_shared_error_contract() {
        let value = Mutex::new(41);
        *lock(&value).unwrap() += 1;
        assert_eq!(*lock(&value).unwrap(), 42);
        let _ = std::panic::catch_unwind(|| {
            let _guard = value.lock().unwrap();
            panic!("fixture");
        });
        assert_eq!(lock(&value).unwrap_err().code, "internal");
    }
}
