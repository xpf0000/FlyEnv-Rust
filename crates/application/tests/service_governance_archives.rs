//! Run on any host. These tests inspect release files without executing them.
use flyenv_platform::discovery::windows::{PeMachine, matches_executable};
use flyenv_shared::{
    Result,
    archive::{Format, unpack, unpack_with_file_alias},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn wrong_windows_machine_and_dll_are_not_service_programs() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let bin = dir.path().join("probe.exe");
    let mut bytes = [0u8; 128];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[60] = 64;
    bytes[64..70].copy_from_slice(b"PE\0\0\x64\x86");
    bytes[86] = 2;
    bytes[88..90].copy_from_slice(&[0x0b, 2]);
    fs::write(&bin, bytes)?;
    assert!(matches_executable(&bin, PeMachine::Amd64)?);
    assert!(!matches_executable(&bin, PeMachine::Arm64)?);
    bytes[68..70].copy_from_slice(&[0x64, 0xaa]);
    fs::write(&bin, bytes)?;
    assert!(matches_executable(&bin, PeMachine::Arm64)?);
    assert!(!matches_executable(&bin, PeMachine::Amd64)?);
    bytes[87] = 0x20;
    fs::write(&bin, bytes)?;
    assert!(!matches_executable(&bin, PeMachine::Arm64)?);
    bytes[60] = 120;
    fs::write(&bin, bytes)?;
    assert!(!matches_executable(&bin, PeMachine::Arm64)?);
    Ok(())
}

#[test]
#[ignore = "requires the five official Windows amd64 ZIPs in FLYENV_WINDOWS_ARCHIVES"]
fn windows_archives_have_the_expected_programs_and_temporal_config() -> Result<()> {
    let archives = PathBuf::from(std::env::var_os("FLYENV_WINDOWS_ARCHIVES").unwrap());
    let scratch = tempfile::tempdir()?;
    for (release, program) in [
        ("consul-2.1.1", "consul.exe"),
        ("etcd-3.7.5", "etcd-v3.7.5-windows-amd64/etcd.exe"),
        ("rnacos-0.8.10", "rnacos.exe"),
        ("temporal-1.33.0", "temporal-server.exe"),
        ("temporal-cli-1.11.0", "temporal.exe"),
    ] {
        let archive = archives.join(format!("{release}.zip"));
        let tree = if program == "temporal-server.exe" {
            let extracted = unpack_with_file_alias(
                &archive,
                &scratch,
                Format::Zip,
                512 * 1024 * 1024,
                Path::new("config/development.yaml"),
                Path::new("development-sqlite.yaml"),
                || Ok(()),
            )?;
            let config = extracted.path().join("config/development.yaml");
            assert!(config.symlink_metadata()?.is_file());
            assert_eq!(
                fs::read(config)?,
                fs::read(extracted.path().join("config/development-sqlite.yaml"))?
            );
            extracted
        } else {
            unpack(&archive, &scratch, Format::Zip)?
        };
        let bin = tree.path().join(program);
        assert!(matches_executable(&bin, PeMachine::Amd64)?, "{release}");
        if release.starts_with("etcd-") {
            for tool in ["etcdctl.exe", "etcdutl.exe"] {
                assert!(matches_executable(
                    &bin.with_file_name(tool),
                    PeMachine::Amd64
                )?);
            }
        }
        println!("Verified {release} {program}");
    }
    Ok(())
}
