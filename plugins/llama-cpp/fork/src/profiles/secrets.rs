use super::service_shape;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::{
    fs::{DirBuilder, File, OpenOptions, Permissions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

fn invalid_key() -> Error {
    Error::new(
        "invalidApiKey",
        "API key must contain 16–512 printable characters",
    )
}

fn printable(value: &str) -> bool {
    !value.chars().any(|c| c.is_ascii_control())
}

pub(super) fn create(owner: &Path, key: &str) -> Result<PathBuf> {
    if !(16..=512).contains(&key.encode_utf16().count()) || !printable(key) || key.trim().is_empty()
    {
        return Err(invalid_key());
    }
    let root = owner.join("secrets");
    match DirBuilder::new().mode(0o700).create(&root) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error.into()),
        _ => {}
    }
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(&root)?;
    // SAFETY: geteuid takes no arguments and has no memory prerequisites.
    let uid = unsafe { libc::geteuid() };
    if directory.metadata()?.uid() != uid {
        return Err(Error::new(
            "outsideRoot",
            "Expected an owned secrets directory",
        ));
    }
    directory.set_permissions(Permissions::from_mode(0o700))?;
    let mut key_file = tempfile::Builder::new()
        .prefix("api-key-")
        .suffix(".key")
        .tempfile_in(root)?;
    key_file
        .as_file()
        .set_permissions(Permissions::from_mode(0o600))?;
    key_file.write_all(key.as_bytes())?;
    key_file.as_file().sync_all()?;
    let (_, path) = key_file.keep().map_err(|e| e.error)?;
    Ok(path)
}

/// Used only for launch validation and its local health/observation requests.
pub(crate) fn read_key(path: &Path) -> Result<String> {
    if !path.is_absolute() {
        return Err(Error::new(
            "invalidApiKeyFile",
            "Select an absolute API key file",
        ));
    }
    let file: File = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let info = file.metadata()?;
    if !info.is_file() || info.nlink() != 1 || info.mode() & 0o077 != 0 {
        return Err(Error::new(
            "invalidApiKeyFile",
            "API key file must be a private regular file",
        ));
    }
    let mut raw = String::new();
    file.take(4097).read_to_string(&mut raw)?;
    let key = raw.trim();
    if raw.len() > 4096 || key.is_empty() || !printable(key) {
        return Err(Error::new(
            "invalidApiKeyFile",
            "API key file is empty or has invalid content",
        ));
    }
    Ok(key.to_owned())
}

pub(crate) fn validate_endpoint(service: &Value) -> Result<()> {
    service_shape(service)?;
    if let Some(key) = service["apiKeyFile"]
        .as_str()
        .filter(|path| !path.is_empty())
    {
        read_key(Path::new(key))?;
    } else if !matches!(
        service["host"].as_str(),
        Some("127.0.0.1" | "::1" | "localhost")
    ) {
        return Err(Error::new(
            "apiKeyRequired",
            "API key file required for non-loopback binding",
        ));
    }
    Ok(())
}
