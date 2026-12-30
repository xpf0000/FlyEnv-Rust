//! plugins/opensearch/fork/OpenSearch/{homebrew,index}.ts. Keep the wrapper
//! as the launcher even when the engine lives below libexec.
use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{
        DiscoveryLayout, discover_for_version_sort, padded_version_key, version_components,
    },
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::directory_batch::DirectoryBatch;
use std::process::Command;

mod jvm;

#[derive(Clone)]
pub(super) struct Install {
    pub bin: PathBuf,
    pub install_dir: PathBuf,
    pub home: PathBuf,
    pub version: String,
    pub config: PathBuf,
    files: BTreeMap<PathBuf, Fingerprint>,
}

impl Install {
    fn identify(bin: &Path, root: &Path) -> Result<Self> {
        let home = if root.join("libexec/bin/opensearch").is_file() {
            root.join("libexec")
        } else {
            root.to_owned()
        }
        .canonicalize()?;
        let conf = home.join("config");
        let config = if conf.try_exists()? || conf.is_symlink() {
            conf.canonicalize()?
        } else {
            conf
        };
        let mut files = BTreeMap::from([(bin.to_owned(), Fingerprint::read(bin)?)]);
        for path in [
            "bin/opensearch",
            "bin/opensearch-env",
            "jdk/Contents/Home/bin/java",
            "jdk/bin/java",
        ]
        .map(|relative| home.join(relative))
        {
            if path.is_file() {
                files.insert(path.clone(), Fingerprint::read(&path)?);
            }
        }
        let lib = home.join("lib");
        if lib.is_dir() {
            for entry in fs::read_dir(lib)? {
                let file = entry?.path();
                if file
                    .file_name()
                    .and_then(|v| v.to_str())
                    .and_then(|s| s.strip_prefix("opensearch-"))
                    .and_then(|s| s.strip_suffix(".jar"))
                    .and_then(version_components)
                    .is_some()
                {
                    files.insert(file.clone(), Fingerprint::read(&file)?);
                }
            }
        }
        Ok(Self {
            bin: bin.into(),
            install_dir: root.to_owned(),
            home,
            config,
            files,
            version: String::new(),
        })
    }
    pub(super) fn verify(&self) -> Result<()> {
        if self.bin.canonicalize()? != self.bin
            || self.home.canonicalize()? != self.home
            || (self.config.try_exists()? && self.config.canonicalize()? != self.config)
            || self
                .files
                .iter()
                .any(|(p, fp)| Fingerprint::read(p).as_ref().ok() != Some(fp))
        {
            return Err(Error::new(
                "selection",
                "OpenSearch installation changed. Refresh installed versions.",
            ));
        }
        let conf = self.home.join("config");
        let resolved = if conf.is_symlink() || conf.try_exists()? {
            conf.canonicalize()?
        } else {
            conf
        };
        if resolved != self.config {
            return Err(Error::new("selection", "OpenSearch configuration moved"));
        }
        Ok(())
    }
    pub(super) fn command(
        &self,
        workspace: &Path,
        config: &Path,
    ) -> Result<(Command, Option<tempfile::TempDir>)> {
        let scratch = jvm::scratch(workspace, &std::env::temp_dir())?;
        let tmp = scratch.as_ref().map_or(workspace, |dir| dir.path());
        let mut cmd = Command::new(&self.bin);
        cmd.env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("HOME", workspace)
            .env("TMPDIR", tmp)
            .env("OPENSEARCH_TMPDIR", tmp)
            .env("OPENSEARCH_PATH_CONF", config)
            .env("OPENSEARCH_HOME", &self.home)
            .env("LANG", "en_US.UTF-8")
            .current_dir(&self.home);
        for key in ["JAVA_HOME", "OPENSEARCH_JAVA_HOME"] {
            if let Some(dir) = std::env::var_os(key)
                && Path::new(&dir).is_absolute()
            {
                cmd.env(key, dir);
            }
        }
        Ok((cmd, scratch))
    }
}

