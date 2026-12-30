//! The Windows project providers expose only scanned commands, project files
//! and the shared per-directory shell integration. Releases are platform-specific.
mod flutter;
mod roots;
mod swoole;
use super::{dotnet_probe, roadrunner_probe, roadrunner_project};
pub use flutter::Flutter;
use flyenv_core::{
    language_projects::{LanguageProject, LanguageProjects, ProjectEditor},
    windows_installations::{ProjectSource, Projects, Source, project_manifest},
};
use flyenv_module_api::module::{ModuleManifest, ModuleOperation};
use flyenv_platform::{
    discovery::{
        Candidate,
        windows::{probe, version_output},
    },
    scan::ScanPermit,
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
pub use swoole::SwooleCli;

fn banner(bin: &Path, arg: &str, marker: &str, permit: &ScanPermit<'_>) -> Result<String> {
    let output =
        version_output(permit.command_output(probe(bin).arg(arg), Duration::from_secs(5))?);
    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(version) = text.match_indices(marker).find_map(|(i, _)| {
            let start = &text[i + marker.len()..];
            let mut end = 0;
            for item in start.split('.').take(5) {
                let digits = item.bytes().take_while(u8::is_ascii_digit).count();
                if digits == 0 {
                    break;
                }
                end += digits + usize::from(end > 0);
                if digits != item.len() {
                    break;
                }
            }
            let version = &start[..end];
            flyenv_platform::discovery::version_components(version).map(|_| version)
        }) {
            return Ok(version.into());
        }
    }
    Err(Error::new(
        "version",
        "The runtime did not report the expected version",
    ))
}

#[derive(Default)]
pub struct Ruby;
impl Source for Ruby {
    const MODULE: ModuleManifest = project_manifest("ruby");
    const FILE: &'static str = "ruby.exe";
    const RULE: &'static str = "ruby/windows-v/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        banner(bin, "-v", "ruby ", permit)
    }
}
impl ProjectSource for Ruby {
    fn editor() -> Option<ProjectEditor> {
        Some(ProjectEditor::RubyMine)
    }
}

#[derive(Default)]
pub struct Perl;
impl Source for Perl {
    const MODULE: ModuleManifest = project_manifest("perl");
    const FILE: &'static str = "perl.exe";
    const RULE: &'static str = "perl/windows-version/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        banner(bin, "--version", "v", permit)
    }
}
impl ProjectSource for Perl {}

#[derive(Default)]
pub struct Rust;
impl Source for Rust {
    const MODULE: ModuleManifest = project_manifest("rust");
    const FILE: &'static str = "rustc.exe";
    const RULE: &'static str = "rustc/windows-version/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        banner(bin, "--version", "rustc ", permit)
    }
    fn candidates(
        root: &Path,
        dirs: &[PathBuf],
        permit: &ScanPermit<'_>,
        batch: &DirectoryBatch,
    ) -> Result<Vec<Candidate>> {
        roots::rust(root, dirs, permit, batch)
    }
}
impl ProjectSource for Rust {
    fn editor() -> Option<ProjectEditor> {
        Some(ProjectEditor::RustRover)
    }
}

#[derive(Default)]
pub struct Zig;
impl Source for Zig {
    const MODULE: ModuleManifest = project_manifest("zig");
    const FILE: &'static str = "zig.exe";
    const RULE: &'static str = "zig/windows-stdout/1";
    fn valid(value: &str) -> bool {
        !value.trim().is_empty() && !value.contains('\0')
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        // versionBinVersionOutput uses stdout as-is, including CRLF and dev suffixes.
        let output = permit.command_output(probe(bin).arg("version"), Duration::from_secs(5))?;
        if !output.status.success() {
            return Err(Error::new("version", "zig version failed"));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
impl ProjectSource for Zig {}

#[derive(Default)]
pub struct DotNet;
impl Source for DotNet {
    const MODULE: ModuleManifest = project_manifest("dotnet");
    const FILE: &'static str = "dotnet.exe";
    const RULE: &'static str = "dotnet/windows-version-info/1";
    fn valid(value: &str) -> bool {
        dotnet_probe::version_key(value).is_some()
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        // Installation issues may show a folder hint. It must never make a
        // failed probe selectable as a project runtime, PATH entry or alias.
        dotnet_probe::detect(permit, || probe(bin))
    }
}
impl ProjectSource for DotNet {}

#[derive(Default)]
pub struct RoadRunner;
impl Source for RoadRunner {
    const MODULE: ModuleManifest = project_manifest("roadrunner");
    const FILE: &'static str = "rr.exe";
    const RULE: &'static str = "rr/windows-version/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        roadrunner_probe::detect(permit, || probe(bin))
    }
}
impl ProjectSource for RoadRunner {
    fn prepare(projects: LanguageProjects) -> LanguageProjects {
        projects
            .with_quick_environment()
            .with_row_preparation(roadrunner_project::prepare)
    }
    fn save(
        projects: &LanguageProjects,
        project: &LanguageProject,
        full: bool,
        revision: Option<&str>,
    ) -> Result<()> {
        let item = serde_json::to_value(project).map_err(|e| Error::new("projects", e))?;
        roadrunner_project::save(projects, &item, full, revision)
    }
    fn operations(module: &Projects<Self>) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("inspectProject", |query| {
                roadrunner_project::inspect(&module.workspace, query)
            }),
            ModuleOperation::new("createConfig", |query| {
                roadrunner_project::create(&module.workspace, query)
            }),
        ]
    }
}

#[derive(Default)]
pub struct Erlang;
impl Source for Erlang {
    const MODULE: ModuleManifest = project_manifest("erlang");
    const FILE: &'static str = "erl.exe";
    const RULE: &'static str = "erlang/windows-parent/1";
    fn valid(value: &str) -> bool {
        !value.is_empty()
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        permit.check()?;
        bin.parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .map(|name| name.replacen("erlang-", "", 1))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::new("version", "Missing Erlang installation name"))
    }
}

impl ProjectSource for Erlang {}

#[test]
fn directory_version_needs_no_execution() {
    let scan = flyenv_platform::scan::ScanControl::default();
    let guard = scan.start().unwrap();
    assert_eq!(
        Erlang::version(Path::new("app/erlang-27.3.1/bin/erl.exe"), &guard).unwrap(),
        "27.3.1"
    );
    assert_eq!(
        Erlang::version(Path::new("app/Erlang OTP/bin/erl.exe"), &guard).unwrap(),
        "Erlang OTP"
    );
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
