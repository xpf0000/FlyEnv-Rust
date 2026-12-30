//! Resolve the independent roots used by Rustup and Rust installation discovery.
use flyenv_platform::{paths::ServerPaths, scan::ScanPermit};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    env, fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

fn tool_home(value: Option<&str>, user: Option<&Path>, default: &str) -> Option<PathBuf> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| user.map(|user| user.join(default)))
}

pub(super) fn cargo_home() -> Option<PathBuf> {
    tool_home(
        env::var("CARGO_HOME").ok().as_deref(),
        env::var_os("HOME").as_deref().map(Path::new),
        ".cargo",
    )
}

pub(super) fn rustup_home() -> Option<PathBuf> {
    tool_home(
        env::var("RUSTUP_HOME").ok().as_deref(),
        env::var_os("HOME").as_deref().map(Path::new),
        ".rustup",
    )
}

pub(super) fn search_dirs(
    batch: &DirectoryBatch,
    permit: &ScanPermit<'_>,
) -> io::Result<Vec<(PathBuf, &'static str)>> {
    let mut dirs = Vec::new();
    // The extra level is specific to Rust (app/rust/<release>/rustc/bin).
    // Keep the ordinary AppDir scan depth unchanged for other runtimes.
    let managed = ServerPaths::current()
        .ok()
        .map(|paths| paths.app.join("rust"));
    let toolchains = rustup_home().map(|home| home.join("toolchains"));
    for (root, source) in [(managed, "FlyEnv"), (toolchains, "Rustup")] {
        let Some(root) = root else { continue };
        let entries = match batch.listing(&root, || permit.check()) {
            Ok(entries) => entries,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::TimedOut
                ) =>
            {
                return Err(error);
            }
            Err(_) => {
                permit.check()?;
                continue;
            }
        };
        for dir in entries.directories() {
            permit.check()?;
            // Match Rust's readdir(withFileTypes) which excludes symlink entries.
            if dir
                .symlink_metadata()
                .is_ok_and(|metadata| metadata.is_dir())
            {
                dirs.push((dir.to_owned(), source));
            }
        }
    }
    Ok(dirs)
}

pub(super) struct Dispatcher(u64, u64);

impl Dispatcher {
    pub(super) fn detect() -> Option<Self> {
        let metadata = fs::metadata(cargo_home()?.join("bin/rustup")).ok()?;
        metadata
            .is_file()
            .then(|| Self(metadata.dev(), metadata.ino()))
    }

    pub(super) fn matches(&self, executable: &Path) -> bool {
        fs::metadata(executable)
            .is_ok_and(|metadata| (metadata.dev(), metadata.ino()) == (self.0, self.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_defaults_apply_separately_and_overrides_are_trimmed() {
        let user = Some(Path::new("/private/tmp/profile"));
        assert_eq!(
            tool_home(Some("  /private/tmp/custom cargo   "), user, ".cargo"),
            Some(PathBuf::from("/private/tmp/custom cargo")),
        );
        assert_eq!(
            tool_home(Some("   "), user, ".rustup"),
            Some(PathBuf::from("/private/tmp/profile/.rustup")),
        );
        assert_eq!(
            tool_home(None, user, ".cargo"),
            Some(PathBuf::from("/private/tmp/profile/.cargo")),
        );
        assert_eq!(
            tool_home(Some("/private/tmp/custom-rustup"), None, ".rustup"),
            Some(PathBuf::from("/private/tmp/custom-rustup")),
        );
    }
}
