use super::*;
pub(super) use crate::gateway_task::Request;
use crate::gateway_task::{Catalog, executable};
use flyenv_terminal::Opened;

const TASKS: Catalog = Catalog {
    name: "hermes",
    data: include_str!("../../../../../contracts/hermes-commands.json"),
    install: "curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash",
};

#[cfg(test)]
pub(super) fn items() -> Result<Vec<crate::gateway_task::Item>> {
    crate::gateway_task::items(TASKS.data)
}
impl Hermes {
    pub(super) fn open(&self, req: Request) -> Result<Opened> {
        TASKS.open(
            &self.terminals,
            req,
            || self.profile(false),
            |paths, action, item| match action {
                "deleteSession"
                    if !item.starts_with('-')
                        && !item.is_empty()
                        && lock(&self.sessions)?.iter().any(|row| row.id == item) =>
                {
                    executable(
                        "hermes",
                        paths,
                        vec!["sessions".into(), "delete".into(), item],
                    )
                }
                "installSkill" => {
                    self.skills.check_online(&item)?;
                    executable(
                        "hermes",
                        paths,
                        vec!["skills".into(), "install".into(), item],
                    )
                }
                _ => Err(invalid()),
            },
        )
    }
}
