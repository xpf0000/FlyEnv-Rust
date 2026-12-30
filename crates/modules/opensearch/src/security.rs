//! Original plugins/opensearch/fork/OpenSearch/security.ts.
//! Only lines marked by FlyEnv are restored. Preserve manual comments.
use super::*;
use flyenv_core::files;
use std::io::Write;

const MARK: &str = "# flyenv-dev-mode:";
const DISABLED: &str = "plugins.security.disabled";

fn active(text: &str) -> bool {
    text.lines().any(|line| {
        line.trim()
            .strip_prefix(DISABLED)
            .and_then(|s| s.trim_start().strip_prefix(':'))
            .is_some_and(|s| s.split('#').next().unwrap_or_default().trim() == "true")
    })
}

pub(super) fn change(text: &str, enabled: bool) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let trimmed = line.trim();
        if trimmed
            .strip_prefix(DISABLED)
            .is_some_and(|s| s.trim_start().starts_with(':'))
        {
            continue;
        }
        if enabled && trimmed.starts_with("plugins.security.") {
            lines.push(format!("{MARK} {line}"));
        } else if !enabled
            && let Some(restored) = trimmed
                .strip_prefix(MARK)
                .map(str::trim_start)
                .filter(|s| s.starts_with("plugins.security."))
        {
            lines.push(restored.to_string());
        } else {
            lines.push(line.to_string());
        }
    }
    if enabled {
        while lines.last().is_some_and(|s| s.trim().is_empty()) {
            lines.pop();
        }
        lines.push(format!("{DISABLED}: true"));
        lines.push(String::new());
    }
    lines.join("\n")
}

impl OpenSearchModule {
    pub(super) fn development(&self, bin: &Path, enable: Option<bool>) -> Result<bool> {
        let _files = if enable.is_some() {
            self.files
                .try_lock()
                .map_err(|_| Error::new("inUse", "OpenSearch configuration is busy"))?
        } else {
            lock(&self.files)?
        };
        let install = self.installation(bin)?;
        let enabled = read_or_apply(&install, enable)?;
        // The UI cache is best-effort. The file result is authoritative.
        let _ = desktop::record(&self.owner.path, &install.install_dir, enabled);
        Ok(enabled)
    }
}

fn read_or_apply(install: &discovery::Install, enable: Option<bool>) -> Result<bool> {
    let dir = &install.config;
    let path = dir.join("opensearch.yml");
    if !path.try_exists()? && !path.is_symlink() {
        let Some(enabled) = enable else {
            return Ok(false);
        };
        if !dir.try_exists()? {
            fs::create_dir(dir)?;
        }
        install.verify()?;
        let mut output = tempfile::NamedTempFile::new_in(dir)?;
        output.write_all(change("", enabled).as_bytes())?;
        output.as_file().sync_all()?;
        output.persist_noclobber(path).map_err(|e| e.error)?;
        return Ok(enabled);
    }
    files::checked_private_file(&path, dir)?;
    let id = files::file_id(&path.metadata()?)?;
    let doc = files::read_config(&path, dir)?;
    let Some(enabled) = enable else {
        return Ok(active(&doc.text));
    };
    install.verify()?;
    files::save_private_config_bound(&path, dir, &change(&doc.text, enabled), &doc.revision, &id)?;
    Ok(enabled)
}

#[test]
fn development_restores_only_its_own_marked_settings() {
    let input = "# plugins.security.disabled: true\ncluster.name: local\nplugins.security.ssl.http.enabled: true\n# flyenv-dev-mode: unrelated\n";
    assert!(!active(input));
    let enabled = change(input, true);
    assert!(active(&enabled));
    assert!(enabled.contains("# flyenv-dev-mode: plugins.security.ssl.http.enabled: true"));
    assert_eq!(change(&enabled, true), enabled);
    assert_eq!(change(&enabled, false), input);
    assert!(active(" plugins.security.disabled : true # local"));
    assert!(!active("plugins.security.disabled: trueish"));
    assert!(!active(&change("plugins.security.disabled : true", false)));
}
