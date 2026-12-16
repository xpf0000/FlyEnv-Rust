//! ProjectRegistry.relink at c39c72d. The engine runs this operation behind
//! the workspace maintenance barrier. Only the registry mapping is rewritten.
use super::{CORRUPT, Checked, PREVIOUS, UNAVAILABLE, failure, is_uuid, load, persist, read, scan};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

const INVALID: &str = "invalid_input";
const BAD_PATH: &str = "invalid_project_path";
const MAX_PROOFS: usize = 128;

struct Request<'a> {
    id: &'a str,
    expected: &'a str,
    new: &'a str,
    selected: Option<&'a str>,
    merge: Option<(&'a str, u64)>,
}
fn path(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.is_empty() && !s.contains('\0') && s.encode_utf16().count() <= 8192)
}
impl<'a> Request<'a> {
    fn parse(input: &'a Value) -> Checked<Self> {
        let map = input.as_object().ok_or(INVALID)?;
        if map.keys().any(|k| {
            !matches!(
                k.as_str(),
                "projectId"
                    | "expectedPath"
                    | "newPath"
                    | "selectedPath"
                    | "mergeWith"
                    | "mergeRevision"
            )
        }) {
            return Err(INVALID);
        }
        let id = input["projectId"]
            .as_str()
            .filter(|id| is_uuid(id))
            .ok_or(INVALID)?;
        let merge = if map.contains_key("mergeWith") || map.contains_key("mergeRevision") {
            let other = input["mergeWith"]
                .as_str()
                .filter(|s| is_uuid(s) && *s != id)
                .ok_or(INVALID)?;
            let revision = input["mergeRevision"]
                .as_u64()
                .filter(|n| *n <= 9_007_199_254_740_991)
                .ok_or(INVALID)?;
            Some((other, revision))
        } else {
            None
        };
        Ok(Self {
            id,
            expected: path(&input["expectedPath"]).ok_or(INVALID)?,
            new: path(&input["newPath"])
                .filter(|s| Path::new(s).is_absolute())
                .ok_or(INVALID)?,
            selected: path(&input["selectedPath"]).filter(|s| Path::new(s).is_absolute()),
            merge,
        })
    }
}

// Preserve the UI's exact path (including aliases and trailing separator) only
// when it identifies the old project or a confirmed destination group.
fn matches_selection(selected: &str, sources: &[&str]) -> bool {
    let mut normalized = PathBuf::new();
    for part in Path::new(selected).components() {
        match part {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => (),
            _ => normalized.push(part),
        }
    }
    if normalized.to_str().is_some_and(|p| sources.contains(&p)) {
        return true;
    }
    let resolved = Path::new(selected).canonicalize().ok().or_else(|| {
        // A deleted project may still be selectable via its surviving parent.
        Some(
            normalized
                .parent()?
                .canonicalize()
                .ok()?
                .join(normalized.file_name()?),
        )
    });
    resolved
        .as_deref()
        .and_then(Path::to_str)
        .is_some_and(|p| sources.contains(&p))
}

fn group<'a>(entries: &'a [Value], id: &str) -> Vec<&'a Value> {
    let mut members: Vec<_> = entries
        .iter()
        .filter(|v| v["merged_into"] == id || v["id"] == id)
        .collect();
    members.sort_by_key(|v| (v["id"] != id, v["id"].as_str()));
    members
}

#[derive(Clone, PartialEq)]
struct Key {
    project: String,
    expected: String,
    destination: String,
    hint: Option<String>,
}
#[derive(Clone)]
struct Proof {
    source: String,
    selected: Option<String>,
}

