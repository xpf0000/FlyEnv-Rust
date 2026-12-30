//! Follow brew-src.sh's scalar exports and remotes without evaluating either
//! shell profile. Source values always come from the bundled mirror table.
use super::{Selection, error};
use flyenv_core::package_manager::catalog::locate;
use flyenv_module_api::package_catalog::PackageSource;
use flyenv_platform::command::command_output;
use flyenv_shared::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
    time::Duration,
};

use flyenv_platform::macos_login::HOMEBREW_MIRROR_KEYS as VARIABLES;

#[derive(Deserialize)]
struct Mirror {
    remotes: [String; 3],
    exports: BTreeMap<String, String>,
}

fn mirrors() -> Result<&'static BTreeMap<String, Mirror>> {
    static MIRRORS: LazyLock<serde_json::Result<BTreeMap<String, Mirror>>> =
        LazyLock::new(|| serde_json::from_str(include_str!("brew.json")));
    MIRRORS.as_ref().map_err(error)
}

#[derive(Serialize)]
pub(super) struct Status {
    available: bool,
    current: String,
}

fn output(command: &mut Command) -> Result<String> {
    let output = command_output(command, Duration::from_secs(30)).map_err(error)?;
    if !output.status.success() {
        return Err(error(String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn git(repo: &Path, args: &[&str]) -> Result<String> {
    // A missing tap must never fall back to its parent repository.
    if !repo.join(".git").exists() {
        return Err(error("Missing Homebrew repository"));
    }
    output(
        Command::new("/usr/bin/git")
            .current_dir(repo)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .args(args),
    )
}

fn detect(text: &str) -> &'static str {
    for (host, source) in [
        ("tsinghua.edu.cn", "tsinghua"),
        ("bfsu.edu.cn", "bfsu"),
        ("cloud.tencent.com", "tencent"),
        ("aliyun.com", "aliyun"),
        ("ustc.edu.cn", "ustc"),
    ] {
        if text.contains(host) {
            return source;
        }
    }
    "default"
}

fn installation() -> Result<(bool, Option<PathBuf>)> {
    let Some(bin) = locate(PackageSource::Brew, false)? else {
        return Ok((false, None));
    };
    let query = |option: &str| {
        output(
            Command::new(&bin)
                .envs(flyenv_core::download::package_environment(
                    PackageSource::Brew,
                ))
                .arg(option),
        )
        .ok()
        .filter(|value| !value.is_empty())
    };
    let home = query("--repo")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    Ok((query("--cellar").is_some(), home))
}

pub(super) fn current() -> Result<Status> {
    let (available, home) = installation()?;
    let current = home
        .and_then(|dir| git(&dir, &["remote", "-v"]).ok())
        .map_or_else(String::new, |text| detect(&text).to_owned());
    Ok(Status { available, current })
}

fn exports(path: &Path, mirror: &Mirror) -> Result<()> {
    let (before, permissions) = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => (
            fs::read_to_string(path).map_err(error)?,
            Some(metadata.permissions()),
        ),
        Ok(_) => {
            return Err(error(format!(
                "Not a regular shell profile: {}",
                path.display()
            )));
        }
        Err(e) if e.kind() == ErrorKind::NotFound && mirror.exports.is_empty() => return Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => (String::new(), None),
        Err(e) => return Err(error(e)),
    };
    let mut after = String::new();
    for line in before.split_inclusive('\n') {
        if !VARIABLES
            .iter()
            .any(|key| line.trim_start().starts_with(&format!("export {key}=")))
        {
            after.push_str(line);
        }
    }
    for key in VARIABLES {
        if let Some(value) = mirror.exports.get(key) {
            if !after.is_empty() && !after.ends_with('\n') {
                after.push('\n');
            }
            after.push_str(&format!("export {key}={value}\n"));
        }
    }
    if before == after {
        return Ok(());
    }
    let mut temp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| error("Missing profile directory"))?,
    )
    .map_err(error)?;
    temp.write_all(after.as_bytes()).map_err(error)?;
    temp.as_file()
        .set_permissions(
            permissions
                .clone()
                .unwrap_or_else(|| fs::Permissions::from_mode(0o600)),
        )
        .map_err(error)?;
    if permissions.is_some() {
        if path.is_symlink() || fs::read_to_string(path).map_err(error)? != before {
            return Err(error("Shell profile changed while editing"));
        }
        temp.persist(path).map_err(error)?;
    } else {
        temp.persist_noclobber(path).map_err(error)?;
    }
    Ok(())
}

fn write_source(home: &Path, repo: &Path, code: &str) -> Result<&'static Mirror> {
    let mirror = mirrors()?
        .get(code)
        .ok_or_else(|| error("Unknown Homebrew mirror"))?;
    let mut failures = vec![];
    for name in [".zshrc", ".bash_profile"] {
        if let Err(e) = exports(&home.join(name), mirror) {
            failures.push(format!("{name}: {}", e.message));
        }
    }
    for (i, tap) in [
        "",
        "Library/Taps/homebrew/homebrew-core",
        "Library/Taps/homebrew/homebrew-cask",
    ]
    .iter()
    .enumerate()
    {
        let dir = repo.join(tap);
        if i != 0 && !dir.is_dir() {
            continue;
        }
        if let Err(e) = git(&dir, &["remote", "set-url", "origin", &mirror.remotes[i]]) {
            failures.push(format!("{}: {}", dir.display(), e.message));
        }
    }
    if !failures.is_empty() {
        return Err(error(failures.join("\n")));
    }
    Ok(mirror)
}

