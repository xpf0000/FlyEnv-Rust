use super::OllamaModule;
use flyenv_core::{
    download::{client, network, read_bounded, request_io},
    files::{checked_private_file, import_config},
};
use flyenv_module_api::module::{ModuleOperation, ServiceProvider};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};
use serde::{
    Deserialize, Serialize,
    de::{MapAccess, Visitor},
};
use sha2::{Digest, Sha256};
use std::{fmt, path::Path, process::Command, time::Duration};

const OWNER: &str = "ollama-model";
const CACHE: &str = "models-mac.json";
const URL: &str = "https://api.one-env.com/api/version/fetch";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize, Serialize)]
struct Model {
    name: String,
    size: String,
}
#[derive(Deserialize, Serialize)]
struct Group {
    name: String,
    children: Vec<Model>,
}
#[derive(Deserialize)]
struct Catalog {
    code: u32,
    #[serde(deserialize_with = "ordered_groups")]
    data: Vec<Group>,
}
// The Vue table iterates feed keys in insertion order.
fn ordered_groups<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> std::result::Result<Vec<Group>, D::Error> {
    struct Groups;
    impl<'de> Visitor<'de> for Groups {
        type Value = Vec<Group>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("Ollama model families")
        }
        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Vec<Group>, A::Error> {
            let mut result = Vec::new();
            while let Some((name, children)) = map.next_entry()? {
                result.push(Group { name, children })
            }
            Ok(result)
        }
    }
    input.deserialize_map(Groups)
}
fn model_name(s: &str) -> bool {
    s.len() <= 192
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
        && s.split(':').count() <= 2
        && !s.ends_with(':')
}
fn valid(groups: &[Group]) -> bool {
    !groups.is_empty()
        && groups.iter().all(|g| {
            model_name(&g.name)
                && g.children
                    .iter()
                    .all(|m| model_name(&m.name) && m.size.len() <= 64)
        })
}
fn cached(root: &Path) -> Option<Vec<Group>> {
    let file = checked_private_file(&root.join(CACHE), root).ok()?;
    if file.metadata().ok()?.modified().ok()?.elapsed().ok()? >= Duration::from_secs(3600) {
        return None;
    }
    let groups: Vec<Group> = serde_json::from_str(&import_config(&file).ok()?).ok()?;
    valid(&groups).then_some(groups)
}
fn library(root: &Path) -> Result<Vec<Group>> {
    if let Some(found) = cached(root) {
        return Ok(found);
    }
    let arch = if cfg!(target_arch = "aarch64") {
        "arm"
    } else {
        "x86"
    };
    let request = client()?
        .post(URL)
        .timeout(Duration::from_secs(30))
        .header("Content-Type", "application/json")
        .body(serde_json::json!({"app":"ollama_models","os":"mac","arch":arch}).to_string());
    let body = request_io(async {
        let response = request
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(network)?;
        read_bounded(
            response,
            4 * 1024 * 1024,
            Error::new("catalog", "Ollama model catalog too large"),
        )
        .await
    })?;
    let catalog: Catalog = serde_json::from_slice(&body).map_err(|e| Error::new("catalog", e))?;
    if catalog.code != 200 || !valid(&catalog.data) {
        return Err(Error::new("catalog", "Invalid Ollama model catalog"));
    }
    if !root.join(CACHE).is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &catalog.data)
    {
        eprintln!("Could not cache Ollama models: {e}");
    }
    Ok(catalog.data)
}

