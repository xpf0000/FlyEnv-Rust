//! Only an installed distribution's launcher can be used for this probe.
use flyenv_core::windows_installations::Source;
use flyenv_module_api::module::ModuleManifest;
use flyenv_platform::discovery::windows::{probe, version_output};
use flyenv_platform::{discovery::Candidate, scan::ScanPermit};
use flyenv_shared::Result;
use std::{path::Path, time::Duration};

pub struct Gradle;
impl Source for Gradle {
    const MODULE: ModuleManifest = ModuleManifest {
        type_flag: "gradle",
        capabilities: &["installations"],
    };
    const FILE: &'static str = "gradle.bat";
    const RULE: &'static str = "gradle/windows-version/1";
    fn accept(row: &Candidate) -> bool {
        !row.install_dir
            .to_string_lossy()
            .contains("gradle-completion")
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        let out = version_output(
            permit.command_output(probe(bin).arg("--version"), Duration::from_secs(10))?,
        );
        super::parse(out)
    }
}
#[test]
fn completions_are_not_distributions() {
    let mut candidate = Candidate {
        bin: "bin/gradle.bat".into(),
        source: "Custom",
        install_dir: "app/gradle-completion".into(),
        aliases: vec![],
        in_path: false,
        in_environment: false,
    };
    assert!(!Gradle::accept(&candidate));
    candidate.install_dir = "app/gradle-9.2.1".into();
    assert!(Gradle::accept(&candidate));
}
