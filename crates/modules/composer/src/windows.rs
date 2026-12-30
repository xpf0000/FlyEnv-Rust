//! Read the PHAR as a document. No PHP installation is required to list it.
use flyenv_core::windows_installations::Source;
use flyenv_module_api::module::ModuleManifest;
use flyenv_platform::scan::ScanPermit;
use flyenv_shared::Result;
use std::path::Path;

pub struct Composer;
impl Source for Composer {
    const MODULE: ModuleManifest = ModuleManifest {
        type_flag: "composer",
        capabilities: &["installations"],
    };
    const FILE: &'static str = "composer.phar";
    const RULE: &'static str = "composer/phar-version/1";
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        super::phar::read_version(bin, || permit.check())
    }
    fn interpreter() -> Option<&'static str> {
        Some("php")
    }
}

#[test]
fn reads_phar_without_an_interpreter() {
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join(Composer::FILE);
    std::fs::write(&bin, b"\xff\0public const VERSION = '2.9.8';\n").unwrap();
    let scan = flyenv_platform::scan::ScanControl::default();
    assert_eq!(
        Composer::version(&bin, &scan.start().unwrap()).unwrap(),
        "2.9.8"
    );
    assert_eq!(Composer::interpreter(), Some("php"));
}
