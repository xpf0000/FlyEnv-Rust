//! The renderer reads these three records together. Stage one atomic input
//! for the plugin, which is not allowed to open its catalogue or model files
//! until the user has enabled it. A bad V2 can never select an older V1.
use super::*;
use crate::desktop_storage::reader::Items;
use serde::Deserialize;

const V1: &str = "flyenv-llama-cpp-settings";
const V2: &str = "flyenv-llama-cpp-settings-v2";
const MODELS: &str = "flyenv-llama-cpp-models";

impl Targets<'_> {
    pub(in crate::desktop_storage) fn stage_llama(
        &self,
        rows: &mut Items,
        indexed: bool,
        now: f64,
        progress: &mut Progress<'_>,
    ) -> Result<bool> {
        let mut names = Vec::new();
        let mut staged = json!({});
        let mut failed = false;
        for (key, field) in [
            (V2, "settingsV2"),
            (MODELS, "models"),
            (V1, "legacySettings"),
        ] {
            let source = if indexed {
                key.to_owned()
            } else {
                format!("{}{key}", keys::FALLBACK)
            };
            let Some(raw) = rows.remove(&source) else {
                continue;
            };
            if progress.report.processed(key) {
                continue;
            }
            let parsed = raw.and_then(|raw| {
                let mut data = keys::unpack(raw.clone(), keys::Encoding::Async, !indexed, now)?;
                if !indexed
                    && key == V2
                    && let Some(value) = data.as_mut()
                    && value["modelProfiles"].is_object()
                {
                    let envelope: Envelope =
                        serde_json::from_str(raw.as_str().ok_or_else(invalid)?)
                            .map_err(|_| invalid())?;
                    value["profileOrder"] = json!(envelope.data.profiles);
                }
                Ok(data)
            });
            match parsed {
                Ok(None) => {
                    progress
                        .report
                        .items
                        .insert(key.to_string(), Outcome::Expired);
                }
                Ok(Some(value)) => {
                    names.push(key);
                    staged[field] = value;
                }
                // The old renderer does not attempt V1 if it found V2.
                Err(_) if key == V1 && !staged["settingsV2"].is_null() => {}
                Err(_) => {
                    names.push(key);
                    failed = true;
                }
            }
        }
        if names.is_empty() {
            return Ok(false);
        }
        let outcome = if failed {
            Outcome::Failed
        } else {
            writer::create(self.dir, "flyenv-llama-cpp-desktop.json", &staged)
                .unwrap_or(Outcome::Failed)
        };
        for name in names {
            progress.report.items.insert(name.to_owned(), outcome);
        }
        progress.report.save(progress.dir, progress.revision)?;
        Ok(outcome == Outcome::Failed)
    }
}

// localForage's localStorage driver serializes to JSON instead of V8. Keep
// Object.keys order here as well, without changing serde_json globally.
#[derive(Deserialize)]
struct Envelope {
    data: Profiles,
}
#[derive(Deserialize)]
struct Profiles {
    #[serde(rename = "modelProfiles", deserialize_with = "order")]
    profiles: Vec<String>,
}
fn order<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    struct Order;
    impl<'de> serde::de::Visitor<'de> for Order {
        type Value = Vec<String>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("model profiles")
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(
            self,
            mut map: M,
        ) -> std::result::Result<Vec<String>, M::Error> {
            let mut keys = Vec::new();
            while let Some(key) = map.next_key()? {
                keys.push(key);
                map.next_value::<serde::de::IgnoredAny>()?;
            }
            Ok(keys)
        }
    }
    d.deserialize_map(Order)
}
