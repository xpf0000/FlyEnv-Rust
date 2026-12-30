use super::{
    Error, ModuleManifest, ModuleOperation, ProjectSource, Projects, Result, Source,
    project_manifest, roots,
};
use crate::{
    flutter_project::{ProjectCommands, Sdk},
    flutter_pub,
    flutter_version::{self, Cached},
};
use flyenv_core::language_projects::{LanguageProjects, ProjectRuntime};
use flyenv_platform::{
    discovery::{
        Candidate, version_components,
        windows::{probe, version_output},
    },
    scan::ScanPermit,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

#[derive(Default)]
pub struct Flutter {
    action: Mutex<()>,
}

impl Source for Flutter {
    const MODULE: ModuleManifest = project_manifest("flutter");
    const FILE: &'static str = "flutter.bat";
    const RULE: &'static str = "flutter/windows-sdk/1";
    fn candidates(
        root: &Path,
        dirs: &[PathBuf],
        permit: &ScanPermit<'_>,
        batch: &DirectoryBatch,
    ) -> Result<Vec<Candidate>> {
        roots::flutter(root, dirs, permit, batch)
    }
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String> {
        let mut command = probe(bin);
        command
            .env("FLUTTER_SUPPRESS_ANALYTICS", "true")
            .env("CI", "true")
            .arg("--version");
        let output = version_output(permit.command_output(&mut command, Duration::from_secs(15))?);
        if output.status.success()
            && let Some(number) = flutter_version::parse(&String::from_utf8_lossy(&output.stdout))
        {
            return Ok(number);
        }
        Err(Error::new(
            "version",
            "Flutter did not report an SDK version",
        ))
    }
    fn detect(
        cache: &VersionCache,
        permit: &ScanPermit<'_>,
        candidate: &Candidate,
        _root: &Path,
    ) -> Result<(String, Fingerprint)> {
        let bin = &candidate.bin;
        let (entry, id) = cache.probe_with_fingerprint(
            bin,
            Self::RULE,
            || permit.check(),
            |row: &Cached| {
                version_components(&row.version).is_some()
                    && flutter_version::metadata(bin).is_ok_and(|v| v == row.metadata)
            },
            |path| -> Result<Cached> {
                let version = Self::version(path, permit)?;
                Ok(Cached {
                    version,
                    metadata: flutter_version::metadata(path)?,
                })
            },
        )?;
        Ok((entry.version, id))
    }
    fn dependencies(bin: &Path) -> Result<Vec<Option<Fingerprint>>> {
        flutter_version::metadata(bin)
    }
}

impl ProjectSource for Flutter {
    fn operations(module: &Projects<Self>) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("readProjectConfig", |query| module.read_flutter(query)),
            ModuleOperation::new("applyProjectConfig", |query| module.apply_flutter(query)),
            #[cfg(windows)]
            module.workspace.created_registration(module),
            ModuleOperation::new("createFlutterProject", |query| module.create_flutter(query)),
            ModuleOperation::new("pubDevSearch", flutter_pub::search),
            ModuleOperation::new("pubPackageVersions", flutter_pub::versions),
        ]
    }
}

impl ProjectCommands for Projects<Flutter> {
    fn projects(&self) -> &LanguageProjects {
        &self.workspace
    }
    fn command_lock(&self) -> &Mutex<()> {
        &self.source.action
    }
    fn project_sdk(&self, choice: &str) -> Result<Sdk<'_>> {
        // The system SDK is resolved independently of an explicitly bound
        // launcher. Neither case can turn an unscanned path into a command.
        let bin = if choice.is_empty() {
            let entries = self.discover()?;
            entries
                .iter()
                .find(|item| item.in_path)
                .or_else(|| entries.first())
                .ok_or_else(|| Error::new("missing", "Missing Flutter SDK"))?
                .bin
                .clone()
        } else {
            let path = PathBuf::from(choice);
            if self.known(&path).is_err() {
                self.discover()?;
            }
            path
        };
        let selection = self.known(&bin)?;
        Ok(Sdk {
            command: Box::new(move || {
                if self.known(&bin)? != selection {
                    return Err(Error::new("selection", "The Flutter SDK changed"));
                }
                let mut command = probe(&bin);
                command
                    .env("FLUTTER_SUPPRESS_ANALYTICS", "true")
                    .env("CI", "true");
                Ok(command)
            }),
        })
    }
}