#[derive(Default)]
pub struct Relink {
    proofs: Mutex<VecDeque<(Key, Proof)>>,
}
impl Relink {
    pub fn reset(&self) {
        self.proofs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
    pub fn apply(&self, root: &Path, input: &Value) -> Value {
        self.run(root, input).unwrap_or_else(|code| {
            if code == "project_registration_unknown" {
                json!({"outcome":"unknown","error_code":code})
            } else {
                failure(code)
            }
        })
    }
    fn run(&self, root: &Path, raw: &Value) -> Checked<Value> {
        let input = Request::parse(raw)?;
        let mapping = load(root)?;
        let projects = mapping["projects"].as_array().ok_or(CORRUPT)?;
        let source = projects
            .iter()
            .find(|p| p["id"] == input.id)
            .ok_or("project_not_found")?;
        let conflict = |code: &str| json!({"outcome":"conflict","error_code":code});
        if source.get("merged_into").is_some() {
            return Ok(conflict("project_already_merged"));
        }
        let destination = Path::new(input.new).canonicalize().map_err(|_| BAD_PATH)?;
        if !destination.is_dir() {
            return Err(BAD_PATH);
        }
        let canonical = destination.to_str().ok_or(BAD_PATH)?;
        let original = source["canonical_path"].as_str().ok_or(CORRUPT)?;
        let target = projects.iter().find(|p| {
            p["id"] != input.id && p["merged_into"].is_null() && p["canonical_path"] == canonical
        });
        let proof_key = Key {
            project: input.id.to_owned(),
            expected: input.expected.to_owned(),
            destination: canonical.to_owned(),
            hint: input.selected.map(str::to_owned),
        };
        let saved = self
            .proofs
            .lock()
            .map_err(|_| UNAVAILABLE)?
            .iter()
            .find(|(k, _)| k == &proof_key)
            .map(|(_, p)| p.clone());
        let mut proof = saved.unwrap_or_else(|| {
            let verified_old = original == canonical
                && input.expected != canonical
                && read(&root.join(PREVIOUS))
                    .ok()
                    .flatten()
                    .is_some_and(|doc| {
                        doc["projects"].as_array().is_some_and(|entries| {
                            entries.iter().any(|p| {
                                p["id"] == input.id && p["canonical_path"] == input.expected
                            })
                        })
                    });
            Proof {
                source: if verified_old {
                    input.expected
                } else {
                    original
                }
                .to_owned(),
                selected: None,
            }
        });
        let mut members = group(projects, input.id);
        let mut receipt = json!({"projectId":input.id,"name":source["name"],"previousPath":proof.source,"project_path":canonical,"changed":false});
        if input.merge.is_some() {
            receipt["merged"] = json!(true)
        }
        let confirmed = original == canonical
            && input
                .merge
                .is_none_or(|(other, _)| members.iter().any(|p| p["id"] == other));
        if !confirmed {
            if original != input.expected {
                return Ok(conflict("project_path_changed"));
            }
            if let Some(target) = target {
                let other = target["id"].as_str().ok_or(CORRUPT)?;
                let revision = mapping["revision"].as_u64().ok_or(CORRUPT)?;
                if input.merge != Some((other, revision)) {
                    let mut result = conflict("project_path_in_use");
                    result["project_conflict"] = json!({"projectId":other,"name":target["name"],"project_path":canonical,"revision":revision});
                    return Ok(result);
                }
                let target_group = group(projects, other);
                members.extend(target_group);
                scan::validate_merge(root, &members)?;
            } else if input.merge.is_some() {
                return Ok(conflict("project_merge_choice_stale"));
            }
        }
        if proof.selected.is_none()
            && let Some(hint) = input.selected
        {
            let mut choices = vec![proof.source.as_str()];
            if let (Some((other, _)), Some(target)) = (input.merge, target)
                && target["id"] == other
            {
                choices.extend(
                    group(projects, other)
                        .iter()
                        .filter_map(|p| p["canonical_path"].as_str()),
                );
            }
            if matches_selection(hint, &choices) {
                proof.selected = Some(hint.to_owned())
            }
        }
        if let Some(hint) = &proof.selected {
            receipt["selectedPath"] = json!(hint)
        }
        let merged: Vec<_> = members
            .into_iter()
            .filter_map(|p| p["id"].as_str())
            .filter(|id| *id != input.id)
            .collect();
        if !merged.is_empty() {
            receipt["mergedProjectIds"] = json!(merged)
        }
        if confirmed {
            // Rechecking a commit of unknown durability must never bump the revision.
            if load(root)? != mapping {
                return Err("project_registry_changed");
            }
            return Ok(json!({"outcome":"success","data":receipt}));
        }
        let mut next = mapping.clone();
        next["revision"] = json!(mapping["revision"].as_u64().ok_or(CORRUPT)? + 1);
        if target.is_some() {
            next["schema_version"] = json!(2)
        }
        for member in next["projects"].as_array_mut().ok_or(CORRUPT)? {
            let id = member["id"].as_str().ok_or(CORRUPT)?;
            if id == input.id {
                member["canonical_path"] = json!(canonical)
            } else if target.is_some() && merged.contains(&id) {
                member["merged_into"] = json!(input.id)
            }
        }
        // Register the verified selection before a potentially uncertain rename.
        // Later independent registrations can rotate projects.previous.json.
        {
            let mut proofs = self.proofs.lock().map_err(|_| UNAVAILABLE)?;
            if let Some((_, old)) = proofs.iter_mut().find(|(k, _)| *k == proof_key) {
                *old = proof
            } else {
                proofs.push_back((proof_key, proof));
                if proofs.len() > MAX_PROOFS {
                    proofs.pop_front();
                }
            }
        }
        persist(root, &mapping, &next)?;
        receipt["changed"] = json!(true);
        Ok(json!({"outcome":"success","data":receipt}))
    }
}
