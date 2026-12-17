//! The preview and the owned launch consume the same prepared invocation.
mod fields;

use crate::{
    gguf::{self, Role},
    models::{self, LocalModel},
    options::{Capabilities, ParsedOption},
    profiles,
    runtime::{self, Runtime},
};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
};

fn invalid(message: impl ToString) -> Error {
    Error::new("launchInput", message)
}

fn string(value: &Value) -> Result<String> {
    if let Some(value) = value.as_str() {
        if !value.contains('\0') {
            return Ok(value.into());
        }
    } else if value.is_number() {
        return Ok(value.to_string());
    }
    Err(invalid("Invalid runtime argument value"))
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Notice {
    code: &'static str,
    severity: &'static str,
    message: &'static str,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Dependency {
    path: PathBuf,
    role: &'static str,
    #[serde(skip)]
    identity: Fingerprint,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Prepared {
    #[serde(skip)]
    pub runtime: Runtime,
    pub bin: PathBuf,
    pub cwd: PathBuf,
    pub args: Vec<String>,
    pub display: String,
    pub endpoint: String,
    #[serde(skip)]
    pub bind: SocketAddr,
    #[serde(skip)]
    pub peer: SocketAddr,
    pub model_key: String,
    pub environment_sources: BTreeMap<String, String>,
    dependencies: Vec<Dependency>,
    #[serde(skip)]
    pub key_file: Option<PathBuf>,
    pub issues: Vec<Notice>,
}

fn check_fingerprint(expected: &Value, size: u64, mtime: f64, hash: Option<&str>) -> Result<()> {
    if expected.is_null() {
        return Ok(());
    }
    if expected["size"].as_u64() != Some(size)
        || expected["mtimeMs"].as_f64().is_some_and(|old| old != mtime)
        || expected["sha256"]
            .as_str()
            .is_some_and(|old| Some(old) != hash)
    {
        return Err(invalid("File changed; select it again to confirm"));
    }
    Ok(())
}

impl Prepared {
    pub fn revalidate(&self, root: &Path) -> Result<()> {
        if runtime::verify(root, &self.bin)?.identity != self.runtime.identity {
            return Err(invalid("Selected runtime changed"));
        }
        for item in &self.dependencies {
            if item.path.canonicalize()? != item.path
                || Fingerprint::read(&item.path)? != item.identity
            {
                return Err(invalid(format!(
                    "{} changed; select it again to confirm",
                    item.role
                )));
            }
        }
        if let Some(path) = &self.key_file {
            profiles::read_key(path)?;
        }
        Ok(())
    }

    pub fn uses_model_file(&self, path: &Path) -> bool {
        self.dependencies.iter().any(|dep| dep.path == path)
    }

    fn dependency(
        &mut self,
        path: &Path,
        model: Option<&LocalModel>,
        expected: &Value,
        role: &'static str,
        unverified: bool,
    ) -> Result<Option<gguf::Description>> {
        let identity = Fingerprint::read(path)?;
        let result = inspect_path(path, model, expected, role, unverified)?;
        let desc = result.description;
        let hash = result.fingerprint.sha256;
        self.dependencies.push(Dependency {
            path: path.into(),
            role,
            identity,
        });
        if hash.is_none() {
            self.issues.push(Notice {
                code: "source-unverified",
                severity: "unverified",
                message: "A launch file has no recorded SHA-256; source identity is unverified",
            });
        }
        Ok(desc)
    }

    fn reference(
        &mut self,
        reference: &Value,
        role: &'static str,
        files: &[LocalModel],
    ) -> Result<(String, Option<gguf::Description>)> {
        let (path, file, unverified) = reference_path(reference, role, files)?;
        let description =
            self.dependency(path, file, &reference["fingerprint"], role, unverified)?;
        Ok((
            path.to_str()
                .ok_or_else(|| invalid("Invalid file path"))?
                .into(),
            description,
        ))
    }
}

#[derive(Serialize)]
pub(crate) struct Inspection {
    fingerprint: models::FileIdentity,
    description: Option<gguf::Description>,
}

pub(crate) fn inspect_reference(
    reference: &Value,
    role: &str,
    files: &[LocalModel],
) -> Result<Inspection> {
    if !matches!(role, "projector" | "draft" | "template") {
        return Err(invalid("Invalid auxiliary file role"));
    }
    let (path, model, unverified) = reference_path(reference, role, files)?;
    inspect_path(path, model, &reference["fingerprint"], role, unverified)
}

fn reference_path<'a>(
    reference: &'a Value,
    role: &str,
    files: &'a [LocalModel],
) -> Result<(&'a Path, Option<&'a LocalModel>, bool)> {
    Ok(match reference["kind"].as_str() {
        Some("managed") => {
            let key = reference["fileKey"]
                .as_str()
                .ok_or_else(|| invalid("Missing file identity"))?;
            let file = files
                .iter()
                .find(|file| file.key() == key)
                .ok_or_else(|| invalid(format!("The selected {role} file is missing")))?;
            (file.local_path.as_path(), Some(file), false)
        }
        Some("external") => (
            Path::new(
                reference["path"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing file path"))?,
            ),
            None,
            reference["allowUnverified"] == true,
        ),
        _ => return Err(invalid(format!("Select a {role} file"))),
    })
}

fn inspect_path(
    path: &Path,
    model: Option<&LocalModel>,
    expected: &Value,
    role: &str,
    unverified: bool,
) -> Result<Inspection> {
    if !path.is_absolute() || path.canonicalize()? != path {
        return Err(invalid("Select a real absolute model or template file"));
    }
    let file = models::open_absolute_file(path)?;
    let info = file.metadata()?;
    if !info.is_file() || info.len() == 0 {
        return Err(invalid("Select an existing regular file"));
    }
    let hash = if let Some(model) = model {
        models::inspect_managed(model)?.sha256
    } else {
        if !unverified && expected.is_null() {
            return Err(invalid("Confirm the external file before using it"));
        }
        None
    };
    check_fingerprint(
        expected,
        info.len(),
        models::milliseconds(&info),
        hash.as_deref(),
    )?;
    let desc = if role == "template" {
        None
    } else {
        let desc = gguf::inspect_file(file)?;
        let compatible = match role {
            "main" => !matches!(desc.role, Role::Projector | Role::Shard | Role::Support),
            "projector" => matches!(desc.role, Role::Projector | Role::Unknown),
            "draft" => !matches!(desc.role, Role::Projector | Role::Shard | Role::Support),
            _ => false,
        };
        if !desc.valid || !compatible {
            return Err(invalid(format!("Invalid or incompatible {role} GGUF file")));
        }
        Some(desc)
    };
    Ok(Inspection {
        fingerprint: models::FileIdentity {
            path: path.into(),
            size: info.len(),
            mtime_ms: models::milliseconds(&info),
            sha256: hash,
        },
        description: desc,
    })
}

fn render(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| invalid("Invalid file path"))
}

fn loopback_address(host: &str) -> String {
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) if ip.is_unspecified() => "127.0.0.1".into(),
        Ok(IpAddr::V6(ip)) if ip.is_unspecified() => "[::1]".into(),
        Ok(IpAddr::V6(ip)) => format!("[{ip}]"),
        _ => host.into(),
    }
}

