#![cfg(target_os = "macos")]
use flyenv_core::language_projects::{ProjectEditor, ProjectRuntime};
use flyenv_interpreters::{InterpreterModule, Runtime};
use flyenv_module_api::{
    module::{InstallationProvider, SoftwareModule},
    package_catalog::{BrewLookup, PackageSource},
};
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    sync::Arc,
};

fn open(root: &Path, runtime: Runtime) -> InterpreterModule {
    InterpreterModule::new(
        runtime,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        Arc::new(|| Ok(false)),
    )
    .unwrap()
}

#[test]
fn providers_offer_only_the_original_managers_and_project_services() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for (runtime, lookup, editor) in [
        (
            Runtime::Ruby,
            BrewLookup::Versioned,
            Some(ProjectEditor::RubyMine),
        ),
        (Runtime::Perl, BrewLookup::Direct, None),
        (Runtime::Erlang, BrewLookup::Versioned, None),
    ] {
        let module = open(&root, runtime);
        assert!(module.versions().is_none() && module.service().is_none());
        assert!(module.project_editor() == editor);
        let spec = module.package_catalog().unwrap();
        assert!(
            spec.supports(PackageSource::Port)
                && spec.supports(PackageSource::Brew)
                && spec.row_actions
        );
        assert_eq!(spec.package, runtime.id());
        assert_eq!(spec.brew_lookup, lookup);
        let query = spec.port_package.unwrap();
        assert_eq!(query.name, runtime.id());
        if runtime == Runtime::Erlang {
            assert!(query.category.is_empty());
            assert_eq!(spec.port_description, "The Erlang Programming Language");
            for name in ["erlang", "erlang28"] {
                assert_eq!(
                    query.installed.unwrap()(name),
                    Path::new("/opt/local/lib/erlang/bin/erl").exists()
                );
            }
        }
        assert_eq!(query.dotted_version, runtime == Runtime::Perl);
        assert!(
            module
                .operations()
                .iter()
                .any(|op| op.name == "groupProjects")
        );
    }
}

fn program(path: &Path, arg: &str, banner: &str, exit: i32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            r#"#!/bin/sh
[ "$#" = 1 ] && [ "$1" = {arg} ] && [ "$PWD" = "${{0%/*}}" ] && [ "$TMPDIR" = "$HOME" ] || exit 9
echo call >> "$0.calls"
echo '{banner}' >&2
exit {exit}
"#
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn identity_cache_preserves_distinct_paths_and_retries_failures_after_reopening() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dirs = ["one", "two", "bad", "exit", "link"].map(|d| root.join(d));
    for (runtime, arg, banner, updated) in [
        (
            Runtime::Ruby,
            "-v",
            "ruby 3.09.2p112 (revision 123)",
            "ruby 3.10.0",
        ),
        (
            Runtime::Perl,
            "--version",
            "This is perl, version 9 (v3.09.2) built for darwin",
            "(v3.10.0)",
        ),
        (
            Runtime::Erlang,
            "-version",
            "Erlang (SMP,ASYNC_THREADS) (BEAM) emulator version 3.09.2",
            "Erlang (BEAM) emulator version 3.10.0",
        ),
    ] {
        let executable = if runtime == Runtime::Erlang {
            "erl"
        } else {
            runtime.id()
        };
        let bins = dirs.clone().map(|d| d.join("bin").join(executable));
        for path in &bins[..2] {
            program(path, arg, banner, 0);
        }
        program(&bins[2], arg, "Ruby 9.9.9, V5.0.1, v1", 0);
        program(&bins[3], arg, banner, 2);
        fs::create_dir_all(bins[4].parent().unwrap()).unwrap();
        symlink(&bins[0], &bins[4]).unwrap();
        for _ in 0..2 {
            let module = open(&root, runtime);
            let scan = module
                .scan_report_in_batch(&dirs, &Default::default())
                .unwrap();
            assert_eq!(
                scan.items
                    .iter()
                    .filter(|i| bins.contains(&i.bin) && i.version == "3.9.2")
                    .count(),
                2
            );
            assert!(
                scan.issues
                    .iter()
                    .any(|i| i.bin == bins[2] && i.error.code == "version")
            );
            assert!(
                scan.issues
                    .iter()
                    .any(|i| i.bin == bins[3] && i.error.message.contains(banner))
            );
            assert!(module.known(&bins[2]).is_err());
        }
        for (i, path) in bins[..4].iter().enumerate() {
            let calls = fs::read_to_string(path.with_extension("calls")).unwrap();
            assert_eq!(calls.lines().count(), if i < 2 { 1 } else { 2 });
        }
        let module = open(&root, runtime);
        module.scan(&dirs).unwrap();
        assert_eq!(module.known(&bins[1]).unwrap().0, "3.9.2");
        program(&bins[1], arg, updated, 0);
        assert!(module.known(&bins[1]).is_err());
        let scan = module.scan(&dirs).unwrap();
        let rows: Vec<_> = scan
            .iter()
            .filter(|i| bins.contains(&i.bin))
            .map(|i| i.version.as_str())
            .collect();
        assert_eq!(rows, ["3.10.0", "3.9.2"]);
    }
}

#[test]
#[ignore = "Uses the verified system and MacPorts interpreters on the macOS test machine"]
fn macports_discovery_distinguishes_versioned_binaries_and_coalesces_links() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for (runtime, targets) in [
        (
            Runtime::Ruby,
            [
                ("/usr/bin/ruby", "2.6.10"),
                ("/opt/local/bin/ruby3.3", "3.3.5"),
            ],
        ),
        (
            Runtime::Perl,
            [
                ("/opt/local/bin/perl5.34", "5.34.3"),
                ("/opt/local/bin/perl5.38", "5.38.4"),
            ],
        ),
    ] {
        let module = open(&root, runtime);
        let rows = module.scan(&[]).unwrap();
        for (name, version) in targets {
            let path = Path::new(name).canonicalize().unwrap();
            let mut matching = rows.iter().filter(|row| row.bin == path);
            let row = matching.next().unwrap();
            assert_eq!(row.version, version);
            if name.starts_with("/opt/local/") {
                assert_eq!(row.source, "MacPorts");
            }
            assert!(matching.next().is_none());
            println!("{} {} {}", row.bin.display(), row.source, row.version);
        }
    }
}
