use super::slots::Slot;
use crate::language_projects::shell::{profile::quoted, read, write};
use flyenv_shared::{Error, Result};
use std::path::Path;

const BEGIN: &str = "# >>> FlyEnv managed commands >>>";
const END: &str = "# <<< FlyEnv managed commands <<<";

pub(super) fn path_entry(path: &Path) -> Result<String> {
    if !path.is_absolute()
        || path
            .to_str()
            .is_none_or(|p| p.contains(':') || p.chars().any(char::is_control))
    {
        return Err(Error::new("path", "Invalid shell PATH directory"));
    }
    quoted(path)
}

fn priority(path: &Path) -> usize {
    let resolved = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    if resolved == path
        && let Ok(command) = path.join("bin/python3").canonicalize()
        && let Some(parent) = command.parent()
    {
        return parent.to_string_lossy().encode_utf16().count();
    }
    resolved.to_string_lossy().encode_utf16().count()
}

fn block(alias: &Path, slots: &[Slot]) -> Result<String> {
    let mut paths: Vec<_> = slots.iter().flat_map(|s| &s.paths).collect();
    paths.sort_by_cached_key(|path| std::cmp::Reverse(priority(path)));
    let mut entries = vec![path_entry(alias)?];
    let mut exports = String::new();
    for path in &paths {
        entries.push(path_entry(path)?);
    }
    // A shared prefix such as /usr may contain a Java installer stub.
    // Only export JAVA_HOME for the chosen Java binary. Gradle retains the
    // original check for a gradle command in the exported bin directory.
    for (command, variable) in [("java", "JAVA_HOME"), ("gradle", "GRADLE_HOME")] {
        if let Some(path) = paths.iter().find(|p| {
            let tool = p.join(command);
            p.ends_with("bin")
                && tool.is_file()
                && (variable != "JAVA_HOME"
                    || slots.iter().any(|slot| {
                        slot.paths.contains(p)
                            && tool.canonicalize().is_ok_and(|bin| bin == slot.bin)
                    }))
        }) {
            let real = path.canonicalize()?;
            if let Some(root) = real.parent() {
                exports.push_str(&format!("\nexport {variable}={}", path_entry(root)?));
            }
        }
    }
    Ok(format!(
        "{BEGIN}\nexport PATH={}:\"$PATH\"{exports}\n{END}\n",
        entries.join(":")
    ))
}

fn merge(text: &str, block: &str) -> Result<String> {
    if text.contains("\r\n") && text.replace("\r\n", "").contains('\n') {
        return Err(Error::new(
            "encoding",
            "Mixed line endings in shell profile",
        ));
    }
    let mut result = String::new();
    let mut inside = false;
    let mut found = false;
    for line in text.split_inclusive('\n') {
        match line.trim_end_matches(['\r', '\n']) {
            BEGIN if !found => {
                found = true;
                inside = true;
                result.push_str(block);
            }
            END if inside => inside = false,
            BEGIN | END => return Err(Error::new("conflict", "Ambiguous FlyEnv profile markers")),
            _ if !inside => result.push_str(line),
            _ => {}
        }
    }
    if inside {
        return Err(Error::new("conflict", "Incomplete FlyEnv profile block"));
    }
    if !found {
        if !result.is_empty() && !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str(block);
    }
    Ok(result)
}

fn update(profile: &Path, block: &str) -> Result<()> {
    let old = read(profile)?;
    let text = old.as_ref().map_or("", |doc| doc.text.as_str());
    let next = merge(text, block)?;
    write(profile, &next, old.as_ref())
}

pub(super) fn apply(
    home: &Path,
    alias: &Path,
    slots: &[Slot],
) -> Result<(Vec<String>, Vec<String>)> {
    let block = block(alias, slots)?;
    let mut completed = Vec::new();
    let mut failed = Vec::new();
    for name in [".bashrc", ".zshrc"] {
        match update(&home.join(name), &block) {
            Ok(()) => completed.push(name.to_owned()),
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    Ok((completed, failed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink, process::Command};

    #[test]
    fn retry_only_profiles_keeps_foreign_exports_and_shell_characters() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().canonicalize().unwrap();
        let bash = home.join(".bashrc");
        let zsh = home.join(".zshrc");
        let alias = home.join("$(echo bad) \" $HOME `pwd`");
        let raw =
            "export EDITOR=vi\nexport JAVA_HOME=\"private\"\nexport PATH=\"/opt/tools:$PATH\"";
        fs::create_dir(&bash).unwrap();
        fs::write(&zsh, raw).unwrap();
        let (ok, failed) = apply(&home, &alias, &[]).unwrap();
        assert_eq!(ok, [".zshrc"]);
        assert!(failed[0].contains(".bashrc"));
        let first = fs::read_to_string(&zsh).unwrap();
        assert!(first.starts_with(raw));
        fs::remove_dir(&bash).unwrap();
        assert!(apply(&home, &alias, &[]).unwrap().1.is_empty());
        assert_eq!(fs::read_to_string(&zsh).unwrap(), first);
        for (shell, profile, prefix) in [("/bin/bash", bash, ""), ("/bin/zsh", zsh, "/opt/tools:")]
        {
            let output = Command::new(shell)
                .env_clear()
                .env("HOME", &home)
                .env("PATH", "/usr/bin")
                .args(["-fc", r#"source "$1"; printf %s "$PATH""#, "test"])
                .arg(profile)
                .output()
                .unwrap();
            assert!(output.status.success());
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                format!("{}:{prefix}/usr/bin", alias.display())
            );
        }
    }

    #[test]
    fn tool_homes_and_path_order_follow_real_installations() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        let mut slots = vec![];
        for (tool, name) in [("gradle", "x"), ("java", "much-longer-dir")] {
            let install = root.join(name);
            let link = root.join(tool);
            let bin = install.join("bin").join(tool);
            fs::create_dir_all(install.join("bin")).unwrap();
            fs::write(&bin, "").unwrap();
            symlink(&install, &link).unwrap();
            slots.push(Slot {
                flag: tool.into(),
                root: install,
                bin,
                paths: vec![link.clone(), link.join("bin")],
            });
        }
        // The macOS system prefix also contains a Java installer stub.
        fs::write(slots[0].root.join("bin/java"), "").unwrap();
        let standalone = block(&root.join("alias"), &slots[..1]).unwrap();
        assert!(!standalone.contains("JAVA_HOME"));
        let content = block(&root.join("alias"), &slots).unwrap();
        assert!(content.find("/java/bin").unwrap() < content.find("/gradle/bin").unwrap());
        assert!(content.contains(&format!(
            "export JAVA_HOME=\"{}/much-longer-dir\"",
            root.display()
        )));
        assert!(content.contains(&format!("export GRADLE_HOME=\"{}/x\"", root.display())));
        let next = merge(&content, &block(&root.join("alias"), &[]).unwrap()).unwrap();
        assert!(!next.contains("_HOME"));
        assert!(merge(BEGIN, &next).is_err());
        assert!(merge(&content.repeat(2), &next).is_err());
        assert!(path_entry(Path::new("/a:b")).is_err());
    }
}
