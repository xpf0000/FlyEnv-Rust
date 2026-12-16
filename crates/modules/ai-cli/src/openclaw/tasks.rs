use super::*;
use crate::gateway_task::Catalog;
pub(super) use crate::gateway_task::Request;
use flyenv_terminal::{Opened, Program};

pub(super) const TASKS: Catalog = Catalog {
    name: "openclaw",
    data: include_str!("../../../../../contracts/openclaw-commands.json"),
    install: "curl -fsSL https://openclaw.ai/install.sh | bash && /bin/sleep 1",
};
const INSTALL_GATEWAY: &str = r#"/usr/bin/sudo "$1" gateway install --force && /bin/launchctl bootstrap gui/$UID "$HOME/Library/LaunchAgents/ai.openclaw.gateway.plist" && "$1" gateway status --deep"#;

pub(super) fn binary(paths: &Paths) -> Result<PathBuf> {
    discovery::gateway_binary(TASKS.name, paths)
}

impl OpenClaw {
    pub(super) fn open(&self, req: Request) -> Result<Opened> {
        TASKS.open(
            &self.terminals,
            req,
            || self.profile(false),
            |paths, action, item| {
                if action != "installGateway" || !item.is_empty() {
                    return Err(invalid());
                }
                let file = binary(paths)?;
                if !file.is_absolute() || !discovery::executable(&file) {
                    return Err(invalid());
                }
                let file = file.to_str().ok_or_else(invalid)?.to_owned();
                if paths.fixture {
                    terminal::isolated_program(
                        paths,
                        paths.home.join("install-gateway"),
                        vec![INSTALL_GATEWAY.into(), file],
                    )
                } else {
                    Ok(Program::Executable {
                        path: "/bin/bash".into(),
                        args: vec!["-c".into(), INSTALL_GATEWAY.into(), "openclaw".into(), file],
                    })
                }
            },
        )
    }
}
