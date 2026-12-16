//! Transform a user-edited draft. Only explicit Save can touch a profile.
use super::Client;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use toml_edit::{DocumentMut, Item, Value as TomlValue};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Edit {
    pub name: String,
    pub value: String,
    pub enabled: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    pub text: String,
    pub edits: Vec<Edit>,
}

#[derive(Serialize)]
pub(super) struct Output {
    pub text: String,
    pub values: Vec<Edit>,
}

fn invalid() -> Error {
    // Parse errors may embed raw credentials. Never send them to the notification history.
    Error::new(
        "config",
        "Cannot edit these settings. Check the source file.",
    )
}

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Boolean,
    Number,
}
fn fields(client: Client) -> &'static [(&'static str, Kind)] {
    use Kind::*;
    match client {
        Client::Kimi => &[
            ("default_permission_mode", Text),
            ("default_thinking", Boolean),
            ("default_plan_mode", Boolean),
            ("telemetry", Boolean),
        ],
        Client::Codex => &[
            ("model", Text),
            ("model_reasoning_effort", Text),
            ("approval_policy", Text),
            ("sandbox_mode", Text),
        ],
        Client::ClaudeCode => &[
            ("theme", Text),
            ("model", Text),
            ("includeCoAuthoredBy", Boolean),
            ("cleanupPeriodDays", Number),
        ],
        Client::Antigravity => &[
            ("model", Text),
            ("enableTerminalSandbox", Boolean),
            ("toolPermission", Text),
        ],
        Client::OpenCode | Client::CopilotCli => &[],
    }
}

enum Draft {
    Json(Map<String, Value>),
    Toml(DocumentMut),
}
impl Draft {
    fn parse(client: Client, text: &str) -> Result<Self> {
        if matches!(client, Client::Codex | Client::Kimi) {
            return text
                .parse::<DocumentMut>()
                .map(Self::Toml)
                .map_err(|_| invalid());
        }
        if text.trim().is_empty() {
            return Ok(Self::Json(Map::new()));
        }
        serde_json::from_str(text)
            .map(Self::Json)
            .map_err(|_| invalid())
    }
    fn field(&self, name: &str, kind: Kind) -> Result<Option<Edit>> {
        let value = match self {
            Self::Json(data) => match data.get(name) {
                None => return Ok(None),
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                Some(Value::Bool(b)) => b.to_string(),
                _ => return Err(invalid()),
            },
            Self::Toml(data) => match data.get(name) {
                None => return Ok(None),
                Some(item) => {
                    if let Some(s) = item.as_str() {
                        s.to_owned()
                    } else if let Some(b) = item.as_bool() {
                        b.to_string()
                    } else {
                        return Err(invalid());
                    }
                }
            },
        };
        let value = if matches!(kind, Kind::Boolean) {
            (value == "true").to_string()
        } else {
            value
        };
        Ok(Some(Edit {
            name: name.to_owned(),
            enabled: true,
            value,
        }))
    }
    fn change(&mut self, edit: Edit, kind: Kind) -> Result<()> {
        let name = edit.name.as_str();
        let value = edit.value.trim();
        // An object or array in a simple field must be resolved in source mode.
        self.field(name, kind)?;
        let remove = !edit.enabled || (matches!(kind, Kind::Text) && value.is_empty());
        match self {
            Self::Json(data) => {
                if remove {
                    data.remove(name);
                    return Ok(());
                }
                let next = match kind {
                    Kind::Text => Value::from(value),
                    Kind::Boolean => Value::from(value.parse::<bool>().map_err(|_| invalid())?),
                    Kind::Number => {
                        if value.is_empty() {
                            Value::from(0)
                        } else if let Ok(n) = value.parse::<i64>() {
                            Value::from(n)
                        } else if let Ok(n) = value.parse::<f64>()
                            && n.is_finite()
                        {
                            Value::from(n)
                        } else {
                            data.remove(name);
                            return Ok(());
                        }
                    }
                };
                data.insert(edit.name, next);
            }
            Self::Toml(data) => {
                if remove {
                    data.remove(name);
                    return Ok(());
                }
                let mut next = match kind {
                    Kind::Boolean => TomlValue::from(value.parse::<bool>().map_err(|_| invalid())?),
                    Kind::Text => TomlValue::from(value),
                    Kind::Number => return Err(invalid()),
                };
                if let Some(previous) = data.get_mut(name).and_then(Item::as_value_mut) {
                    *next.decor_mut() = previous.decor().clone();
                    *previous = next;
                } else {
                    data.insert(name, Item::Value(next));
                }
            }
        }
        Ok(())
    }
}
pub(super) fn apply(client: Client, input: Input) -> Result<Output> {
    let names = fields(client);
    let Input { mut text, edits } = input;
    if text.len() > 8 * 1024 * 1024 || edits.len() > names.len() {
        return Err(invalid());
    }
    if names.is_empty() {
        return Ok(Output {
            text,
            values: Vec::new(),
        });
    }
    let mut draft = Draft::parse(client, &text)?;
    if !edits.is_empty() {
        for edit in edits {
            let kind = names
                .iter()
                .find(|(key, _)| *key == edit.name)
                .ok_or_else(invalid)?
                .1;
            draft.change(edit, kind)?;
        }
        text = match &draft {
            Draft::Json(data) => serde_json::to_string_pretty(data).map_err(|_| invalid())?,
            Draft::Toml(data) => data.to_string(),
        };
    }
    let mut values = Vec::new();
    for &(name, kind) in names {
        if let Some(field) = draft.field(name, kind)? {
            values.push(field)
        }
    }
    Ok(Output { text, values })
}
