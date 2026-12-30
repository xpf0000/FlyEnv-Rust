use super::{Authorize, Snapshot, conflict, digest, invalid, unavailable};
use crate::system_hosts::LIMIT;
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_shared::{Error, Result};
use std::{
    fs::File,
    io::{self, Read, Seek, Write},
};

pub(super) struct Access {
    pub open: Box<dyn Fn(bool) -> io::Result<(File, String)> + Send + Sync>,
    pub authorize: Option<Authorize>,
    pub flush: Box<dyn Fn() -> Result<()> + Send + Sync>,
}

fn validate(content: &str) -> Result<()> {
    if content.len() > LIMIT || content.contains('\0') {
        return Err(invalid());
    }
    Ok(())
}

fn read(file: &File, id: String) -> Result<Snapshot> {
    let mut content = String::new();
    file.take(LIMIT as u64 + 1).read_to_string(&mut content)?;
    validate(&content)?;
    Ok(Snapshot { id, content })
}

fn store(file: &mut File, content: &str) -> io::Result<()> {
    file.rewind()?;
    file.write_all(content.as_bytes())?;
    file.set_len(content.len() as u64)?;
    file.sync_all()
}

impl Access {
    // Keep the ordinary pre-confirmation conflict check. Access denied on a
    // previously protected read is handled by the single verified write.
    pub fn shown(&self, previous: &Snapshot) -> Result<Snapshot> {
        match (self.open)(false) {
            Ok((file, id)) => {
                let current = read(&file, id)?;
                if current != *previous {
                    return Err(conflict());
                }
                Ok(current)
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(previous.clone()),
            Err(error) => Err(error.into()),
        }
    }

    fn permission(&self, expected: &str, body: Option<&str>, closing: bool) -> Result<String> {
        self.authorize.as_ref().ok_or_else(unavailable)?(expected, body, closing)
    }
    pub fn snapshot(&self, closing: bool) -> Result<Snapshot> {
        match (self.open)(false) {
            Ok((file, id)) => read(&file, id),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let raw = self.permission("hosts-v1", None, closing)?;
                let (id, encoded) = raw.split_once('.').ok_or_else(invalid)?;
                if id.len() != 24 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(invalid());
                }
                let content = String::from_utf8(STANDARD.decode(encoded).map_err(|_| invalid())?)
                    .map_err(|_| invalid())?;
                validate(&content)?;
                Ok(Snapshot {
                    id: id.to_string(),
                    content,
                })
            }
            Err(e) => Err(e.into()),
        }
    }

    pub fn change(&self, previous: &Snapshot, next: &str, closing: bool) -> Result<bool> {
        if next == previous.content {
            return Ok(false);
        }
        self.replace(previous, next, closing)
    }

    pub fn replace(&self, previous: &Snapshot, next: &str, closing: bool) -> Result<bool> {
        validate(next)?;
        match (self.open)(true) {
            Ok((mut file, id)) => {
                let current = read(&file, id)?;
                if current != *previous {
                    return Err(conflict());
                }
                if current.content == next {
                    return Ok(false);
                }
                if let Err(error) = store(&mut file, next) {
                    store(&mut file, &current.content).map_err(|_| {
                        Error::new("hostsWrite", "Windows hosts write and restore failed")
                    })?;
                    return Err(error.into());
                }
                Ok(true)
            }
            // A sharing violation, I/O failure, or uncertain write must never
            // switch routes. Only a denied open can ask for authorization.
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let expected = format!("{}.{}", previous.id, digest(&previous.content));
                let body = STANDARD.encode(next);
                match self.permission(&expected, Some(&body), closing)?.as_str() {
                    "changed" if previous.content != next => Ok(true),
                    "unchanged" if previous.content == next => Ok(false),
                    _ => Err(Error::new(
                        "helperUncertain",
                        "No confirmed Windows hosts result",
                    )),
                }
            }
            Err(e) => Err(e.into()),
        }
    }
}
