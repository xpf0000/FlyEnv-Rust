use super::{Prepared, invalid, render};
use crate::{models::LocalModel, options::ParsedOption};
use flyenv_shared::Result;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

const CONTROLLED: &[&str] = &[
    "model",
    "model-url",
    "mmproj-url",
    "hf-repo",
    "hf-file",
    "hf-token",
    "docker-repo",
    "host",
    "port",
    "api-key",
    "api-key-file",
    "log-file",
    "log-disable",
    "log-prompts-dir",
    "models-dir",
    "models-preset",
    "models-max",
    "models-autoload",
    "help",
    "usage",
    "version",
    "list-devices",
    "cache-list",
    "completion-bash",
    "api-prefix",
    "ssl-key-file",
    "ssl-cert-file",
];

const REPEATABLE: &[&str] = &[
    "lora",
    "lora-scaled",
    "control-vector",
    "control-vector-scaled",
    "override-kv",
    "override-tensor",
    "dry-sequence-breaker",
];

fn file_role(name: &str) -> Option<&'static str> {
    match name {
        "mmproj" => Some("projector"),
        "spec-draft-model" => Some("draft"),
        "chat-template-file" => Some("template"),
        _ => None,
    }
}

pub(super) fn inherited(
    plan: &mut Prepared,
    profile: &Value,
    extra: &[ParsedOption],
    projector: bool,
) -> Result<()> {
    let file_options = [
        (
            "mmproj",
            "projector",
            profile["multimodal"]["mode"] == "projector",
        ),
        (
            "spec-draft-model",
            "draft",
            profile["speculation"]["mode"] == "draft",
        ),
        (
            "chat-template-file",
            "template",
            profile["chat"]["template"]["kind"] == "file",
        ),
    ];
    for (name, value) in std::env::vars() {
        if !(name.starts_with("LLAMA_ARG_") || name.starts_with("MTMD_"))
            || value.is_empty()
            || ["KEY", "TOKEN", "SECRET", "PASSWORD"]
                .iter()
                .any(|part| name.contains(part))
        {
            continue;
        }
        if [
            "HF_REPO",
            "HF_FILE",
            "MODEL_URL",
            "MODEL_REPO",
            "MODELS_DIR",
            "MODELS_PRESET",
            "ROUTER",
        ]
        .iter()
        .any(|part| name.contains(part))
        {
            return Err(invalid(format!(
                "Conflicting inherited environment source: {name}"
            )));
        }
        if projector
            && (matches!(
                name.as_str(),
                "LLAMA_ARG_NO_MMPROJ" | "LLAMA_ARG_NO_MMPROJ_AUTO"
            ) || name == "LLAMA_ARG_MMPROJ_AUTO"
                && matches!(
                    value.to_ascii_lowercase().as_str(),
                    "0" | "false" | "off" | "no"
                ))
        {
            return Err(invalid(format!(
                "Projector conflicts with inherited environment source: {name}"
            )));
        }
        let role = if name.contains("MMPROJ") {
            Some("projector")
        } else if name.contains("MODEL_DRAFT") || name.contains("SPEC_DRAFT_MODEL") {
            Some("draft")
        } else if name.contains("CHAT_TEMPLATE_FILE") {
            Some("template")
        } else {
            None
        };
        if let Some(role) = role
            && !file_options.iter().any(|(flag, candidate, from_form)| {
                *candidate == role
                    && (*from_form
                        || extra
                            .iter()
                            .any(|opt| opt.canonical_name == *flag && !opt.negative))
            })
        {
            return Err(invalid(format!(
                "Clear inherited file environment source before launching: {name}"
            )));
        }
        plan.environment_sources.insert(name, value);
    }
    if !plan.environment_sources.is_empty() {
        plan.issues.push(super::Notice {
            code: "environment-source",
            severity: "info",
            message: "Inherited runtime environment is shown separately from argv",
        });
    }
    Ok(())
}

pub(super) fn merge(
    plan: &mut Prepared,
    form: Vec<ParsedOption>,
    extra: &mut [ParsedOption],
    files: &[LocalModel],
) -> Result<()> {
    let mut seen: BTreeSet<String> = form
        .iter()
        .map(|option| option.canonical_name.clone())
        .collect();
    for option in &mut *extra {
        let name = option.canonical_name.as_str();
        if CONTROLLED.contains(&name) {
            return Err(invalid(format!(
                "This option is managed by FlyEnv: {}",
                option.flag
            )));
        }
        if seen.contains("load-mode") && matches!(name, "mmap" | "mlock" | "direct-io") {
            return Err(invalid("Duplicate model loading option source"));
        }
        if !seen.insert(name.into()) && !REPEATABLE.contains(&name) {
            return Err(invalid(format!("Duplicate option source: {}", option.flag)));
        }
        if let Some(role) = file_role(name).filter(|_| !option.negative) {
            let value = option
                .values
                .first()
                .ok_or_else(|| invalid("Missing file path"))?;
            let path = Path::new(value);
            let file = files.iter().find(|file| file.local_path == path);
            plan.dependency(path, file, &Value::Null, role, true)?;
            option.values[0] = render(path)?;
        }
    }
    plan.args = form
        .into_iter()
        .chain(extra.iter().cloned())
        .flat_map(|opt| std::iter::once(opt.flag).chain(opt.values))
        .collect();
    Ok(())
}