pub(super) fn switch(
    choice: Selection,
    network: &flyenv_core::download::NetworkProfile,
) -> Result<Status> {
    let (true, Some(repo)) = installation()? else {
        return Err(error("Homebrew unavailable"));
    };
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| error("Missing home directory"))?;
    apply(&home, &repo, choice, network)
}

fn apply(
    home: &Path,
    repo: &Path,
    choice: Selection,
    network: &flyenv_core::download::NetworkProfile,
) -> Result<Status> {
    // The selector already disables unchanged choices. An explicit retry
    // must reconcile the profiles and taps even if origin succeeded earlier.
    let mirror = write_source(home, repo, &choice.source)?;
    network.set_brew_source(&mirror.exports);
    Ok(Status {
        available: true,
        current: choice.source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(path: &Path) {
        fs::create_dir_all(path).unwrap();
        output(
            Command::new("/usr/bin/git")
                .current_dir(path)
                .args(["init", "-q"]),
        )
        .unwrap();
        git(
            path,
            &["remote", "add", "origin", "https://example.invalid/custom"],
        )
        .unwrap();
    }

    #[test]
    fn switches_local_git_checkouts_and_both_profiles_without_sourcing_them() {
        let base = tempfile::tempdir().unwrap();
        let home = base.path();
        let checkout = home.join("brew repo with spaces");
        let core = checkout.join("Library/Taps/homebrew/homebrew-core");
        let cask = checkout.join("Library/Taps/homebrew/homebrew-cask");
        repo(&checkout);
        repo(&core);
        assert_eq!(
            detect(&git(&checkout, &["remote", "-v"]).unwrap()),
            "default"
        );
        let marker = home.join("must-not-run");
        let kept = format!("touch '{}'\nexport OTHER=1\n", marker.display());
        fs::write(
            home.join(".zshrc"),
            format!("{kept}export HOMEBREW_BOTTLE_DOMAIN=old\n"),
        )
        .unwrap();
        assert!(write_source(home, &checkout, "--bad").is_err());
        for code in ["tsinghua", "bfsu", "tencent", "aliyun", "ustc", "default"] {
            if code == "bfsu" {
                repo(&cask);
            }
            write_source(home, &checkout, code).unwrap();
            for (index, dir) in [&checkout, &core, &cask].iter().enumerate() {
                if !dir.exists() {
                    continue;
                }
                let remote = git(dir, &["remote", "get-url", "origin"]).unwrap();
                assert_eq!(remote, mirrors().unwrap()[code].remotes[index]);
                assert_eq!(detect(&remote), code);
            }
            for profile in [".zshrc", ".bash_profile"] {
                let contents = fs::read_to_string(home.join(profile)).unwrap();
                if profile == ".zshrc" {
                    assert!(contents.starts_with(&kept))
                }
                assert_eq!(
                    contents.matches("export HOMEBREW_").count(),
                    mirrors().unwrap()[code].exports.len()
                );
                for (key, value) in &mirrors().unwrap()[code].exports {
                    assert!(contents.contains(&format!("export {key}={value}\n")));
                }
            }
            assert!(!marker.exists());
        }
        assert_eq!(fs::read_to_string(home.join(".zshrc")).unwrap(), kept);
        assert!(!marker.exists());
    }

    #[test]
    fn partial_profile_failure_does_not_overwrite_symlink_or_skip_independent_work() {
        let base = tempfile::tempdir().unwrap();
        let home = base.path();
        let checkout = home.join("homebrew");
        repo(&checkout);
        let protected = home.join("unrelated");
        fs::write(&protected, "protected").unwrap();
        std::os::unix::fs::symlink(&protected, home.join(".zshrc")).unwrap();
        let network = flyenv_core::download::NetworkProfile::default();
        network.set_brew_source(&BTreeMap::new());
        let submit = || {
            apply(
                home,
                &checkout,
                Selection {
                    source: "bfsu".into(),
                },
                &network,
            )
        };
        assert!(submit().is_err());
        assert_eq!(fs::read_to_string(&protected).unwrap(), "protected");
        assert!(
            fs::read_to_string(home.join(".bash_profile"))
                .unwrap()
                .contains("HOMEBREW_API_DOMAIN")
        );
        assert_eq!(detect(&git(&checkout, &["remote", "-v"]).unwrap()), "bfsu");
        assert!(
            submit().is_err(),
            "the matching remote cannot hide a failed shell profile"
        );
        assert!(
            network
                .run(|| flyenv_core::download::package_environment(PackageSource::Brew))
                .is_empty()
        );
        fs::remove_file(home.join(".zshrc")).unwrap();
        assert_eq!(submit().unwrap().current, "bfsu");
        let expected = &mirrors().unwrap()["bfsu"].exports;
        assert_eq!(
            &network.run(|| flyenv_core::download::package_environment(PackageSource::Brew)),
            expected
        );
        for name in [".zshrc", ".bash_profile"] {
            let text = fs::read_to_string(home.join(name)).unwrap();
            for (key, value) in expected {
                assert_eq!(text.matches(&format!("export {key}={value}\n")).count(), 1);
            }
        }
    }
}
