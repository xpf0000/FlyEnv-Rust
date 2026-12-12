//! The original FlyEnv feeds select macOS binaries. Only the corresponding
//! publisher asset and its release digest are eligible for installation.
use super::{Runtime, discovery};
use flyenv_core::{
    download::{InstallContext, github_release, managed_zip},
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use reqwest::{Client, Response};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

const BUN_DIR: &str = if cfg!(target_arch = "aarch64") {
    "bun-darwin-aarch64"
} else {
    "bun-darwin-x64"
};

#[derive(Default)]
pub(super) struct Publisher<const BUN: bool>(github_release::Pins);

impl<const BUN: bool> Publisher<BUN> {
    const RUNTIME: Runtime = if BUN { Runtime::Bun } else { Runtime::Deno };
    const SOURCE: github_release::Source = if BUN {
        github_release::Source {
            app: "bun",
            repository: "oven-sh/bun",
            tag_prefix: "bun-v",
            filename: |_| format!("{BUN_DIR}.zip"),
        }
    } else {
        github_release::Source {
            app: "deno",
            repository: "denoland/deno",
            tag_prefix: "v",
            filename: |_| format!("deno-{}-apple-darwin.zip", std::env::consts::ARCH),
        }
    };
}

impl<const BUN: bool> managed_zip::Publisher for Publisher<BUN> {
    const BIN: &'static str = Self::RUNTIME.id();
    const METADATA_SOURCE: &'static str = "GitHub release asset digest";
    type Asset = u64;
    fn url(version: &str) -> String {
        Self::SOURCE.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Self::SOURCE.catalog(cache)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        Self::SOURCE.verified_asset(&self.0, client, version).await
    }
    async fn asset(client: &Client, id: u64) -> Result<Response> {
        Self::SOURCE.asset(client, id).await
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        if BUN {
            tree.join(BUN_DIR)
        } else {
            tree.to_path_buf()
        }
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        // ZIP extraction creates fresh regular files without executable bits.
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let home = tempfile::tempdir()?;
        let out = run(ctx, &mut discovery::probe_command(&bin, home.path()))?;
        if discovery::parse(Self::RUNTIME, out)? != version {
            return Err(Error::new(
                "version",
                "Runtime version differs from the selected release",
            ));
        }
        Ok(())
    }
    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        if !BUN {
            return Ok(None);
        }
        let alias = bin.with_file_name("bunx");
        if bunx_identity(&alias, bin)?.is_some() {
            return Err(protected(&alias));
        }
        let home = tempfile::tempdir()?;
        let result = run(ctx, &mut completions(bin, home.path()));
        // Bun 1.3.14 creates an absolute link into this private stage. Only
        // replace a newly generated link to this binary, never follow it.
        let generated = bunx_identity(&alias, bin)?.is_some();
        if generated {
            fs::remove_file(&alias)?;
        }
        if !result?.status.success() {
            return Err(Error::new(
                "completion",
                "Bun completions failed in the isolated home",
            ));
        }
        if !generated {
            return Ok(None);
        }
        symlink("bun", &alias)?;
        bunx_identity(&alias, Path::new("bun"))
    }
    fn check_removal(root: &Path) -> Result<()> {
        let files = [Self::BIN, managed_zip::RECEIPT];
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            match entry.file_name().to_str() {
                Some(name) if ty.is_file() && files.contains(&name) => {}
                Some("bunx") if BUN && ty.is_symlink() => {}
                _ => return Err(protected(&entry.path())),
            }
        }
        Ok(())
    }
    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        if BUN {
            let alias = root.join("bunx");
            if bunx_identity(&alias, Path::new("bun"))?.as_deref() != expected {
                return Err(protected(&alias));
            }
        }
        Ok(())
    }
}

fn protected(path: &Path) -> Error {
    Error::new(
        "ownership",
        format!("Preserve the unrecognized file at {}", path.display()),
    )
}

