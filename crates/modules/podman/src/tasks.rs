use super::*;
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Installer {
    terminal: Terminal,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Terminal {
    confirmed: bool,
    resume_only: bool,
    cols: u16,
    rows: u16,
}
impl Terminal {
    fn options(&self, key: String) -> SessionOptions {
        SessionOptions {
            namespace: Some("podman".into()),
            key,
            cols: self.cols,
            rows: self.rows,
            mode: if self.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        }
    }
}

impl Profile {
    fn spec(&self, file: PathBuf, args: Vec<String>) -> Result<CommandSpec> {
        let program = if self.fixture {
            if file.canonicalize()? != file
                || file.parent() != Some(self.home.join("bin").as_path())
            {
                return Err(invalid());
            }
            let mut isolated = vec!["-i".into(), "TERM=xterm-256color".into()];
            isolated.extend(self.env.iter().map(|(k, v)| format!("{k}={v}")));
            isolated.push(file.to_str().ok_or_else(invalid)?.to_owned());
            isolated.extend(args);
            Program::Executable {
                path: "/usr/bin/env".into(),
                args: isolated,
            }
        } else {
            Program::Executable { path: file, args }
        };
        Ok(CommandSpec {
            program,
            cwd: Some(self.home.clone()),
            env: self.env.clone(),
        })
    }
}

impl Podman {
    pub(super) fn install(&self, request: Installer) -> Result<Opened> {
        let options = request.terminal.options("podman-install".into());
        let owner = "brew-install-podman";
        let error = |e| Error::new("terminal", e);
        if let Some(open) = self.terminals.existing(&options, owner).map_err(error)? {
            return Ok(open);
        }
        if !request.terminal.confirmed || request.terminal.resume_only {
            return Err(invalid());
        }
        let p = self.profile(false)?;
        let brew = p.tool("brew")?;
        let mut args = vec!["install".into(), "--verbose".into(), "podman".into()];
        let exe = if p.fixture {
            brew
        } else {
            let arch = if cfg!(target_arch = "aarch64") {
                "-arm64"
            } else {
                "-x86_64"
            };
            args.splice(
                ..0,
                [arch.into(), brew.to_str().ok_or_else(invalid)?.into()],
            );
            "/usr/bin/arch".into()
        };
        self.terminals
            .open_managed(options, owner, p.spec(exe, args)?, || Ok(()))
            .map_err(error)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Task {
    key: String,
    action: String,
    selection: inventory::Selection,
    value: String,
    json: String,
    overwrite: String,
    terminal: Terminal,
}

// Commands are joined only after quoting every executable and argument.
// No command fragment is accepted from the renderer.
fn sequence(mut spec: CommandSpec, steps: Vec<Vec<String>>) -> Result<CommandSpec> {
    let Program::Executable { path, args } = spec.program else {
        return Err(invalid());
    };
    let mut base = vec![path.to_str().ok_or_else(invalid)?.to_owned()];
    base.extend(args);
    let commands = steps
        .iter()
        .map(|step| shell_words::join(base.iter().chain(step)))
        .collect::<Vec<_>>();
    spec.program = Program::Executable {
        path: "/bin/sh".into(),
        args: vec!["-c".into(), commands.join(" && ")],
    };
    Ok(spec)
}
fn reference(name: &str) -> Result<String> {
    if name.is_empty()
        || name.starts_with('-')
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._/:@-[]".contains(&c))
    {
        return Err(invalid());
    }
    Ok(name.into())
}
impl Profile {
    fn archive(&self, value: &str, output: bool) -> Result<String> {
        let path = Path::new(value);
        let dir = path.parent().ok_or_else(invalid)?;
        if !path.is_absolute()
            || (self.fixture && !path.starts_with(&self.home))
            || dir.canonicalize()?.as_os_str() != dir.as_os_str()
            || path.is_symlink()
            || (output && path.extension().is_none_or(|e| e != "tar"))
        {
            return Err(invalid());
        }
        if !output || path.try_exists()? {
            flyenv_core::files::checked_private_file(path, dir)?;
        }
        Ok(value.to_owned())
    }

    fn resource_spec(&self, r: &Task) -> Result<(CommandSpec, Option<String>)> {
        let s = &r.selection;
        let act = r.action.as_str();
        let names = if matches!(act, "load" | "import" | "pull") {
            if self.connection(&s.name)?.1 != s.connection || s.connection.uri.is_empty() {
                return Err(invalid());
            }
            vec![]
        } else {
            self.validate(s, matches!(act, "rename" | "exportImage"))?
        };
        let id = s.id.clone();
        let bin = self.tool("podman")?;
        let args = vec!["--connection".into(), s.connection.name.clone()];
        if act == "exec" {
            if self.fixture {
                return Ok((self.spec(bin, vec!["--version".into()])?, None));
            }
            let mut command = vec![bin.to_str().ok_or_else(invalid)?.to_owned()];
            command.extend(args);
            command.extend(["exec".into(), "-it".into(), id]);
            let prefill = shell_words::join(command) + " ";
            if prefill.chars().any(char::is_control) {
                return Err(invalid());
            }
            return Ok((
                CommandSpec {
                    program: Program::Shell,
                    cwd: Some(self.home.clone()),
                    env: self.env.clone(),
                },
                Some(prefill),
            ));
        }
        let value = &r.value;
        let mut steps = vec![];
        match act {
            "pull" => steps.push(vec!["pull".into(), reference(value)?]),
            "load" => steps.push(vec![
                "load".into(),
                "-i".into(),
                self.archive(value, false)?,
            ]),
            "import" => steps.push(vec!["import".into(), self.archive(value, false)?]),
            "exportImage" | "exportContainer" => steps.push(vec![
                if act == "exportImage" {
                    "save"
                } else {
                    "export"
                }
                .into(),
                "-o".into(),
                self.archive(value, true)?,
                id,
            ]),
            "rename" => {
                let new = reference(value)?;
                let target = canonical_tag(&new);
                let images = self.json(&[
                    "--connection",
                    &s.connection.name,
                    "images",
                    "--format",
                    "json",
                ])?;
                if images
                    .iter()
                    .flat_map(|row| inventory::strings(&row["Names"]))
                    .any(|name| canonical_tag(&name) == target)
                {
                    return Err(invalid());
                }
                steps.push(vec!["tag".into(), id.clone(), new]);
                for name in names {
                    steps.push(vec!["untag".into(), id.clone(), reference(&name)?]);
                }
            }
            "commit" => steps.push(vec!["commit".into(), id, reference(value)?]),
            "start" | "stop" => {
                steps.push(vec![act.into(), id.clone()]);
                steps.push(vec!["logs".into(), id]);
            }
            "logs" => steps.push(vec!["logs".into(), "-f".into(), id]),
            _ => return Err(invalid()),
        }
        Ok((sequence(self.spec(bin, args)?, steps)?, None))
    }
}
// Project IDs survive edits. Resolve the effective target once and use the
// same snapshot for the terminal identity and the command, including on resume.
struct ComposeTarget {
    project: projects::Project,
    socket: String,
}

impl Task {
    fn owner(&self, target: Option<&ComposeTarget>) -> String {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        let mut add = |field: &str| {
            hash.update((field.len() as u64).to_be_bytes());
            hash.update(field.as_bytes());
        };
        let s = &self.selection;
        for field in [
            &self.action,
            &s.name,
            &s.id,
            &s.connection.name,
            &s.connection.uri,
            &self.value,
            &self.json,
        ] {
            add(field);
        }
        if let Some(target) = target {
            add(&target.socket);
            add(&target.project.flag);
            for path in &target.project.paths {
                add(path);
            }
        }
        format!("podman-{:x}", hash.finalize())
    }

    fn spec(
        &self,
        p: &mut Profile,
        target: Option<ComposeTarget>,
    ) -> Result<(CommandSpec, Option<String>)> {
        let act = self.action.as_str();
        if act == "installCompose" {
            return Ok((
                p.spec(
                    p.tool("brew")?,
                    vec!["install".into(), "docker-compose".into()],
                )?,
                None,
            ));
        }
        let Some(target) = target else {
            return p.resource_spec(self);
        };
        if act != "create" {
            target.project.check(p)?;
        }
        p.env.insert("DOCKER_CONTEXT".into(), String::new());
        let (bin, mut args) = p.compose_bin()?;
        p.env
            .insert("DOCKER_HOST".into(), format!("unix://{}", target.socket));
        for file in target.project.paths {
            args.extend(["-f".into(), file]);
        }
        if !target.project.flag.is_empty() {
            args.extend(["-p".into(), target.project.flag]);
        }
        let steps = match act {
            "composeLogs" => vec![vec!["logs".into(), "-f".into()]],
            "downTerminal" => vec![vec!["down".into()], vec!["logs".into()]],
            _ => vec![vec!["up".into(), "-d".into()], vec!["logs".into()]],
        };
        Ok((sequence(p.spec(bin, args)?, steps)?, None))
    }

    fn on_export(&self, p: &Profile) -> Option<flyenv_terminal::AfterSuccess> {
        if p.fixture || !matches!(self.action.as_str(), "exportImage" | "exportContainer") {
            return None;
        }
        let path = PathBuf::from(&self.value);
        Some(Box::new(move || {
            reveal_export(&path).map_err(|e| e.to_string())
        }))
    }
}

pub(super) fn reveal_export(path: &Path) -> Result<()> {
    let file = flyenv_core::files::checked_private_file(path, path.parent().ok_or_else(invalid)?)?;
    if file.metadata()?.len() == 0 {
        return Err(Error::new("archive", "Empty Podman export"));
    }
    let result = flyenv_platform::command::command_output(
        std::process::Command::new("/usr/bin/open")
            .arg("-R")
            .arg(file),
        std::time::Duration::from_secs(10),
    )?;
    if !result.status.success() {
        return Err(Error::new(
            "open",
            "Finder could not reveal the Podman export",
        ));
    }
    Ok(())
}

impl Podman {
    fn compose_target(&self, p: &Profile, r: &Task) -> Result<Option<ComposeTarget>> {
        let s = &r.selection;
        let project = match r.action.as_str() {
            "create" => projects::Project::single(&r.value),
            "upTerminal" | "downTerminal" | "composeLogs" => self.project(&s.id)?,
            _ => return Ok(None),
        };
        let (machine, connection) = p.connection(&s.name)?;
        let socket = Path::new(&machine.socket);
        if connection != s.connection
            || !socket.is_absolute()
            || (p.fixture && !socket.starts_with(&p.home))
        {
            return Err(invalid());
        }
        Ok(Some(ComposeTarget {
            project,
            socket: machine.socket,
        }))
    }

    pub(super) fn open_task(&self, r: Task) -> Result<Opened> {
        if !valid_name(&r.key) || !r.key.starts_with("podman-") || r.key == "podman-install" {
            return Err(invalid());
        }
        let mut p = self.profile(false)?;
        let target = self.compose_target(&p, &r)?;
        let owner = r.owner(target.as_ref());
        let options = r.terminal.options(r.key.clone());
        let error = |e| Error::new("terminal", e);
        if let Some(open) = self.terminals.existing(&options, &owner).map_err(error)? {
            return Ok(open);
        }
        if r.terminal.resume_only || !r.terminal.confirmed {
            return Err(invalid());
        }
        let (spec, prefill) = r.spec(&mut p, target)?;
        // Reserving the PTY also claims the key. A competing request or a
        // failed PTY setup must not touch the destination or its overwrite token.
        let mut reservation = self
            .terminals
            .reserve_managed(options, &owner, spec)
            .map_err(error)?;
        if r.action == "create" {
            p.write_compose(&r.value, &r.json, &r.overwrite)?;
        }
        if let Some(work) = r.on_export(&p) {
            reservation = reservation.after_success(work);
        }
        let open = reservation.launch(|| Ok(())).map_err(error)?;
        if let Some(data) = prefill
            && let Err(e) = self.terminals.write(open.id, &data)
        {
            let _ = self.terminals.close(open.id);
            return Err(error(e));
        }
        Ok(open)
    }
}

fn canonical_tag(name: &str) -> String {
    let mut value = match name.split_once('/') {
        Some((host, _)) if host == "localhost" || host.contains(['.', ':']) => name.to_owned(),
        _ => format!("localhost/{name}"),
    };
    if !value.rsplit('/').next().unwrap_or_default().contains(':') {
        value.push_str(":latest")
    }
    value
}
#[test]
fn same_tag_alias() {
    assert_eq!(
        canonical_tag("demo"),
        canonical_tag("localhost/demo:latest")
    );
    assert_eq!(
        canonical_tag("repo/demo"),
        canonical_tag("localhost/repo/demo")
    );
    assert_eq!(canonical_tag("host:123/app"), "host:123/app:latest");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    fn request(action: &str) -> Task {
        Task {
            key: "podman-test".into(),
            action: action.into(),
            value: String::new(),
            selection: inventory::Selection {
                name: "vm".into(),
                id: "project-id".into(),
                connection: inventory::Connection {
                    name: "vm".into(),
                    uri: "ssh://vm".into(),
                },
            },
            json: r#"{"services":{"sample":{"image":"alpine"}}}"#.into(),
            overwrite: String::new(),
            terminal: Terminal {
                confirmed: true,
                resume_only: false,
                cols: 80,
                rows: 24,
            },
        }
    }

    #[test]
    fn compose_resume_requires_same_order_flag_and_socket() {
        let mut r = request("composeLogs");
        let mut target = ComposeTarget {
            project: projects::Project::single("/a.yml"),
            socket: "/vm.sock".into(),
        };
        target.project.paths.push("/override.yml".into());
        target.project.flag = "demo".into();
        let owner = r.owner(Some(&target));
        r.terminal.resume_only = true;
        r.terminal.cols = 90;
        assert_eq!(owner, r.owner(Some(&target)));
        target.project.paths.reverse();
        assert_ne!(owner, r.owner(Some(&target)));
        target.project.paths.reverse();
        target.project.paths[0] = "/b.yml".into();
        assert_ne!(owner, r.owner(Some(&target)));
        target.project.paths[0] = "/a.yml".into();
        target.project.flag = "other".into();
        assert_ne!(owner, r.owner(Some(&target)));
        target.project.flag = "demo".into();
        target.socket = "/other.sock".into();
        assert_ne!(owner, r.owner(Some(&target)));
    }

    #[test]
    fn export_hook_excludes_fixtures_and_checks_completed_file() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let home = temp.path().canonicalize()?;
        let mut p = Profile::fixture(home.clone())?;
        let file = home.join("result.tar");
        for action in ["exportContainer", "exportImage"] {
            let mut r = request(action);
            r.value = file.to_string_lossy().into_owned();
            p.fixture = true;
            assert!(r.on_export(&p).is_none());
            p.fixture = false;
            assert!(r.on_export(&p).is_some());
        }
        assert!(request("load").on_export(&p).is_none());
        assert!(reveal_export(&file).is_err());
        fs::write(&file, [])?;
        assert_eq!(reveal_export(&file).unwrap_err().code, "archive");
        let other = home.join("other.tar");
        fs::write(&other, b"data")?;
        fs::remove_file(&file)?;
        symlink(&other, &file)?;
        assert!(reveal_export(&file).is_err());
        Ok(())
    }

    #[test]
    fn failed_pty_claim_does_not_write_compose() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let home = temp.path().canonicalize()?;
        let bin = home.join("bin");
        fs::create_dir(&bin)?;
        for (tool, script) in [
            (
                "podman",
                r#"#!/bin/sh
case "$1" in
machine) printf '[{"Name":"vm","State":"running","ConnectionInfo":{"PodmanSocket":{"Path":"%s/vm.sock"}}}]' "$HOME";;
system) echo '[{"Name":"vm","URI":"ssh://vm"}]';;
*) exit 1;;
esac
"#,
            ),
            ("docker-compose", "#!/bin/sh\ntest \"$1\" = --version\n"),
        ] {
            let file = bin.join(tool);
            fs::write(&file, script)?;
            fs::set_permissions(file, fs::Permissions::from_mode(0o700))?;
        }
        let p = Podman::new(
            &home,
            Arc::new(VersionCache::new(home.clone())),
            Arc::default(),
        );
        *lock(&p.profile)? = Some(Profile::fixture(home.clone())?);
        let file = home.join("compose.yaml");
        let mut r = request("create");
        r.value = file.to_string_lossy().into_owned();
        r.terminal.cols = 0;
        let error = p.open_task(r).unwrap_err();
        assert_eq!(error.message, "terminal.invalid_size");
        assert!(!file.exists());
        Ok(())
    }
}
