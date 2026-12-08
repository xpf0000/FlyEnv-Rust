use super::*;
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom};

const LOG_CHUNK: u64 = 64 * 1024;
const MAX_CONFIG: u64 = 8 * 1024 * 1024;
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Copy)]
enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}
fn decode(bytes: &[u8]) -> Result<(Encoding, String)> {
    let encoding = if bytes.starts_with(&[255, 254]) {
        Encoding::Utf16Le
    } else if bytes.starts_with(&[254, 255]) {
        Encoding::Utf16Be
    } else if bytes.starts_with(&[239, 187, 191]) {
        Encoding::Utf8Bom
    } else {
        Encoding::Utf8
    };
    let text = match encoding {
        Encoding::Utf16Le | Encoding::Utf16Be => {
            if !bytes.len().is_multiple_of(2) {
                return Err(Error::new("encoding", "Incomplete UTF-16 code unit"));
            }
            let units: Vec<_> = bytes[2..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| {
                    if matches!(encoding, Encoding::Utf16Le) {
                        u16::from_le_bytes([c[0], c[1]])
                    } else {
                        u16::from_be_bytes([c[0], c[1]])
                    }
                })
                .collect();
            String::from_utf16(&units).map_err(|e| Error::new("encoding", e))?
        }
        _ => std::str::from_utf8(if matches!(encoding, Encoding::Utf8Bom) {
            &bytes[3..]
        } else {
            bytes
        })
        .map_err(|e| Error::new("encoding", e))?
        .to_owned(),
    };
    Ok((encoding, text))
}
fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [b"\xef\xbb\xbf".as_slice(), text.as_bytes()].concat(),
        Encoding::Utf16Le => [0xff, 0xfe]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
            .collect(),
        Encoding::Utf16Be => [0xfe, 0xff]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_be_bytes))
            .collect(),
    }
}
fn read_bounded(file: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(file)?
        .take(MAX_CONFIG + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CONFIG {
        return Err(Error::new("size", "Configuration exceeds 8 MiB"));
    }
    Ok(bytes)
}
fn anchor(file: &mut File, offset: u64) -> Result<String> {
    let size = 32.min(offset);
    file.seek(SeekFrom::Start(offset - size))?;
    let mut bytes = vec![0; size as usize];
    file.read_exact(&mut bytes)?;
    Ok(digest(&bytes))
}
impl Backend {
    pub(crate) fn read_config(&self) -> Result<Value> {
        let path = self.config();
        let bytes = read_bounded(&self.checked_file(&path)?)?;
        let (_, text) = decode(&bytes)?;
        Ok(json!({"path":path,"text":text,"revision":digest(&bytes)}))
    }
    pub(crate) fn save_config(&self, text: &str, revision: &str) -> Result<Value> {
        let _write = lock(&self.file_write)?;
        let path = self.checked_file(&self.config())?;
        let original = read_bounded(&path)?;
        if digest(&original) != revision {
            return Err(Error::new(
                "conflict",
                "Configuration changed on disk; reload before saving",
            ));
        }
        let (enc, old) = decode(&original)?;
        // Respect read-only files even when atomic replacement in their directory is possible.
        let permissions = File::options()
            .write(true)
            .open(&path)?
            .metadata()?
            .permissions();
        let unix = text.replace("\r\n", "\n");
        let formatted = if old.contains("\r\n") {
            unix.replace('\n', "\r\n")
        } else {
            unix
        };
        let bytes = encode(&formatted, enc);
        if bytes.len() as u64 > MAX_CONFIG {
            return Err(Error::new("size", "Configuration exceeds 8 MiB"));
        }
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing config directory"))?;
        let mut out = tempfile::NamedTempFile::new_in(parent)?;
        out.write_all(&bytes)?;
        out.as_file().set_permissions(permissions)?;
        out.as_file().sync_all()?;
        if self.checked_file(&self.config())? != path || digest(&read_bounded(&path)?) != revision {
            return Err(Error::new("conflict", "Configuration changed during save"));
        }
        out.persist(path).map_err(|e| e.error)?;
        Ok(json!({"path":self.config(),"text":formatted,"revision":digest(&bytes)}))
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        match kind {
            "access" | "error" => Ok(self.prefix().join("logs").join(format!("{kind}.log"))),
            _ => Err(Error::new("argument", "Expected access or error log")),
        }
    }
    pub(crate) fn clear_log(&self, kind: &str) -> Result<Value> {
        let _write = lock(&self.file_write)?;
        let path = self.checked_log(&self.log_path(kind)?)?;
        File::options().write(true).open(path)?.set_len(0)?;
        self.logs(kind, None)
    }
    pub(crate) fn logs(&self, kind: &str, cursor: Option<&Value>) -> Result<Value> {
        let path = self.log_path(kind)?;
        if !path.try_exists()? {
            return Ok(json!({"path":path,"text":"","reset":true,"exists":false,"cursor":null}));
        }
        let mut file = File::open(self.checked_log(&path)?)?;
        let meta = file.metadata()?;
        #[cfg(unix)]
        let id = {
            use std::os::unix::fs::MetadataExt;
            format!("{}-{}", meta.dev(), meta.ino())
        };
        #[cfg(not(unix))]
        let id = format!("{:?}", meta.created()?);
        let len = meta.len();
        let c = cursor.unwrap_or(&Value::Null);
        let offset = c["offset"].as_u64().unwrap_or(0);
        let valid = c["id"] == id
            && c["kind"] == kind
            && offset <= len
            && c["anchor"] == anchor(&mut file, offset)?;
        let start = if valid {
            offset
        } else {
            len.saturating_sub(LOG_CHUNK)
        };
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        (&mut file).take(LOG_CHUNK).read_to_end(&mut bytes)?;
        let skip = if !valid && start > 0 {
            bytes
                .iter()
                .take(3)
                .take_while(|b| **b & 0xc0 == 0x80)
                .count()
        } else {
            0
        };
        // Defer a split UTF-8 sequence until the next chunk arrives.
        let mut end = bytes.len();
        for n in 1..=3.min(end - skip) {
            let tail = &bytes[end - n..];
            if let Err(e) = std::str::from_utf8(tail)
                && e.valid_up_to() == 0
                && e.error_len().is_none()
            {
                end -= n;
                break;
            }
        }
        let text = String::from_utf8_lossy(&bytes[skip..end]);
        let next = start + end as u64;
        Ok(
            json!({"path":path,"text":text,"reset":!valid,"exists":true,"cursor":{"kind":kind,"id":id,"offset":next,"anchor":anchor(&mut file,next)?}}),
        )
    }
}
