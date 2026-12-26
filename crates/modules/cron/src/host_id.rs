//! Keep original numeric host IDs numeric. Web sites created by the Rust
//! registry instead carry opaque IDs. No hash, integer truncation or fallback
//! to the global group is permitted.
use flyenv_shared::wire::MAX_INTEGER;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged, try_from = "RawId")]
pub(crate) enum HostId {
    Legacy(u64),
    Site(String),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawId {
    Legacy(u64),
    Site(String),
}

impl TryFrom<RawId> for HostId {
    type Error = &'static str;
    fn try_from(raw: RawId) -> Result<Self, Self::Error> {
        match raw {
            RawId::Legacy(id) if id <= MAX_INTEGER => Ok(Self::Legacy(id)),
            RawId::Site(id)
                if !id.is_empty()
                    && id.len() <= 64
                    && id
                        .bytes()
                        .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
                    && !id
                        .parse::<u64>()
                        .is_ok_and(|n| n <= MAX_INTEGER && n.to_string() == id) =>
            {
                Ok(Self::Site(id))
            }
            _ => Err("Invalid Host identity"),
        }
    }
}

impl HostId {
    pub const GLOBAL: Self = Self::Legacy(0);

    pub fn includes(&self, actual: Option<&Self>) -> bool {
        self == actual.unwrap_or(&Self::GLOBAL)
    }
}
