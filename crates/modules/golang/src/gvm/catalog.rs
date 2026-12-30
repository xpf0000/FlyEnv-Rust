//! The GVM tab lists precisely the versions reported by the selected manager.
use super::{Manager, Root, official_name};
use crate::release;
use flyenv_platform::command::{Cancellation, command_output_with_limit};
use flyenv_shared::{Error, Result};
use serde::Serialize;
use std::{collections::BTreeMap, process::Command, thread, time::Duration};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    available: bool,
    versions: Vec<Version>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    name: String,
    version: String,
    installed: bool,
    is_default: bool,
}

fn lines(text: &str) -> impl Iterator<Item = (&str, bool)> {
    text.lines().filter_map(|line| {
        let line = line.trim();
        let plain = line.strip_prefix("=>");
        let name = plain.unwrap_or(line).split_whitespace().next()?;
        official_name(name).then_some((name, plain.is_some()))
    })
}

fn merge(available: &str, installed: &str) -> Vec<Version> {
    let mut entries = BTreeMap::new();
    for (name, _) in lines(available) {
        entries.insert(name, None);
    }
    for (name, default) in lines(installed) {
        entries.insert(name, Some(default));
    }
    let mut versions = entries
        .into_iter()
        .map(|(name, state)| Version {
            version: name[2..].to_owned(),
            name: name.to_owned(),
            installed: state.is_some(),
            is_default: state == Some(true),
        })
        .collect::<Vec<_>>();
    versions.sort_by_cached_key(|item| std::cmp::Reverse(release(&item.version)));
    versions
}

impl Root {
    fn list(&self, operation: &'static str) -> Result<String> {
        // Pass paths as positional arguments, including custom roots containing quotes.
        let mut cmd = Command::new("/bin/bash");
        cmd.args([
            "--noprofile",
            "--norc",
            "-c",
            r#"source "$1/scripts/gvm" && [ "$GVM_ROOT" = "$1" ] && gvm "$2""#,
            "flyenv-gvm",
        ])
        .arg(&self.0)
        .arg(operation)
        .current_dir(&self.0)
        .env("GVM_ROOT", &self.0)
        .env_remove("BASH_ENV");
        let out = command_output_with_limit(&mut cmd, Duration::from_secs(65), 1024 * 1024)?;
        if !out.status.success() {
            return Err(Error::new(
                "gvmCatalog",
                format!(
                    "gvm {operation}: {} {}",
                    out.status,
                    String::from_utf8_lossy(&out.stderr)
                        .trim()
                        .chars()
                        .take(512)
                        .collect::<String>()
                ),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn catalog(&self) -> Result<Vec<Version>> {
        let cancellation = Cancellation::current().unwrap_or_default();
        thread::scope(|scope| {
            let all = scope.spawn(|| cancellation.run(|| self.list("listall")));
            let local = self.list("list");
            let all = all
                .join()
                .map_err(|_| Error::new("gvmCatalog", "GVM listall failed"))??;
            Ok(merge(&all, &local?))
        })
    }
}

impl Manager {
    pub fn catalog(&self) -> Result<Catalog> {
        let Some(root) = Root::discover()? else {
            return Ok(Catalog {
                available: false,
                versions: Vec::new(),
            });
        };
        let versions = root.catalog()?;
        Ok(Catalog {
            available: true,
            versions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn source_selected_gvm_once_per_parallel_listing_and_merge_official_versions() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap().join("O'Neil go kit");
        fs::create_dir_all(root.join("scripts")).unwrap();
        fs::write(root.join("scripts/gvm"),r#"
gvm() {
    touch "$GVM_ROOT/$1"
    if [ "$1" = listall ]; then other=list; else other=listall; fi
    for i in {1..60}; do [ -f "$GVM_ROOT/$other" ] && break; /bin/sleep .02; done
    [ -f "$GVM_ROOT/$other" ] || return 33
    case "$1" in
        listall) printf '%s\n' 'go1.9.2' 'go1.10.0' 'go1.9.2' 'go1.27rc1' 'go1.30' 'system' 'go1.2.3.bad' ;;
        list) printf '%s\n' '=> go1.9.2' 'go1.9.2' '=>go1.26.0 (default)' 'mygo1.2.3' ;;
    esac
}
"#).unwrap();
        let rows = Root(root.clone()).catalog().unwrap();
        assert_eq!(
            rows.iter()
                .map(|r| (&*r.name, r.installed, r.is_default))
                .collect::<Vec<_>>(),
            [
                ("go1.26.0", true, true),
                ("go1.10.0", false, false),
                ("go1.9.2", true, false)
            ]
        );
        fs::write(root.join("scripts/gvm"), "gvm() { [ \"$1\" = list ]; }\n").unwrap();
        assert!(Root(root).catalog().is_err());
    }
}
