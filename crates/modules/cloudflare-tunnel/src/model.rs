use super::api;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct Zone {
    pub id: String,
    pub name: String,
    pub account_id: String,
    pub account_name: String,
}
fn http() -> String {
    "http".into()
}
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rule {
    pub id: String,
    pub subdomain: String,
    pub zone_id: String,
    pub zone_name: String,
    pub local_service: String,
    #[serde(default = "http")]
    pub protocol: String,
}
impl Rule {
    pub fn validate(&self) -> Result<()> {
        if !matches!(self.protocol.as_str(), "http" | "https") {
            return Err(Error::new("protocol", "Invalid protocol"));
        }
        api::validate_rule(self)
    }
    pub fn domain(&self) -> String {
        format!("{}.{}", self.subdomain, self.zone_name).to_ascii_lowercase()
    }
}
pub(super) fn uid() -> String {
    let mut bytes = rand::random::<[u8; 16]>();
    bytes[6] = (bytes[6] & 15) | 64;
    bytes[8] = (bytes[8] & 63) | 128;
    let hex = format!("{:032x}", u128::from_be_bytes(bytes));
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct Tunnel {
    pub id: String,
    #[serde(default)]
    pub tunnel_name: String,
    pub tunnel_id: String,
    pub cloudflared_bin: String,
    pub account_id: String,
    pub dns: Vec<Rule>,
    #[serde(default = "uid")]
    pub revision: String,
    #[serde(skip_deserializing)]
    pub pid: Option<u32>,
    #[serde(skip_deserializing)]
    pub busy: bool,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct Entry {
    #[serde(flatten)]
    pub item: Tunnel,
    pub api_token: String,
}
#[derive(Serialize)]
pub(super) struct State {
    pub items: Vec<Tunnel>,
    pub licensed: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Action {
    Start,
    Stop,
    Restart,
}
macro_rules! request {
($name:ident {$($key:ident:$ty:ty),*})=>{
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(super) struct $name {$(pub $key:$ty),*}
}
}
request!(Empty {});
request!(Zones {
    id: String,
    api_token: String
});
request!(Add {
    cloudflared_bin: String,
    api_token: String,
    account_id: String,
    rule: Rule
});
request!(Edit {
    id: String,
    revision: String,
    cloudflared_bin: String
});
request!(Change {
    id: String,
    revision: String,
    rule: Rule
});
request!(Delete {
    id: String,
    revision: String,
    rule_id: String
});
request!(Control {
    id: String,
    action: Action
});
request!(CopyToken {
    id: String,
    revision: String
});