fn local(output: &str) -> Vec<Model> {
    output
        .lines()
        .filter(|s| !s.trim().is_empty())
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            Some(Model {
                name: fields.next()?.into(),
                size: fields.nth(1)?.into(),
            })
        })
        .collect()
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    Pull,
    Remove,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    bin: String,
    pid: u32,
    generation: u64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LocalRequest {
    target: Option<Target>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Change {
    action: Action,
    name: String,
    target: Target,
    rows: u16,
    cols: u16,
    resume_only: bool,
}
impl OllamaModule {
    pub(super) fn model_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("localModels", |r: LocalRequest| self.local_models(r.target)),
            ModuleOperation::new("modelLibrary", |_: Empty| library(&self.owner.path)),
            ModuleOperation::new("hardware", |_: Empty| flyenv_platform::hardware::read()),
            ModuleOperation::new("modelOpen", |request: Change| self.model_open(request)),
        ]
    }
    pub(super) fn require_models_idle(&self, directory: Option<&Path>) -> Result<()> {
        if let Some((id, bin)) = lock(&self.model_session)?.as_ref()
            && directory.is_none_or(|dir| bin.starts_with(dir))
            && self
                .terminals
                .running(*id)
                .map_err(|e| Error::new("terminal", e))?
                == Some(true)
        {
            return Err(Error::new(
                "busy",
                "Wait for the Ollama model operation to finish",
            ));
        }
        Ok(())
    }
    fn check_target(&self, target: &Target) -> Result<()> {
        let status = self.status()?;
        if status.generation != target.generation
            || status.pid != Some(target.pid)
            || status.bin.as_deref() != Some(Path::new(&target.bin))
            || status.error.is_some()
            || status.state != flyenv_module_api::service::Phase::Running
        {
            return Err(Error::new("superseded", "Ollama service changed"));
        }
        Ok(())
    }
    fn local_models(&self, target: Option<Target>) -> Result<Vec<Model>> {
        let _admission = lock(&self.operation)?;
        if let Some(target) = &target {
            self.check_target(target)?;
        }
        let (bin, vars) = self.model_target(target.is_some())?;
        self.check_bundle(&bin)?;
        let mut cmd = Command::new(&bin);
        cmd.arg("list").envs(vars).current_dir(
            bin.parent()
                .ok_or_else(|| Error::new("selection", "Invalid Ollama path"))?,
        );
        let result = isolated_output(&mut cmd, Duration::from_secs(15), || Ok(()))?;
        if let Some(target) = &target {
            self.check_target(target)?;
            if !result.status.success() {
                return Err(Error::new(
                    "models",
                    "Could not read the running Ollama model list",
                ));
            }
        }
        if !result.status.success() {
            return Ok(Vec::new());
        }
        Ok(local(&String::from_utf8_lossy(&result.stdout)))
    }
    fn model_open(&self, r: Change) -> Result<Opened> {
        if !model_name(&r.name) {
            return Err(Error::new("argument", "Invalid Ollama model name"));
        }
        let verb = match r.action {
            Action::Pull => "pull",
            Action::Remove => "rm",
        };
        let options = SessionOptions {
            namespace: Some("ollama".into()),
            key: format!(
                "{:x}",
                Sha256::digest(format!(
                    "{}:{}:{verb}:{}:{}",
                    r.target.generation, r.target.pid, r.name, r.target.bin
                ))
            ),
            cols: r.cols,
            rows: r.rows,
            mode: if r.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let tty = |e: String| Error::new("terminal", e);
        let _admission = lock(&self.operation)?;
        if let Some(session) = self.terminals.existing(&options, OWNER).map_err(tty)? {
            return Ok(session);
        }
        if r.resume_only {
            return Err(tty("terminal.session_missing".into()));
        }
        let mut slot = lock(&self.model_session)?;
        if let Some((id, _)) = *slot
            && self.terminals.running(id).map_err(tty)? == Some(true)
        {
            return Err(Error::new("busy", "An Ollama task is running"));
        }
        self.check_target(&r.target)?;
        let (bin, env) = self.model_target(true)?;
        self.check_bundle(&bin)?;
        if bin != Path::new(&r.target.bin) {
            return Err(Error::new("selection", "Ollama service changed"));
        }
        let spec = CommandSpec {
            cwd: bin.parent().map(Path::to_owned),
            program: Program::Executable {
                path: bin,
                args: vec![verb.into(), r.name],
            },
            env,
        };
        let opened = self
            .terminals
            .open_managed(options, OWNER, spec, || {
                check_active().map_err(|e| e.to_string())
            })
            .map_err(tty)?;
        *slot = Some((opened.id, Path::new(&r.target.bin).to_owned()));
        Ok(opened)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_names_and_local_size() {
        let feed: Catalog = serde_json::from_str(
            r#"{"code":200,"data":{"zz":[{"name":"zz:1b","size":"1GB"}],"aa":[]}}"#,
        )
        .unwrap();
        assert!(valid(&feed.data));
        assert_eq!(feed.data[0].name, "zz");
        for name in ["-f", "a:", "../a", "a b", "a;b", "a\n", "a:b:c"] {
            assert!(!model_name(name))
        }
        let list = local("NAME ID SIZE MODIFIED\n zz:1b    hex   1.2 GB   yesterday\n");
        assert_eq!(list[0].size, "1.2");
    }
    #[test]
    #[ignore = "reads the live one-env catalog"]
    fn online_library() {
        let dir = tempfile::tempdir().unwrap();
        let groups = library(dir.path()).unwrap();
        assert_eq!(cached(dir.path()).unwrap().len(), groups.len());
    }
}
