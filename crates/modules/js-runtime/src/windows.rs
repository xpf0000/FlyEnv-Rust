//! Windows language modules use the same verified row for their project,
//! preferred command and installed alias. These probes do not install anything.
use flyenv_core::windows_installations::{ProjectSource, Source, project_manifest};
use flyenv_module_api::module::ModuleManifest;
use flyenv_platform::{
    discovery::{
        version_components,
        windows::{probe, version_output},
    },
    scan::ScanPermit,
};
use flyenv_shared::{Error, Result};
use std::{path::Path, time::Duration};

fn output(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
    let mut command = probe(bin);
    command
        .arg("--version")
        .env("DENO_NO_UPDATE_CHECK", "1")
        .env("DO_NOT_TRACK", "1");
    let out = version_output(permit.command_output(&mut command, Duration::from_secs(5))?);
    if !out.status.success() {
        return Err(Error::new(
            "version",
            "The runtime did not report its version",
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn bun(text: &str) -> Option<&str> {
    // Bun/index.ts selects the first dotted number, including in a dev banner.
    text.split(|c: char| !c.is_ascii_digit() && c != '.')
        .find_map(|part| {
            let token = part.trim_matches('.');
            let mut end = 0;
            for item in token.split('.').take(5) {
                if item.is_empty() {
                    break;
                }
                end += item.len() + usize::from(end > 0);
            }
            let version = &token[..end];
            version_components(version).map(|_| version)
        })
}

fn deno(text: &str) -> Option<&str> {
    let (_, tail) = text.split_once("deno ")?;
    let version = tail.split_once(' ')?.0;
    Deno::valid(version).then_some(version)
}

#[derive(Default)]
pub struct Bun;
impl Source for Bun {
    const MODULE: ModuleManifest = project_manifest("bun");
    const FILE: &'static str = "bun.exe";
    const RULE: &'static str = "bun/windows-version/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        bun(&output(bin, permit)?)
            .map(str::to_owned)
            .ok_or_else(|| Error::new("version", "Missing Bun version"))
    }
}
impl ProjectSource for Bun {}

#[derive(Default)]
pub struct Deno;
impl Source for Deno {
    const MODULE: ModuleManifest = project_manifest("deno");
    const FILE: &'static str = "deno.exe";
    const RULE: &'static str = "deno/windows-version/1";
    fn valid(value: &str) -> bool {
        version_components(value.split(['-', '+']).next().unwrap_or_default()).is_some()
            && value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-+".contains(&c))
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        deno(&output(bin, permit)?)
            .map(str::to_owned)
            .ok_or_else(|| Error::new("version", "Missing Deno version"))
    }
}
impl ProjectSource for Deno {}

#[test]
fn launcher_and_secondary_version_lines_are_distinct() {
    assert_eq!(bun("Bun 1.2.1-canary.4\r\n"), Some("1.2.1"));
    assert_eq!(bun("1.2.3.4.5.6"), Some("1.2.3.4.5"));
    assert_eq!(deno("deno 2.6.4 (stable)\nv8 13.0\n"), Some("2.6.4"));
    assert_eq!(deno("deno 2.0.0-rc.3 (canary)"), Some("2.0.0-rc.3"));
    assert_eq!(deno("v8 13.0\nTypeScript 5.2"), None);
}

#[cfg(all(test, unix))]
#[test]
fn both_installed_rows_are_bound_to_the_approved_launcher() {
    use flyenv_core::{language_projects::ProjectRuntime, windows_installations::Projects};
    use flyenv_platform::version_cache::VersionCache;
    use std::{fs, os::unix::fs::PermissionsExt, sync::Arc};
    fn run<S: ProjectSource>(text: &str, expected: &str) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let folder = root.join("app").join(S::MODULE.type_flag).join(expected);
        fs::create_dir_all(&folder).unwrap();
        let bin = folder.join(S::FILE);
        fs::write(
            &bin,
            format!("#!/bin/sh\ntest \"$*\" = --version && echo '{text}'\n"),
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let provider = Projects::<S>::new(
            &root,
            Arc::new(VersionCache::new(root.join("cache"))),
            Arc::new(|| Ok(true)),
        )
        .unwrap();
        assert_eq!(provider.discover().unwrap()[0].bin, bin);
        assert_eq!(provider.known(&bin).unwrap(), (expected.into(), folder));
        fs::write(&bin, b"changed").unwrap();
        assert!(provider.known(&bin).is_err());
    }
    run::<Bun>("1.2.3-canary.5", "1.2.3");
    run::<Deno>("deno 2.4.1 (stable)", "2.4.1");
}