fn parse(bytes: &[u8]) -> Option<String> {
    String::from_utf8_lossy(bytes).lines().find_map(|line| {
        let version = line
            .split_once("Version: ")?
            .1
            .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
            .next()?;
        version_components(version).map(|_| version.to_string())
    })
}
impl InstallationProvider for OpenSearchModule {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }
    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let layout = DiscoveryLayout {
            name: "opensearch",
            formula: "opensearch",
            alternatives: &["bin/opensearch"],
            system_roots: &[],
        };
        let candidates =
            discover_for_version_sort(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            let version = (|| {
                let mut install = Install::identify(&c.bin, &c.install_dir)?;
                let (version, _) = self.cache.probe(
                    &c.bin,
                    "opensearch/wrapper/1",
                    || permit.check(),
                    |(v, files): &(String, BTreeMap<PathBuf, Fingerprint>)| {
                        version_components(v).is_some() && files == &install.files
                    },
                    |bin| {
                        let private = tempfile::Builder::new()
                            .prefix("probe-")
                            .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?;
                        // --version still reads jvm.options and can initialize logs.
                        for name in ["jvm.options", "opensearch.yml"] {
                            fs::write(private.path().join(name), "")?;
                        }
                        let (mut cmd, _scratch) =
                            install.command(private.path(), private.path())?;
                        cmd.arg("--version");
                        let output =
                            permit.command_output(&mut cmd, std::time::Duration::from_secs(20))?;
                        let v = parse(&output.stdout)
                            .or_else(|| parse(&output.stderr))
                            .filter(|_| output.status.success())
                            .ok_or_else(|| {
                                scan::version_probe_error(
                                    bin,
                                    "--version",
                                    &output,
                                    "OpenSearch --version failed",
                                )
                            })?;
                        Ok::<_, Error>((v, install.files.clone()))
                    },
                )?;
                install.version = version.clone();
                install.verify()?;
                verified.insert(c.bin.clone(), install);
                Ok(version)
            })();
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    version: String::new(),
                    install_dir: c.install_dir,
                    source: c.source.into(),
                    in_path: c.in_path,
                    in_environment: c.in_environment,
                    aliases: c.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(padded_version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod ownership;

#[test]
fn version_ignores_jvm_and_build_fields() {
    assert_eq!(
        parse(b"warning\nVersion: 3.9.0, Build: tar/foo, JVM: 25.0").as_deref(),
        Some("3.9.0")
    );
    assert_eq!(parse(b"JVM: 21.0.0"), None);
    assert_eq!(parse(b"Version: 1.2.3.4.5.6"), None);
}

#[test]
fn log_view_uses_the_yaml_layout_even_when_the_launcher_is_a_wrapper() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let brew = root.join("libexec");
    for dir in [&root, &brew] {
        fs::create_dir_all(dir.join("bin"))?;
        fs::create_dir_all(dir.join("config"))?;
        fs::write(dir.join("bin/opensearch"), "#!/bin/sh\nexit 0\n")?;
    }
    let install = Install::identify(&root.join("bin/opensearch"), &root)?;
    assert_eq!(
        install.documents(true)?[0].1,
        root.join("logs/opensearch.log")
    );
    let fallback = root.join("config/opensearch.yml");
    fs::write(&fallback, "cluster.name: 'standalone'\n")?;
    assert_eq!(
        install.documents(true)?[0].1,
        root.join("logs/standalone.log")
    );
    assert_eq!(install.documents(false)?[0].1, fallback);
    // The actual service continues to launch from the verified libexec install.
    assert_eq!(install.log_files()?[0].1, brew.join("logs/opensearch.log"));
    let logs = root.join("separate logs");
    fs::create_dir(&logs)?;
    fs::write(
        &fallback,
        format!(
            "cluster.name: 'standalone'\npath.logs: \"{}\"\n",
            logs.display()
        ),
    )?;
    assert_eq!(install.documents(true)?[0].1, logs.join("standalone.log"));
    fs::write(
        brew.join("config/opensearch.yml"),
        "cluster.name: classic\n",
    )?;
    assert_eq!(install.documents(true)?[0].1, brew.join("logs/classic.log"));
    fs::remove_file(brew.join("bin/opensearch"))?;
    let direct = Install::identify(&root.join("bin/opensearch"), &root)?;
    let jvm = root.join("config/jvm.options");
    fs::write(&jvm, "-Xms512m")?;
    assert_eq!(direct.home, root);
    assert_eq!(
        direct.documents(false)?[0].1,
        brew.join("config/opensearch.yml")
    );
    assert_eq!(direct.documents(false)?[1].1, jvm);
    assert_eq!(direct.documents(true)?[0].1, brew.join("logs/classic.log"));
    fs::write(brew.join("config/jvm.options"), "-Xms256m")?;
    assert_eq!(
        direct.documents(false)?[1].1,
        brew.join("config/jvm.options")
    );
    Ok(())
}