// The receipt binds the link itself, including replacement with the same
// spelling. The package snapshot separately protects its executable.
fn bunx_identity(link: &Path, target: &Path) -> Result<Option<String>> {
    let meta = match link.symlink_metadata() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    if !meta.is_symlink()
        || meta.nlink() != 1
        || fs::read_link(link)?.as_os_str() != target.as_os_str()
    {
        return Err(protected(link));
    }
    Ok(Some(format!(
        "bunx:{}:{}:{}:{}",
        meta.dev(),
        meta.ino(),
        meta.ctime(),
        meta.ctime_nsec()
    )))
}

fn run(ctx: &InstallContext, command: &mut Command) -> Result<Output> {
    let out = isolated_output(command, Duration::from_secs(8), || {
        ctx.ensure_active().map_err(std::io::Error::other)
    });
    ctx.ensure_active()?;
    Ok(out?)
}

fn completions(bin: &Path, home: &Path) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env_clear()
        .current_dir(bin.parent().unwrap_or(home))
        .arg("completions")
        .env("PATH", "/usr/bin:/bin")
        .env("SHELL", "/bin/zsh")
        .env("HOME", home)
        .env("ZDOTDIR", home)
        .env("XDG_CONFIG_HOME", home)
        .env("BUN_INSTALL", home.join(".bun"))
        .env("TMPDIR", home)
        .env("DO_NOT_TRACK", "1");
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use managed_zip::Publisher as _;
    use serde_json::json;
    #[test]
    fn only_the_selected_macos_tag_filename_and_digest_are_trusted() {
        for (source, tag, name) in [
            (
                Publisher::<true>::SOURCE,
                "bun-v1.3.14",
                format!("{BUN_DIR}.zip"),
            ),
            (
                Publisher::<false>::SOURCE,
                "v1.3.14",
                format!("deno-{}-apple-darwin.zip", std::env::consts::ARCH),
            ),
        ] {
            let version = "1.3.14";
            let url = source.url(version);
            let consume = |url: &str| {
                source.versions(
                    json!({"code":200,"data":[{"version":version,"url":url}]})
                        .to_string()
                        .as_bytes(),
                )
            };
            assert_eq!(consume(&url).unwrap(), [version]);
            assert!(consume(&url.replace("darwin", "other")).is_err());
            let resolve = |tag: &str, digest: &str| {
                let body = json!({"tag_name":tag,"assets":[{
                    "name":name,"id":5,"browser_download_url":url,"digest":digest
                }]});
                source.resolve(version, body.to_string().as_bytes())
            };
            let sha = "0b".repeat(32);
            let digest = format!("sha256:{sha}");
            assert_eq!(resolve(tag, &digest).unwrap(), (5, sha));
            assert!(resolve("other", &digest).is_err());
            assert!(resolve(tag, "").is_err());
        }
    }

    #[test]
    fn wrong_version_or_failed_probe_aborts_and_only_bun_prepares_completions() {
        use flyenv_core::download::Transfer;
        use std::sync::{Arc, mpsc};
        let temp = tempfile::tempdir().unwrap();
        let transfer = Arc::new(Transfer::default());
        let (sender, receiver) = mpsc::channel();
        transfer
            .start("1.0.0", &temp.path().join("installed"), move |ctx| {
                let staging = ctx.staging()?;
                let root = staging.path().canonicalize()?;
                let bun = root.join("bun");
                let deno = root.join("deno");
                fs::write(
                    &bun,
                    br#"#!/bin/sh
if [ "$1" = --version ]; then
    echo 1.0.0
else
    ln -s "$0" bunx && test -f ready
fi
"#,
                )?;
                fs::write(
                    &deno,
                    b"#!/bin/sh
echo deno 1.0.0
exit 2
",
                )?;
                let mismatch = Publisher::<true>::verify(ctx, &root, "1.0.1").unwrap_err();
                let failed = Publisher::<false>::verify(ctx, &root, "1.0.0").unwrap_err();
                Publisher::<true>::verify(ctx, &root, "1.0.0")?;
                let warning = Publisher::<true>::prepare(ctx, &bun, &root).unwrap_err();
                assert!(!root.join("bunx").is_symlink());
                fs::write(root.join("ready"), "")?;
                let receipt = Publisher::<true>::prepare(ctx, &bun, &root)?.unwrap();
                assert_eq!(fs::read_link(root.join("bunx"))?, Path::new("bun"));
                Publisher::<true>::check_resources(&root, Some(&receipt))?;
                assert!(Publisher::<true>::prepare(ctx, &bun, &root).is_err());
                Publisher::<true>::check_resources(&root, Some(&receipt))?;
                let skipped = Publisher::<false>::prepare(ctx, &deno, &root)?;
                sender
                    .send((mismatch.code, failed.code, warning.code, skipped))
                    .unwrap();
                Err(failed)
            })
            .unwrap();
        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(10)).unwrap(),
            ("version", "version", "completion", None)
        );
        transfer.shutdown(Duration::from_secs(3)).unwrap();
        assert_eq!(temp.path().read_dir().unwrap().count(), 0);
    }

    #[test]
    fn only_the_receipted_relative_link_can_leave_with_bun() {
        let dir = tempfile::tempdir().unwrap();
        let package = dir.path().join("package");
        fs::create_dir(&package).unwrap();
        let alias = package.join("bunx");
        let bin = package.join("bun");
        fs::write(&bin, "runtime").unwrap();
        let verify = |expected| {
            Publisher::<true>::check_removal(&package)?;
            Publisher::<true>::check_resources(&package, expected)
        };
        verify(None).unwrap();
        symlink("bun", &alias).unwrap();
        let expected = bunx_identity(&alias, Path::new("bun")).unwrap().unwrap();
        verify(Some(&expected)).unwrap();
        assert!(verify(None).is_err());
        let deno = dir.path().join("deno-package");
        fs::create_dir(&deno).unwrap();
        fs::write(deno.join("deno"), "runtime").unwrap();
        Publisher::<false>::check_removal(&deno).unwrap();
        symlink("bun", deno.join("bunx")).unwrap();
        assert!(Publisher::<false>::check_removal(&deno).is_err());

        fs::rename(&alias, dir.path().join("saved")).unwrap();
        assert!(verify(Some(&expected)).is_err());
        let external = dir.path().join("user-file");
        fs::write(&external, b"keep").unwrap();
        for target in [Path::new("bun"), &external, &bin, Path::new("missing")] {
            symlink(target, &alias).unwrap();
            assert!(verify(Some(&expected)).is_err());
            assert_eq!(fs::read_link(&alias).unwrap(), target);
            fs::remove_file(&alias).unwrap();
        }
        fs::write(&alias, b"user").unwrap();
        assert!(verify(Some(&expected)).is_err());
        assert_eq!(fs::read(&alias).unwrap(), b"user");
        assert_eq!(fs::read(&external).unwrap(), b"keep");
    }

    #[test]
    fn completions_are_confined_to_private_staging_and_scratch_paths() {
        let dir = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bun");
        fs::write(&bin, r#"#!/bin/sh
test "$1" = completions && test "$HOME" = "$ZDOTDIR" && test "$HOME" = "$XDG_CONFIG_HOME" && test "$TMPDIR" = "$HOME" || exit 1
pwd -P > "$HOME/record"
"#).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(completions(&bin, home.path()).status().unwrap().success());
        assert_eq!(
            Path::new(
                fs::read_to_string(home.path().join("record"))
                    .unwrap()
                    .trim()
            ),
            dir.path().canonicalize().unwrap()
        );
        Publisher::<true>::check_removal(dir.path()).unwrap();
        fs::write(dir.path().join("user.txt"), b"keep").unwrap();
        assert!(Publisher::<true>::check_removal(dir.path()).is_err());
        assert!(Publisher::<false>::check_removal(dir.path()).is_err());
    }
}
