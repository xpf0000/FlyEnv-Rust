//! All six clients share the same login PATH. A manual refresh replaces it,
//! coalescing concurrent probes and retaining no other shell variables.
use flyenv_platform::{command::check_active, macos_login};
use flyenv_shared::{Result, lock};
use std::{env, path::PathBuf, sync::Mutex, time::Instant};

#[derive(Default)]
pub struct SearchPath(Mutex<Option<(Instant, Vec<PathBuf>)>>);

impl SearchPath {
    pub(super) fn resolve(&self, force: bool) -> Result<Vec<PathBuf>> {
        self.resolve_with(force, || Ok(macos_login::read(env::vars_os().collect())?.1))
    }
    fn resolve_with(
        &self,
        force: bool,
        probe: impl FnOnce() -> Result<Vec<PathBuf>>,
    ) -> Result<Vec<PathBuf>> {
        let started = Instant::now();
        let mut cache = lock(&self.0)?;
        check_active()?;
        if let Some((when, paths)) = &*cache
            && (!force || *when >= started)
        {
            return Ok(paths.clone());
        }
        let paths = probe()?;
        check_active()?;
        *cache = Some((Instant::now(), paths.clone()));
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};
    #[test]
    fn shared_login_refresh_resolves_a_profile_only_interpreter() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let home = temp.path();
        let search = SearchPath::default();
        let vars: macos_login::Variables = [
            ("HOME", home),
            ("ZDOTDIR", home),
            ("CFFIXED_USER_HOME", home),
            ("PATH", std::path::Path::new("/usr/bin:/bin")),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
        let wrapper = home.join("wrapper");
        fs::write(&wrapper, "#!/usr/bin/env flyenv-fixture-interpreter\n")?;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700))?;
        for name in ["first", "second"] {
            let dir = home.join(name);
            fs::create_dir(&dir)?;
            let tool = dir.join("flyenv-fixture-interpreter");
            fs::write(&tool, format!("#!/bin/sh\nprintf %s {name}\n"))?;
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o700))?;
            fs::write(
                home.join(".zprofile"),
                format!("export PATH=\"$HOME/{name}:$PATH\"\n"),
            )?;
            let dirs =
                search.resolve_with(name == "second", || Ok(macos_login::read(vars.clone())?.1))?;
            assert_eq!(
                dirs,
                search.resolve_with(false, || panic!("duplicate login"))?
            );
            assert_eq!(dirs[0], dir);
            let output = std::process::Command::new(&wrapper)
                .env_clear()
                .env("PATH", env::join_paths(dirs).unwrap())
                .output()?;
            assert_eq!(output.stdout, name.as_bytes());
        }
        Ok(())
    }
    #[test]
    fn home_expansion_and_support_directory_order() {
        let dirs = macos_login::path_list(
            &[
                ("HOME".into(), "/mock home".into()),
                (
                    "PATH".into(),
                    "$HOME/bin:${HOME}/bin:relative:/test/bin".into(),
                ),
            ]
            .into(),
        );
        assert_eq!(
            &dirs[..2],
            &[PathBuf::from("/mock home/bin"), PathBuf::from("/test/bin")]
        );
        assert!(
            dirs.iter()
                .any(|dir| dir == std::path::Path::new("/opt/homebrew/bin"))
        );
    }
}