pub(crate) fn prepare(
    runtime: Runtime,
    settings: &Value,
    profile: &Value,
    model: &LocalModel,
    files: &[LocalModel],
    caps: &Capabilities,
) -> Result<Prepared> {
    let key = model.key();
    if profile["modelKey"].as_str() != Some(key.as_str()) || !model.standalone {
        return Err(invalid(
            "Select a standalone model matching its saved profile",
        ));
    }
    if !caps.known() {
        return Err(invalid("Runtime options could not be verified"));
    }
    profiles::validate_endpoint(settings)?;
    let host = string(&settings["host"])?;
    let port = string(&settings["port"])?;
    let bind_ip: IpAddr = if host == "localhost" {
        IpAddr::from([127, 0, 0, 1])
    } else {
        host.parse().map_err(|_| invalid("Invalid bind address"))?
    };
    let bind_port = port.parse().map_err(|_| invalid("Invalid bind port"))?;
    let peer_ip: IpAddr = loopback_address(&host)
        .trim_matches(['[', ']'])
        .parse()
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));
    let mut plan = Prepared {
        bin: runtime.bin.clone(),
        cwd: runtime.path.clone(),
        runtime,
        model_key: key,
        endpoint: if host.contains(':') {
            format!("http://[{host}]:{port}")
        } else {
            format!("http://{host}:{port}")
        },
        bind: SocketAddr::new(bind_ip, bind_port),
        peer: SocketAddr::new(peer_ip, bind_port),
        key_file: settings["apiKeyFile"]
            .as_str()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
        issues: Vec::new(),
        environment_sources: BTreeMap::new(),
        dependencies: Vec::new(),
        args: Vec::new(),
        display: String::new(),
    };
    let main = plan.dependency(
        &model.local_path,
        Some(model),
        &profile["fingerprint"],
        "main",
        false,
    )?;
    let mut form = Vec::new();
    for (flag, value) in [
        ("--model", render(&model.local_path)?),
        ("--host", host),
        ("--port", port),
    ] {
        add(&mut form, caps, flag, Some(value))?;
    }
    if let Some(key_file) = &plan.key_file {
        add(&mut form, caps, "--api-key-file", Some(render(key_file)?))?;
    }
    let mut extra = caps
        .parse_extra(profile["extraArgsText"].as_str().unwrap_or_default())
        .map_err(invalid)?;
    let mode = profile["multimodal"]["mode"].as_str().unwrap_or("unset");
    let extra_projector = extra
        .iter()
        .any(|opt| opt.canonical_name == "mmproj" && !opt.negative);
    if mode == "text" && extra_projector {
        return Err(invalid("Text-only mode conflicts with extra mmproj"));
    }
    let projector = mode == "projector" || extra_projector;
    if projector
        && extra
            .iter()
            .any(|opt| matches!(opt.flag.as_str(), "--no-mmproj" | "--no-mmproj-auto"))
    {
        return Err(invalid(
            "Projector configuration conflicts with disabling extra arguments",
        ));
    }
    inherited(&mut plan, profile, &extra, projector)?;
    fields::apply(&mut plan, profile, caps, projector, &mut form)?;
    if mode == "projector" {
        let (path, _) = plan.reference(&profile["multimodal"]["projector"], "projector", files)?;
        add(&mut form, caps, "--mmproj", Some(path))?;
    }
    let chat = &profile["chat"];
    let template = &chat["template"];
    match template["kind"].as_str() {
        Some("builtin") => {
            let name = string(&template["name"])?;
            if name.trim().is_empty() {
                return Err(invalid("Enter a template name"));
            }
            add(&mut form, caps, "--chat-template", Some(name))?;
        }
        Some("file") => {
            let (path, _) = plan.reference(&template["file"], "template", files)?;
            add(&mut form, caps, "--chat-template-file", Some(path))?;
        }
        _ => (),
    }
    if let Some(kwargs) = chat.get("templateKwargs") {
        add(
            &mut form,
            caps,
            "--chat-template-kwargs",
            Some(kwargs.to_string()),
        )?;
    }
    advanced(&mut plan, &mut form, caps, profile, main.as_ref(), files)?;
    merge(&mut plan, form, &mut extra, files)?;
    plan.display = display(&plan)?;
    Ok(plan)
}

