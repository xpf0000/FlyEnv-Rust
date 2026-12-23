//! Read only the GGUF metadata and tensor directory. The cache, role precedence
//! and limits mirror plugins/llamacpp/fork/gguf.ts.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::File,
    os::unix::fs::FileExt,
    time::{Duration, Instant},
};

#[cfg(test)]
use std::{os::unix::fs::OpenOptionsExt, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Main,
    Projector,
    DraftOrMtp,
    Shard,
    Support,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Description {
    pub role: Role,
    pub valid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, Value>,
}

const BLOCK: usize = 65536;
const LIMIT: &str = "GGUF metadata inspection time limit";
const BUDGET: &str = "GGUF inspection budget exceeded";
const TRUNCATED: &str = "Truncated GGUF metadata";
type Parse<T> = Result<T, &'static str>;

struct Reader {
    file: File,
    end: u64,
    deadline: Instant,
    budget: usize,
    cursor: u64,
    start: u64,
    cache: Vec<u8>,
}

impl Reader {
    fn advance(&mut self, n: u64) -> Parse<u64> {
        if Instant::now() > self.deadline {
            return Err(LIMIT);
        }
        let old = self.cursor;
        self.cursor = old
            .checked_add(n)
            .filter(|off| *off <= self.end)
            .ok_or(TRUNCATED)?;
        Ok(old)
    }
    fn bytes(&mut self, n: usize) -> Parse<&[u8]> {
        if n > BLOCK {
            return Err("GGUF string too long");
        }
        let offset = self.advance(n as u64)?;
        if self.cursor - self.start > self.cache.len() as u64 {
            self.start = offset;
            let size = (self.end - offset).min(BLOCK as u64) as usize;
            self.budget = self.budget.checked_sub(size).ok_or(BUDGET)?;
            self.cache.resize(size, 0);
            self.file
                .read_exact_at(&mut self.cache, offset)
                .map_err(|_| TRUNCATED)?;
        }
        let begin = (offset - self.start) as usize;
        Ok(&self.cache[begin..begin + n])
    }
    fn u32(&mut self) -> Parse<u32> {
        Ok(u32::from_le_bytes(
            self.bytes(4)?.try_into().map_err(|_| TRUNCATED)?,
        ))
    }
    fn u64(&mut self) -> Parse<u64> {
        let value = u64::from_le_bytes(self.bytes(8)?.try_into().map_err(|_| TRUNCATED)?);
        if value > (1 << 53) - 1 {
            return Err("Invalid GGUF integer");
        }
        Ok(value)
    }
    fn string(&mut self) -> Parse<String> {
        let size = self.u64()?;
        Ok(String::from_utf8_lossy(self.bytes(size as usize)?).into_owned())
    }
    fn skip(&mut self, kind: u32) -> Parse<()> {
        let (kind, count) = if kind == 9 {
            let ty = self.u32()?;
            let n = self.u64()?;
            if n > 10_000_000 || ty == 9 {
                return Err("Invalid GGUF array");
            }
            (ty, n)
        } else {
            (kind, 1)
        };
        if kind == 8 {
            for _ in 0..count {
                let size = self.u64()?;
                self.advance(size)?;
            }
        } else {
            let width = match kind {
                0 | 1 | 7 => 1,
                2 | 3 => 2,
                4..=6 => 4,
                10..=12 => 8,
                _ => return Err("Invalid GGUF value"),
            };
            self.advance(count * width)?;
        }
        Ok(())
    }
    fn parse(&mut self) -> Parse<Description> {
        if self.bytes(4)? != b"GGUF" {
            return Err("Not a GGUF file");
        }
        if !matches!(self.u32()?, 2 | 3) {
            return Err("Unsupported GGUF version");
        }
        let tensors = self.u64()?;
        let fields = self.u64()?;
        if tensors > 1_000_000 || fields > 1_000_000 {
            return Err("Invalid GGUF counts");
        }
        let mut metadata = BTreeMap::new();
        for _ in 0..fields {
            let key = self.string()?;
            let ty = self.u32()?;
            let value = match ty {
                8 if matches!(
                    key.as_str(),
                    "general.architecture"
                        | "general.type"
                        | "general.name"
                        | "tokenizer.ggml.model"
                ) =>
                {
                    Value::String(self.string()?)
                }
                7 if key.starts_with("clip.") || key.contains("mtp") => {
                    Value::Bool(self.bytes(1)?[0] != 0)
                }
                _ => {
                    self.skip(ty)?;
                    continue;
                }
            };
            metadata.insert(key, value);
        }
        let (mut embedding, mut block, mut vision, mut draft) = (false, false, false, false);
        for _ in 0..tensors {
            let name = self.string()?;
            embedding |= name == "token_embd.weight";
            block |= name.starts_with("blk.0.");
            vision |= ["v.", "a.", "mm.", "audio.", "vision."]
                .iter()
                .any(|prefix| name.starts_with(prefix));
            draft |= ["mtp", "draft", "dflash"]
                .iter()
                .any(|term| name.contains(term));
            let dims = self.u32()?;
            if dims > 4 {
                return Err("Invalid tensor dimensions");
            }
            self.advance(u64::from(dims) * 8 + 12)?;
        }
        let architecture = metadata
            .get("general.architecture")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let role = if architecture == "clip" || vision {
            Role::Projector
        } else if architecture == "dflash"
            || metadata.get("general.type").and_then(Value::as_str) == Some("adapter")
        {
            Role::DraftOrMtp
        } else if embedding && block {
            Role::Main
        } else if draft {
            Role::DraftOrMtp
        } else {
            Role::Unknown
        };
        Ok(Description {
            role,
            valid: true,
            architecture: Some(architecture),
            metadata,
            reason: None,
        })
    }
}
#[cfg(test)]
fn inspect(path: &Path) -> flyenv_shared::Result<Description> {
    inspect_file(open(path)?)
}

pub(crate) fn inspect_file(file: File) -> flyenv_shared::Result<Description> {
    inspect_open_file(file, 16 * 1024 * 1024, Duration::from_secs(2))
}

#[cfg(test)]
fn open(path: &Path) -> flyenv_shared::Result<File> {
    Ok(File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?)
}

#[cfg(test)]
fn inspect_with_limit(
    path: &Path,
    budget: usize,
    duration: Duration,
) -> flyenv_shared::Result<Description> {
    inspect_open_file(open(path)?, budget, duration)
}

fn inspect_open_file(
    file: File,
    budget: usize,
    duration: Duration,
) -> flyenv_shared::Result<Description> {
    let info = file.metadata()?;
    if !info.is_file() {
        return Err(flyenv_shared::Error::new(
            "model",
            "Expected a regular model file",
        ));
    }
    let mut reader = Reader {
        file,
        end: info.len(),
        deadline: Instant::now() + duration,
        budget,
        cursor: 0,
        start: 0,
        cache: Vec::new(),
    };
    Ok(reader.parse().unwrap_or_else(|reason| Description {
        valid: matches!(reason, LIMIT | BUDGET),
        role: Role::Unknown,
        architecture: None,
        reason: Some(reason.into()),
        metadata: Default::default(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(arch: &str, names: &[&str]) -> Vec<u8> {
        let mut data = b"GGUF".to_vec();
        data.extend(3u32.to_le_bytes());
        data.extend((names.len() as u64).to_le_bytes());
        data.extend(1u64.to_le_bytes());
        let string = |data: &mut Vec<u8>, s: &str| {
            data.extend((s.len() as u64).to_le_bytes());
            data.extend(s.as_bytes());
        };
        string(&mut data, "general.architecture");
        data.extend(8u32.to_le_bytes());
        string(&mut data, arch);
        for name in names {
            string(&mut data, name);
            data.extend(1u32.to_le_bytes());
            data.extend([0; 20]);
        }
        data
    }
    #[test]
    fn metadata_and_tensor_names_take_priority_over_filename() -> flyenv_shared::Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("ordinary.gguf");
        for (arch, tensor, role) in [
            ("clip", "blk.0.ffn", Role::Projector),
            ("llama", "vision.patch", Role::Projector),
            ("llama", "blk.0.mtp", Role::Main),
            ("llama", "draft.foo", Role::DraftOrMtp),
            ("dflash", "blk.0.ffn", Role::DraftOrMtp),
            ("unknown", "output", Role::Unknown),
        ] {
            std::fs::write(&path, sample(arch, &["token_embd.weight", tensor]))?;
            let info = inspect(&path)?;
            assert!(info.valid);
            assert_eq!(info.role, role);
            assert_eq!(info.architecture.as_deref(), Some(arch));
        }
        Ok(())
    }
    #[test]
    fn exhaustion_is_distinct_from_truncation() -> flyenv_shared::Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("model.gguf");
        let mut bytes = sample("llama", &["token_embd.weight", "blk.0.x"]);
        std::fs::write(&path, &bytes)?;
        let limited = inspect_with_limit(&path, 1, Duration::from_secs(1))?;
        assert!(limited.valid && limited.role == Role::Unknown);
        assert_eq!(limited.reason.as_deref(), Some(BUDGET));
        bytes.pop();
        std::fs::write(&path, &bytes)?;
        assert!(!inspect(&path)?.valid);
        bytes[8..16].fill(255);
        std::fs::write(&path, &bytes)?;
        assert!(!inspect(&path)?.valid);
        Ok(())
    }
}
