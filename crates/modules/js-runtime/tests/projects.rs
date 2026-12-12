#![cfg(target_os = "macos")]
use flyenv_js_runtime::{JsRuntimeModule, Runtime};
use flyenv_module_api::{
    module::{InstallationProvider, SoftwareModule},
    package_catalog::PackageSource,
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::version_cache::VersionCache;
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

fn module(root: &Path, runtime: Runtime) -> JsRuntimeModule {
    JsRuntimeModule::new(
        runtime,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
    )
    .unwrap()
}
#[test]
fn providers_keep_separate_catalogs_and_share_only_project_operations() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let bun = module(&root, Runtime::Bun);
    let deno = module(&root, Runtime::Deno);
    assert!(bun.package_catalog().is_none());
    let catalog = deno.package_catalog().unwrap();
    assert_eq!(catalog.package, "deno");
    assert!(!catalog.brew_versioned && !catalog.supports(PackageSource::Port));
    for m in [&bun, &deno] {
        assert!(m.service().is_none());
        assert!(m.config().is_some() && m.logs().is_some());
        let names: Vec<_> = m.operations().iter().map(|o| o.name).collect();
        assert!(
            names.contains(&"projectStart")
                && names.contains(&"projectFiles")
                && names.contains(&"groupProjects")
        );
        assert!(
            names
                .iter()
                .all(|n| !n.starts_with("gvm") && !n.starts_with("package"))
        );
    }
}
fn fixture(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            r#"#!/bin/sh
[ "$1" = --version ] && [ "$PWD" = "${{0%/*}}" ] || exit 4
echo probe >> "$0.calls"
echo '{text}' >&2
"#
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}
#[test]
fn both_caches_keep_duplicates_retry_failures_and_invalidate_replaced_bins() {
    let child = env::var_os("FLYENV_JS_PROBE_FIXTURE");
    let tmp = tempfile::tempdir().unwrap();
    let root = child
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| tmp.path().canonicalize().unwrap());
    let dirs = ["x", "y", "z"].map(|d| root.join(d));
    for r in [Runtime::Bun, Runtime::Deno] {
        let bins = dirs.clone().map(|d| d.join("bin").join(r.id()));
        if child.is_none() {
            let (ok, bad) = match r {
                Runtime::Bun => ("bun-v1.9.2+platform", "invalid"),
                Runtime::Deno => (
                    "deno 1.9.2 (stable)\nv8 12.2.3\ntypescript 5.6.4",
                    "v8 12.2.3\ntypescript 5.6.4",
                ),
            };
            for p in &bins[..2] {
                fixture(p, ok);
            }
            fixture(&bins[2], bad);
        }
        let m = module(&root, r);
        let report = m.scan_report_in_batch(&dirs, &Default::default()).unwrap();
        assert_eq!(
            report
                .items
                .iter()
                .filter(|i| bins.contains(&i.bin) && i.version == "1.9.2")
                .count(),
            2
        );
        assert!(report.issues.iter().any(|i| i.bin == bins[2]));
        assert!(
            m.save_preferences(VersionPreferences {
                selected: bins[2].display().to_string(),
                ..Default::default()
            })
            .is_err()
        );
    }
    if child.is_some() {
        return;
    }
    assert!(
        Command::new(env::current_exe().unwrap())
            .env("FLYENV_JS_PROBE_FIXTURE", &root)
            .args([
                "--exact",
                "both_caches_keep_duplicates_retry_failures_and_invalidate_replaced_bins"
            ])
            .status()
            .unwrap()
            .success()
    );
    for r in [Runtime::Bun, Runtime::Deno] {
        let bins = dirs.clone().map(|d| d.join("bin").join(r.id()));
        for (i, p) in bins.iter().enumerate() {
            assert_eq!(
                fs::read_to_string(p.with_extension("calls"))
                    .unwrap()
                    .lines()
                    .count(),
                if i == 2 { 2 } else { 1 }
            );
        }
        fixture(
            &bins[1],
            match r {
                Runtime::Bun => "1.10.0",
                Runtime::Deno => "deno 1.10.0 (stable)",
            },
        );
        let rows = module(&root, r).scan(&dirs).unwrap();
        assert_eq!(
            rows.iter().find(|i| bins.contains(&i.bin)).unwrap().bin,
            bins[1]
        );
    }
}