fn add(
    form: &mut Vec<ParsedOption>,
    caps: &Capabilities,
    flag: &str,
    value: Option<String>,
) -> Result<()> {
    form.push(caps.form_argument(flag, value).map_err(invalid)?);
    Ok(())
}

fn advanced(
    plan: &mut Prepared,
    form: &mut Vec<ParsedOption>,
    caps: &Capabilities,
    profile: &Value,
    main: Option<&gguf::Description>,
    files: &[LocalModel],
) -> Result<()> {
    let spec = &profile["speculation"];
    let mode = spec["mode"].as_str().unwrap_or("default");
    let name = match mode {
        "default" => return Ok(()),
        "none" => "none",
        "draft" => "draft-simple",
        "mtp" => "draft-mtp",
        "ngram" => "ngram-simple",
        _ => return Err(invalid("Invalid speculation mode")),
    };
    add(form, caps, "--spec-type", Some(name.into()))?;
    if mode == "draft" {
        let (path, draft) = plan.reference(&spec["file"], "draft", files)?;
        let tokenizer =
            |desc: &gguf::Description| desc.metadata.get("tokenizer.ggml.model").cloned();
        if let Some((main, draft)) = main
            .and_then(tokenizer)
            .zip(draft.as_ref().and_then(tokenizer))
            && main != draft
        {
            return Err(invalid("Draft tokenizer type differs from the main model"));
        }
        add(form, caps, "--spec-draft-model", Some(path))?;
        optional(form, caps, "--spec-draft-threads", &spec["threads"])?;
        let backend = &profile["backendOverrides"][plan.runtime.backend.as_str()];
        optional(form, caps, "--spec-draft-ngl", &backend["draftGpuLayers"])?;
        if let Some(device) = backend["draftDevice"].as_str().filter(|s| !s.is_empty()) {
            add(
                form,
                caps,
                "--spec-draft-device",
                Some(fields::device_list(device)?),
            )?;
        }
        plan.issues.push(Notice {
            code: "draft-compatibility",
            severity: "unverified",
            message: "Draft tokenizer/model compatibility must be verified by the runtime",
        });
    }
    if mode == "draft" || mode == "mtp" {
        optional(form, caps, "--spec-draft-n-max", &spec["maxTokens"])?;
        optional(form, caps, "--spec-draft-n-min", &spec["minTokens"])?;
    }
    if mode == "mtp" {
        plan.issues.push(Notice {
            code: "mtp-compatibility",
            severity: "unverified",
            message: "MTP heads must be present in the main model",
        });
    }
    if mode == "ngram" {
        optional(form, caps, "--spec-ngram-simple-size-n", &spec["size"])?;
    }
    Ok(())
}

fn optional(
    form: &mut Vec<ParsedOption>,
    caps: &Capabilities,
    flag: &str,
    value: &Value,
) -> Result<()> {
    if !value.is_null() {
        add(form, caps, flag, Some(string(value)?))?;
    }
    Ok(())
}

mod extra;
use extra::{inherited, merge};

fn display(plan: &Prepared) -> Result<String> {
    fn quote(s: &str) -> String {
        format!("'{}'", s.replace('\'', "'\"'\"'"))
    }
    let mut hide = false;
    let values = plan
        .args
        .iter()
        .map(|value| {
            let text = quote(if hide { "<private key file>" } else { value });
            hide = value == "--api-key-file";
            text
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(format!(
        "cd {} && {} {values}",
        quote(&render(&plan.cwd)?),
        quote(&render(&plan.bin)?)
    ))
}
