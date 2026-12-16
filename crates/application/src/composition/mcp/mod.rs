use super::*;
use serde_json::{Value, json};
use std::sync::OnceLock;
mod context;
mod services;
mod sites;

type Shared = Arc<OnceLock<Weak<ModuleRegistry>>>;
struct Adapter {
    root: PathBuf,
    modules: Shared,
    services: services::Services,
}
impl Adapter {
    fn registry(&self) -> Result<Arc<ModuleRegistry>> {
        self.modules
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| Error::new("closing", "Module registry closing"))
    }
}
impl flyenv_mcp::Backend for Adapter {
    fn revision(&self, name: &str, _args: &Value) -> Result<Option<String>> {
        let registry = self.registry()?;
        registry.admission.external(false, || match name {
            "create_site" | "update_site" | "delete_site" => sites::revision(&registry).map(Some),
            _ => Ok(None),
        })
    }
    fn invoke(
        &self,
        name: &str,
        args: &Value,
        mask: bool,
        expected: Option<&str>,
    ) -> Result<Value> {
        let registry = self.registry()?;
        registry.admission.external(false, || match name {
            "list_sites" | "create_site" | "update_site" | "delete_site" => sites::invoke(
                &self.services,
                &registry,
                &self.root,
                name,
                args,
                mask,
                expected,
            ),
            "get_database_connection_info"
            | "resolve_site_runtime"
            | "get_service_exec_info"
            | "resolve_site_urls"
            | "get_managed_file_map" => context::invoke(&registry, &self.root, name, args, mask),
            _ => self.services.invoke(&registry, name, args, mask),
        })
    }
    fn register_client(&self, client: &str, url: &str, token: &str) -> Result<bool> {
        if !matches!(
            client,
            "claudeCode" | "antigravity" | "codex" | "copilotCli" | "openCode" | "kimi"
        ) {
            return Err(Error::new("argument", "Unknown MCP client"));
        }
        let module = self.registry()?.get(client)?;
        let operation = module
            .operations()
            .into_iter()
            .find(|op| op.name == "addMcp")
            .ok_or_else(|| Error::new("unsupported_capability", "MCP client unavailable"))?;
        let kind = if client == "openCode" {
            "remote"
        } else {
            "http"
        };
        let body = json!({"name":"flyenv","type":kind,"commandOrUrl":url,"token":token});
        let result = operation.invoke(&body.to_string())?;
        serde_json::from_str(&result)
            .map_err(|_| Error::new("mcpConfig", "Unexpected MCP client result"))
    }
}
pub(super) fn register(
    registry: &mut ModuleRegistry,
    root: &Path,
    modules: Shared,
    terminal: &crate::terminal::TerminalRuntime,
) -> Result<()> {
    let root = root.to_owned();
    let packages = terminal.packages.clone();
    let terminals = terminal.terminals.clone();
    registry.register(flyenv_mcp::MANIFEST, move || {
        let packages = packages.clone();
        let terminals = terminals.clone();
        let services = services::Services::new(
            root.clone(),
            Arc::new(move |bin, run| packages.start(&terminals, Some(bin), run)),
        );
        let backend = Adapter {
            root: root.clone(),
            modules: modules.clone(),
            services,
        };
        Ok(Arc::new(flyenv_mcp::Mcp::new(&root, Arc::new(backend))?))
    })
}
