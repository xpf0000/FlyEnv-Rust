use super::*;
use inventory::Selection;
use projects::Project;
use serde_json::Value;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Command {
    selection: Selection,
    action: String,
}

fn nonempty(output: &str) -> Result<bool> {
    let mut rows = false;
    for item in serde_json::Deserializer::from_str(output).into_iter::<Value>() {
        match item.map_err(|e| Error::new("cli", e))? {
            Value::Array(list) => rows |= list.iter().any(Value::is_object),
            Value::Object(_) => rows = true,
            _ => return Err(invalid()),
        }
    }
    Ok(rows)
}
impl Profile {
    pub(super) fn compose_bin(&self) -> Result<(PathBuf, Vec<String>)> {
        if let Some(bin) = self.find("docker-compose")?
            && self.run(&bin, &["--version"], 10).is_ok()
        {
            return Ok((bin, vec![]));
        }
        let bin = self.tool("docker")?;
        self.run(&bin, &["compose", "version"], 10)?;
        Ok((bin, vec!["compose".into()]))
    }
    pub fn has_compose(&self) -> bool {
        self.compose_bin().is_ok()
    }
    pub fn compose_args(
        &mut self,
        s: &Selection,
        project: &Project,
    ) -> Result<(PathBuf, Vec<String>)> {
        let (machine, connection) = self.connection(&s.name)?;
        let socket = Path::new(&machine.socket);
        if connection != s.connection
            || !socket.is_absolute()
            || (self.fixture && !socket.starts_with(&self.home))
        {
            return Err(invalid());
        }
        project.check(self)?;
        self.env.insert("DOCKER_CONTEXT".into(), String::new());
        let (bin, mut args) = self.compose_bin()?;
        self.env
            .insert("DOCKER_HOST".into(), format!("unix://{}", machine.socket));
        for file in &project.paths {
            args.extend(["-f".into(), file.clone()]);
        }
        if !project.flag.is_empty() {
            args.extend(["-p".into(), project.flag.clone()]);
        }
        Ok((bin, args))
    }
}
impl Profile {
    pub fn project_command(&self, s: &Selection, project: &Project, action: &str) -> Result<bool> {
        let mut p = self.clone();
        let (bin, mut args) = p.compose_args(s, project)?;
        let suffix: &[&str] = match action {
            "ps" => &["ps", "--format", "json"],
            "up" => &["up", "-d"],
            "down" => &["down"],
            _ => return Err(invalid()),
        };
        args.extend(suffix.iter().map(|s| s.to_string()));
        let out = p.run(
            &bin,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
            if action == "ps" { 30 } else { 300 },
        )?;
        if action == "ps" {
            nonempty(&out)
        } else {
            Ok(true)
        }
    }
}
impl Podman {
    pub(super) fn compose(&self, r: Command) -> Result<bool> {
        let s = r.selection;
        let run = |p: &Profile| p.project_command(&s, &self.project(&s.id)?, &r.action);
        if r.action == "ps" {
            run(&self.profile(false)?)
        } else {
            self.exclusive(&s.name, run)
        }
    }
}
#[test]
fn compose_status_formats() {
    assert!(matches!(nonempty("[]\n"), Ok(false)));
    assert!(matches!(nonempty("[{}]"), Ok(true)));
    assert!(matches!(nonempty("{}\n{}\n"), Ok(true)));
    assert!(nonempty("invalid").is_err());
}
