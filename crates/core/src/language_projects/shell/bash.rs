//! GitBashIntegration.ts. The companion hook always runs as the user,
//! independently from the two mandatory PowerShell profiles.
use super::{read, write};
use flyenv_shared::{Error, Result};
use std::path::Path;

const BEGIN: &str = "# >>> FlyEnv Git Bash integration >>>";
const END: &str = "# <<< FlyEnv Git Bash integration <<<";

fn profile(old: &str, block: &str) -> Result<String> {
    match (old.find(BEGIN), old.find(END)) {
        (None, None) => {
            let gap = if old.is_empty() {
                ""
            } else if old.ends_with('\n') {
                "\n"
            } else {
                "\n\n"
            };
            Ok(format!("{old}{gap}{block}\n"))
        }
        (Some(start), Some(end))
            if start < end && old.rfind(BEGIN) == Some(start) && old.rfind(END) == Some(end) =>
        {
            Ok(format!(
                "{}{}{}",
                &old[..start],
                block,
                &old[end + END.len()..]
            ))
        }
        _ => Err(Error::new(
            "shell",
            "Git Bash profile contains an invalid FlyEnv integration block",
        )),
    }
}

pub fn install_git_bash(root: &Path, home: &Path) -> Result<()> {
    if !home.is_absolute() || home.parent().is_none() || !root.is_absolute() {
        return Err(Error::new("shell", "Missing Windows user profile"));
    }
    let home = home.canonicalize()?;
    let bin = root.join("bin").canonicalize()?;
    if bin != root.canonicalize()?.join("bin") {
        return Err(Error::new("ownership", "Shell directory changed"));
    }
    let hook = bin.join("fly-env.sh");
    let file = super::windows_path(&hook)?;
    let quoted = file.replace('\'', "'\\''");
    let block = format!(
        "{BEGIN}\nif [ -n \"\x24{{BASH_VERSION:-}}\" ] && command -v cygpath >/dev/null 2>&1; then\n  . \"$(cygpath -u '{quoted}')\"\nfi\n{END}"
    );
    let bashrc = home.join(".bashrc");
    let mut profiles = vec![(bashrc.clone(), read(&bashrc)?)];
    for path in [".bash_profile", ".bash_login", ".profile"].map(|name| home.join(name)) {
        if let Some(doc) = read(&path)? {
            profiles.push((path, Some(doc)));
            break;
        }
    }
    if profiles.len() == 1 {
        profiles.push((home.join(".bash_profile"), None));
    }
    let updates = profiles
        .iter()
        .map(|(_, doc)| profile(doc.as_ref().map_or("", |f| &f.text), &block))
        .collect::<Result<Vec<_>>>()?;
    write(&hook, include_str!("fly-env.sh"), read(&hook)?.as_ref())?;
    for ((path, doc), next) in profiles.iter().zip(updates) {
        write(path, &next, doc.as_ref())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn login_profile_precedence_both_validated_before_either_is_written() {
        let area = tempfile::tempdir().unwrap();
        let root = area.path().canonicalize().unwrap().join("test's data");
        fs::create_dir(&root).unwrap();
        let home = root.join("home");
        fs::create_dir(&home).unwrap();
        fs::create_dir(root.join("bin")).unwrap();
        let rc = home.join(".bashrc");
        let login = home.join(".bash_login");
        fs::write(&login, BEGIN).unwrap();
        fs::write(home.join(".profile"), "leave unchanged").unwrap();
        assert!(install_git_bash(&root, &home).is_err());
        assert!(!rc.exists());
        assert!(!root.join("bin/fly-env.sh").exists());
        fs::write(&login, "initial\n").unwrap();
        install_git_bash(&root, &home).unwrap();
        let first = fs::read_to_string(&login).unwrap();
        assert!(first.starts_with("initial\n\n"));
        assert!(first.contains("cygpath -u") && first.contains("test'\\''s data"));
        assert!(first.contains("\x24{BASH_VERSION:-}"));
        assert_eq!(
            fs::read_to_string(home.join(".profile")).unwrap(),
            "leave unchanged"
        );
        assert!(!home.join(".bash_profile").exists());
        install_git_bash(&root, &home).unwrap();
        assert_eq!(fs::read_to_string(login).unwrap(), first);
        assert_eq!(fs::read_to_string(rc).unwrap().matches(BEGIN).count(), 1);
        assert!(profile(&format!("{END}{BEGIN}"), "bad").is_err());
        assert!(profile(&format!("{BEGIN}{END}{BEGIN}"), "bad").is_err());
    }
}
