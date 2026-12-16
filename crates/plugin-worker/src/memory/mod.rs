pub mod coordinator;
use coordinator::Ticket;
mod cache;
mod maintenance;
mod projects;
mod record;
mod search;
mod validation;
fn failure(code: &str) -> Value {
    let outcome = match code {
        "scope_commit_unknown" => "unknown",
        "busy" => "busy",
        _ => "failed",
    };
    json!({"outcome":outcome,"error_code":code})
}
use serde_json::{Value, json};
use std::path::PathBuf;

pub struct Engine {
    root: PathBuf,
    cache: cache::Cache,
    relink: projects::Relink,
    maintenance: maintenance::Maintenance,
}
impl Engine {
    pub fn open(root: PathBuf) -> Result<Self, &'static str> {
        maintenance::recover(&root)?;
        Ok(Self {
            root,
            cache: Default::default(),
            relink: Default::default(),
            maintenance: Default::default(),
        })
    }

    fn operation(
        &self,
        ticket: &mut Ticket,
        method: &str,
        raw: Value,
        project: Option<&str>,
    ) -> Result<Value, Value> {
        let mut raw = raw;
        if project.is_some() {
            if !raw.is_object() || raw.get("scope").is_some() || raw.get("project_path").is_some() {
                return Err(failure("invalid_input"));
            }
            raw["scope"] = json!("project");
            raw["project_path"] = json!("/registered-project");
        }
        if method == "universe" && (raw.get("limit").is_some() || raw.get("cursor").is_some()) {
            return Err(failure("invalid_input"));
        }
        let query = matches!(method, "search" | "universe");
        let input =
            validation::validate(if query { "search" } else { method }, raw).map_err(failure)?;
        let resolved = projects::resolve(&self.root, &input, method == "store", project);
        let mut keys: Vec<_> = resolved
            .iter()
            .flatten()
            .map(|scope| scope.key.clone())
            .collect();
        if input["include_global"] == true {
            keys.push("global".into())
        }
        ticket.run(keys);
        if query {
            return self.search(method, &input, resolved);
        }
        let scopes = resolved?;
        let mut found = None;
        let mut warnings = vec![];
        let mut unavailable = false;
        for scope in &scopes {
            let check = || -> Result<(bool, Vec<Value>), &'static str> {
                scope.prepare(method == "store")?;
                let recovered = record::recover(&scope.path)?;
                if scopes.len() == 1 {
                    return Ok((false, recovered));
                }
                let id = if method == "store" {
                    record::store_id(&scope.key, input["request_id"].as_str().unwrap_or_default())
                } else {
                    input["id"].as_str().unwrap_or_default().to_owned()
                };
                Ok((
                    record::read_document(&scope.path, &id, None)?.is_some(),
                    recovered,
                ))
            };
            match check() {
                Ok((exists, recovered)) => {
                    warnings.extend(recovered);
                    if exists && found.replace(scope).is_some() {
                        return Err(
                            json!({"outcome":"conflict","error_code":if method=="store"{"merged_request_conflict"}else{"merged_record_conflict"}}),
                        );
                    }
                }
                Err(code) if method == "get" && scopes.len() > 1 => {
                    unavailable = true;
                    warnings.push(json!({"code":code,"id":scope.key.strip_prefix("project:")}));
                }
                Err(code) => return Err(failure(code)),
            }
        }
        if found.is_none() && unavailable {
            return Err(
                json!({"outcome":"failed","error_code":"merged_scope_unavailable","warnings":warnings}),
            );
        }
        let target = found.unwrap_or(&scopes[0]);
        let mut result = record::call(&target.key, &target.path, method, input);
        if method == "forget" || result["outcome"] == "unknown" {
            self.cache.invalidate(&target.key);
        } else if matches!(method, "store" | "update")
            && result["outcome"] == "success"
            && let Some(id) = result["data"]["id"].as_str()
            && self.cache.publish(target, id).is_err()
        {
            self.cache.invalidate(&target.key);
            warnings.push(json!({"code":"cache_invalidated"}));
        }
        if !warnings.is_empty() {
            warnings.extend(result["warnings"].as_array().into_iter().flatten().cloned());
            warnings.truncate(100);
            result["warnings"] = json!(warnings);
        }
        Ok(result)
    }
    fn search(
        &self,
        method: &str,
        input: &Value,
        resolved: Result<Vec<projects::Scope>, Value>,
    ) -> Result<Value, Value> {
        let mut extra = json!({});
        let mut snapshots = vec![];
        match resolved {
            Err(err) if err["error_code"] == "project_unregistered" => {
                extra["unregistered"] = json!(true);
                if let Some(candidates) = err.get("project_candidates") {
                    extra["project_candidates"] = candidates.clone()
                }
            }
            Err(err) => return Err(err),
            Ok(scopes) => {
                let mut warnings = Vec::new();
                for scope in &scopes {
                    match self.cache.snapshot(scope) {
                        Ok(snapshot) => snapshots.push(snapshot),
                        Err(code) if scopes.len() > 1 => warnings
                            .push(json!({"code":code,"id":scope.key.strip_prefix("project:")})),
                        Err(code) => return Err(failure(code)),
                    }
                }
                snapshots
                    .first_mut()
                    .ok_or_else(|| failure("merged_scopes_unavailable"))?
                    .warnings
                    .extend(warnings);
            }
        }
        if input["scope"] == "project" && input["include_global"] == true {
            snapshots.push(
                self.cache
                    .snapshot(&projects::Scope::global(&self.root))
                    .map_err(failure)?,
            );
        }
        Ok(if method == "universe" {
            search::universe(&snapshots, input, extra)
        } else {
            search::page(&snapshots, input, extra)
        })
    }
    pub fn call(&self, ticket: &mut Ticket, method: &str, args: &[Value]) -> Value {
        if matches!(method, "backup" | "restoreBackup") {
            ticket.exclusive();
            let before = self.maintenance.generation();
            let reply = self.maintenance.call(&self.root, method, args);
            if before != self.maintenance.generation() {
                self.cache.clear();
                self.relink.reset();
                record::reset(&self.root);
            }
            return reply;
        }
        if method == "maintenanceResult" {
            return self.maintenance.call(&self.root, method, args);
        }
        if self.maintenance.unavailable() {
            return failure("restore_recovery_required");
        }
        let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
        match method {
            "runtimeInfo" => json!({"outcome":"success","data":{"dataRoot":self.root}}),
            "universe" => self
                .operation(ticket, "universe", arg(0), None)
                .unwrap_or_else(|v| v),
            "universeForProject" => match args.first().and_then(Value::as_str) {
                Some(id) => self
                    .operation(ticket, "universe", arg(1), Some(id))
                    .unwrap_or_else(|v| v),
                None => failure("invalid_project_id"),
            },
            "relinkProject" => {
                ticket.exclusive();
                let result = self.relink.apply(&self.root, &arg(0));
                if result["outcome"] == "success" || result["outcome"] == "unknown" {
                    self.cache.clear()
                }
                result
            }
            "inspectRecovery" => projects::inspect(&self.root),
            "listProjects" => projects::list(&self.root).unwrap_or_else(failure),
            "callForProject" => match (
                args.first().and_then(Value::as_str),
                args.get(1).and_then(Value::as_str),
            ) {
                (Some(id), Some(op @ ("store" | "get" | "update" | "search" | "forget"))) => self
                    .operation(ticket, op, arg(2), Some(id))
                    .unwrap_or_else(|v| v),
                _ => failure("invalid_method"),
            },
            "store" | "get" | "update" | "search" | "forget" => {
                let mut result = self
                    .operation(ticket, method, arg(0), None)
                    .unwrap_or_else(|v| v);
                result["isError"] = json!(
                    !matches!(
                        result["outcome"].as_str(),
                        Some("success" | "already_deleted")
                    ) && !(method == "search"
                        && result["outcome"] == "partial"
                        && result.get("data").is_some())
                );
                result
            }
            _ => json!({"outcome":"failed","error_code":"invalid_method","isError":true}),
        }
    }
}
